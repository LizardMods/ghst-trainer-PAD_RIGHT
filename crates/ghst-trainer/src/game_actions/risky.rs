//! Player > Money (ONLINE/RISKY): story money through the game's own inventory reward, after oakboat/gta6master's
//! `src/player_progress.cpp:96-213, 214-268` (MIT). The way and every offset are theirs; the code is GHST's.
//!
//! Off by default: the row is dimmed unless `money = yes` is under `[risky]` in `ghst-trainer.ini`. It calls the
//! executable's functions at fixed offsets, which are right for 1.0.2.1 only, so it is also dimmed unless:
//! - the executable's timestamp is 1.0.2.1's (`0x6AF783D4`);
//! - each of the three addresses is a function start ([`place`]): in an executable section, and either the start
//!   of an entry of the executable's unwind table (`.pdata`), or a leaf function's start: inside no entry (x64
//!   functions that use no stack need no unwind entry, so they have none), 16-byte aligned, right after padding
//!   or the end of an entry, and not padding itself. An address inside another function fails. GHST has no copy
//!   of their bytes to compare, so the log shows the first 16 bytes at each address and its neighbouring entries;
//! - the request's table pointer lies in a data section and the "invalid transaction" value in a readable one;
//! - GET_PLAYER_PED is in the native table.
//!
//! gta6master wraps each call in SEH; Rust cannot, so a wrong offset on a build that passed these checks would
//! crash the game. Money is added in batches of at most $100,000, each read back from the balance before the next,
//! and given up after 5 s without the balance moving, or at the game's $20,000 cash limit. Every step goes to
//! `ghst-trainer.log`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use leonida_menu::knobs;
use leonida_menu::model::Value;
use leonida_menu::tree::MONEY_PRESETS;
use leonida_sites::natives::functions_of;
use leonida_sites::pe::{ImageInfo, SectionInfo};

mod wallet;



use super::Game;
use super::nat::N;
use crate::log::line as log;

/// 1.0.2.1's executable ([`leonida_sites::engine::VIPER_TIMESTAMP`]).
pub const BUILD: u32 = 0x6AF7_83D4;
/// gta6master `player_progress.cpp:96-99`: the player's inventory.
const INVENTORY: u32 = 0x02ED_E700;
/// `:100-106`: an inventory's balance of (item, currency).
const BALANCE: u32 = 0x00B1_EF00;
const CASH_ITEM: u32 = 0x7C40_7083;
const CASH_CURRENCY: u32 = 0x96F2_DE61;
/// `:124-136`: the reward grant, its request's table, and the transaction id it gives when it fails.
const GRANT: u32 = 0x01BD_FAB0;
const REQUEST_VTABLE: u32 = 0x0670_ED20;
const INVALID_TRANSACTION: u32 = 0x0AB3_CD80;
const REQUEST_TYPE: u32 = 0xBC94_03C8;
const REQUEST_REASON: u32 = 0xE945_8527;
const CASH_REWARD: u32 = 0x64C3_5A35;
/// `:143`, `:265`: one batch at most, and how long its balance may take.
pub const BATCH: i64 = 100_000;
/// How long a batch's balance may take (gta6master waits 10 s; 5 s is plenty for a queued grant and the menu
/// stays busy for less).
const WAIT: Duration = Duration::from_secs(5);
/// The most cash the player can carry. Not read from the game: no source GHST may use says where the game keeps
/// it, so it is the observed limit (fro-trainer, KillianG's notes, and a v0.4.2 log where the balance stopped at
/// $20,000 after the first batch). GHST does not raise it.
pub const CASH_CAP: i64 = 20_000;

/// The cash limit Add money stops at: [`CASH_CAP`], or the raised wallet limit while No wallet limit is on.
pub fn cap_now() -> i64 {
    if no_wallet_limit() {
        wallet::RAISED_LIMIT
    } else {
        CASH_CAP
    }
}

/// How much of `asked` fits under `cap` with `balance` carried: `Err` with the balance when none does.
pub fn top_up(balance: i64, asked: i64, cap: i64) -> Result<i64, i64> {
    let room = cap.saturating_sub(balance);
    if room <= 0 {
        Err(balance)
    } else {
        Ok(asked.max(0).min(room))
    }
}

/// Whether adding `asked` to `balance` would pass the cash limit `cap` in force, so the wallet limit must be
/// lifted first.
pub fn needs_lift(balance: i64, asked: i64, cap: i64) -> bool {
    cap <= CASH_CAP && balance.saturating_add(asked.max(0)) > CASH_CAP
}

fn at_cap(balance: i64, cap: i64) -> String {
    if cap > CASH_CAP {
        format!("the player already carries ${balance}, the raised wallet limit of ${cap}")
    } else {
        format!(
            "the player already carries ${balance}, the game's ${cap} cash limit; spend some first, or turn on No wallet limit"
        )
    }
}

const SCN_MEM_EXECUTE: u32 = 0x2000_0000;
const SCN_MEM_READ: u32 = 0x4000_0000;

static GATE: OnceLock<Result<(), String>> = OnceLock::new();
static BUSY: AtomicBool = AtomicBool::new(false);
/// Player > Money > No wallet limit is on and the wallet limit entry was lifted.
static NO_LIMIT: AtomicBool = AtomicBool::new(false);

/// Whether No wallet limit is on (the wallet limit entry holds the raised value).
pub fn no_wallet_limit() -> bool {
    NO_LIMIT.load(Ordering::Relaxed)
}

#[repr(C)]
struct CashReward {
    hash: u32,
    amount: f32,
    flags: u32,
}

#[repr(C)]
struct RewardRequest {
    vtable: usize,
    context: u64,
    kind: u32,
    flags: u32,
    reason: u32,
    reserved: u32,
    capacity: u32,
    count: u32,
    rewards: *const CashReward,
    extra_capacity: u32,
    extra_count: u32,
    extra: usize,
}
const _: () = assert!(
    size_of::<RewardRequest>() == 0x40 && std::mem::offset_of!(RewardRequest, rewards) == 0x28
);
const _: () = assert!(size_of::<CashReward>() == 12);

struct Cash {
    ped: [u64; 2],
    owner: usize,
    remaining: i64,
    expected: i64,
    at: Instant,
    total: i64,
}
static CASH: Mutex<Option<Cash>> = Mutex::new(None);

/// The amounts of each batch for `total`.
pub fn batches(total: i64) -> Vec<i64> {
    let mut left = total.max(0);
    let mut out = Vec::new();
    while left > 0 {
        let b = left.min(BATCH);
        out.push(b);
        left -= b;
    }
    out
}

/// What one address looked like against the unwind table and the sections ([`place`]).
#[derive(Debug, Default)]
pub struct Place {
    /// An entry begins exactly here.
    pub starts: bool,
    /// The entry whose function holds the address past its start.
    pub inside: Option<(u32, u32)>,
    /// The nearest entries that begin below and above it.
    pub below: Option<(u32, u32)>,
    pub above: Option<(u32, u32)>,
    /// The section that holds it, and whether that section is executable.
    pub section: Option<(String, bool)>,
    /// The byte before the address and the 16 from it on, if they read.
    pub bytes: Option<Vec<u8>>,
}

/// Bytes that pad between functions, which no function starts with.
const PADDING: [u8; 3] = [0xCC, 0x90, 0x00];

/// Looks at `rva` in `functions` (sorted by begin, [`functions_of`]) and `sections`; `read(rva, len)` reads the
/// mapped image.
pub fn place(
    rva: u32,
    functions: &[(u32, u32)],
    sections: &[SectionInfo],
    read: &dyn Fn(u32, usize) -> Option<Vec<u8>>,
) -> Place {
    let at = functions.partition_point(|f| f.0 < rva);
    let starts = functions.get(at).is_some_and(|f| f.0 == rva);
    let below = at.checked_sub(1).map(|i| functions[i]);
    Place {
        starts,
        inside: below.filter(|f| rva < f.1),
        below,
        above: functions[at..].iter().find(|f| f.0 > rva).copied(),
        section: sections
            .iter()
            .find(|s| (s.rva..s.rva.saturating_add(s.virtual_size)).contains(&rva))
            .map(|s| (s.name.clone(), s.characteristics & SCN_MEM_EXECUTE != 0)),
        bytes: rva.checked_sub(1).and_then(|from| read(from, 17)),
    }
}

impl Place {
    /// Whether this is a function's start, and how that was told.
    pub fn verdict(&self, rva: u32) -> Result<&'static str, String> {
        match &self.section {
            Some((_, true)) => {}
            Some((name, false)) => return Err(format!("it is in {name}, which is not code")),
            None => return Err("it is in no section of the image".into()),
        }
        if self.starts {
            return Ok("an unwind entry starts there");
        }
        if let Some((begin, end)) = self.inside {
            return Err(format!(
                "it is inside the function at +{begin:#x}..+{end:#x}, not at its start"
            ));
        }
        if !rva.is_multiple_of(16) {
            return Err("no unwind entry starts there and it is not 16-byte aligned".into());
        }
        let Some([before, first, ..]) = self.bytes.as_deref() else {
            return Err("its bytes do not read".into());
        };
        if PADDING.contains(first) || *first == 0xC3 {
            return Err(format!(
                "no unwind entry starts there and it begins with {first:02X}, padding or a bare ret"
            ));
        }
        let after_entry = self.below.is_some_and(|f| f.1 == rva);
        if !after_entry && !PADDING.contains(before) && *before != 0xC3 {
            return Err(format!(
                "no unwind entry starts there and the byte before it ({before:02X}) is neither padding, a ret nor the end of an entry"
            ));
        }
        Ok(
            "a leaf function (inside no unwind entry, 16-byte aligned, after padding or an entry's end)",
        )
    }

    /// The log's account of it.
    pub fn describe(&self) -> String {
        let entry = |f: Option<(u32, u32)>| {
            f.map_or("none".to_owned(), |(b, e)| format!("+{b:#x}..+{e:#x}"))
        };
        let bytes =
            self.bytes
                .as_deref()
                .filter(|b| !b.is_empty())
                .map_or("unreadable".to_owned(), |b| {
                    let hex = |b: &[u8]| {
                        b.iter()
                            .map(|x| format!("{x:02X}"))
                            .collect::<Vec<_>>()
                            .join(" ")
                    };
                    format!("[{}] {}", hex(&b[..1]), hex(&b[1..]))
                });
        format!(
            "section {}; unwind entry starting here {}; inside {}; nearest below {}; nearest above {}; bytes (before) from it {bytes}",
            self.section
                .as_ref()
                .map_or("none".to_owned(), |(n, x)| format!(
                    "{n} ({})",
                    if *x { "code" } else { "not code" }
                )),
            self.starts,
            entry(self.inside),
            entry(self.below),
            entry(self.above),
        )
    }
}

/// Whether the offsets fit this executable (see the module's list), and a log line for each address.
pub fn gate(
    timestamp: u32,
    functions: &[(u32, u32)],
    sections: &[SectionInfo],
    read: &dyn Fn(u32, usize) -> Option<Vec<u8>>,
) -> (Result<(), String>, Vec<String>) {
    if timestamp != BUILD {
        return (
            Err(format!(
                "this executable's timestamp is {timestamp:#010x}, not 1.0.2.1's {BUILD:#010x}: the offsets are for 1.0.2.1 only"
            )),
            Vec::new(),
        );
    }
    let mut lines = Vec::new();
    let mut first_err = None;
    for (name, rva) in [
        ("inventory", INVENTORY),
        ("balance", BALANCE),
        ("grant", GRANT),
    ] {
        let p = place(rva, functions, sections, read);
        let verdict = p.verdict(rva);
        lines.push(format!(
            "the {name} function at +{rva:#x}: {}; {}",
            match &verdict {
                Ok(how) => format!("a function's start ({how})"),
                Err(why) => format!("REFUSED: {why}"),
            },
            p.describe()
        ));
        if let (Err(why), None) = (verdict, &first_err) {
            first_err = Some(format!(
                "the {name} function at +{rva:#x} is not a function's start: {why}"
            ));
        }
    }
    if let Some(why) = first_err {
        return (Err(why), lines);
    }
    let section = |rva: u32| {
        sections
            .iter()
            .find(|s| (s.rva..s.rva.saturating_add(s.virtual_size)).contains(&rva))
    };
    let tables = match section(REQUEST_VTABLE) {
        Some(s) if s.characteristics & SCN_MEM_EXECUTE == 0 => match section(INVALID_TRANSACTION) {
            Some(s) if s.characteristics & SCN_MEM_READ != 0 => Ok(()),
            _ => Err(format!(
                "the transaction value at +{INVALID_TRANSACTION:#x} is not in a readable section"
            )),
        },
        _ => Err(format!(
            "the request's table at +{REQUEST_VTABLE:#x} is not in a data section"
        )),
    };
    (tables, lines)
}

/// Checks the executable once, at start ([`super::look`]), and logs what each check saw.
///
/// # Safety
/// `base` is the mapped image `info` was read from.
pub unsafe fn check(base: usize, info: &ImageInfo) {
    let pdata = info.sections.iter().find(|s| {
        s.name == ".pdata" && s.rva as u64 + s.virtual_size as u64 <= info.size_of_image as u64
    });
    let functions = pdata
        // SAFETY: a section of the mapped image (the caller's contract), inside its size.
        .map(|s| {
            functions_of(unsafe {
                std::slice::from_raw_parts(
                    (base + s.rva as usize) as *const u8,
                    s.virtual_size as usize,
                )
            })
        })
        .unwrap_or_default();
    log(&match pdata {
        Some(s) => format!(
            "money gate: .pdata at +{:#x}, {:#x} bytes: {} entries, {} of them functions (sorted by start)",
            s.rva,
            s.virtual_size,
            s.virtual_size / 12,
            functions.len()
        ),
        None => "money gate: no .pdata section in this image's headers".into(),
    });
    let read = |rva: u32, len: usize| crate::mem::read_vec(base + rva as usize, len);
    let (verdict, lines) = gate(info.timestamp, &functions, &info.sections, &read);
    for line in lines {
        log(&format!("money gate: {line}"));
    }
    let build_ok = verdict.is_ok();
    let _ = GATE.set(verdict);
    wallet::check(base, build_ok);
}

pub fn ours(id: &str) -> bool {
    preset(id).is_some() || id == "money.status"
}

/// The amount of a Money preset button (`money.add.<amount>`).
pub fn preset(id: &str) -> Option<u32> {
    MONEY_PRESETS
        .iter()
        .find(|(row, _, _)| *row == id)
        .map(|&(_, _, amount)| amount as u32)
}

pub fn missing(game: &Game) -> Result<(), String> {
    if !super::viper::config().money {
        return Err("ONLINE/RISKY, off: money = no is set under [risky] in ghst-trainer.ini; remove it or set money = yes to allow it (story mode only; it changes your save).".into());
    }
    match GATE.get() {
        Some(Ok(())) => {}
        Some(Err(why)) => return Err(format!("Not in this executable: {why}.")),
        None => return Err("Not yet: the executable has not been checked.".into()),
    }
    if game.natives.find(N::GET_PLAYER_PED.hash).is_none() {
        return Err(
            "Not in this executable: the game's native GET_PLAYER_PED was not found.".into(),
        );
    }
    Ok(())
}

/// What a Money row asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Add money: the game's reward, up to the cash limit.
    Grant(u32),
    /// Wallet & bank status: the balances read.
    Status,
}

/// What `id` asks for, if anything.
pub fn apply(id: &str, _value: Value) -> Result<Option<Ask>, String> {
    if let Some(amount) = preset(id) {
        if BUSY.load(Ordering::Relaxed) {
            return Err("Money is still being added; wait for it to finish.".into());
        }
        return Ok(Some(Ask::Grant(amount)));
    }
    if id == "money.status" {
        return Ok(Some(Ask::Status));
    }
    Ok(None)
}

pub fn busy() -> bool {
    BUSY.load(Ordering::Relaxed)
}

impl Game {
    fn rva(&self, rva: u32) -> usize {
        self.base + rva as usize
    }

    /// # Safety
    /// On the title's thread; the gate passed.
    unsafe fn inventory(&self) -> usize {
        // SAFETY: the function gta6master calls at this offset of 1.0.2.1 (the gate checked the build), taking nothing.
        unsafe {
            std::mem::transmute::<usize, unsafe extern "win64" fn() -> usize>(self.rva(INVENTORY))()
        }
    }

    /// # Safety
    /// As [`Game::inventory`]; `owner` is what it gave.
    unsafe fn balance(&self, owner: usize) -> Option<i64> {
        let f: unsafe extern "win64" fn(usize, u32, u32) -> i64 =
            // SAFETY: as above.
            unsafe { std::mem::transmute(self.rva(BALANCE)) };
        // SAFETY: as above, with gta6master's arguments.
        let b = unsafe { f(owner, CASH_ITEM, CASH_CURRENCY) };
        (b >= 0).then_some(b)
    }

    /// # Safety
    /// As [`Game::balance`].
    unsafe fn grant(&self, owner: usize, amount: i64) -> Result<u32, String> {
        let reward = CashReward {
            hash: CASH_REWARD,
            amount: amount as f32,
            flags: 0,
        };
        let request = RewardRequest {
            vtable: self.rva(REQUEST_VTABLE),
            context: 0,
            kind: REQUEST_TYPE,
            flags: 0,
            reason: REQUEST_REASON,
            reserved: 0,
            capacity: 1,
            count: 1,
            rewards: &reward,
            extra_capacity: 0,
            extra_count: 0,
            extra: 0,
        };
        let mut transaction = 0u32;
        let f: unsafe extern "win64" fn(usize, *mut u32, *const RewardRequest, u8) =
            // SAFETY: as above.
            unsafe { std::mem::transmute(self.rva(GRANT)) };
        // SAFETY: gta6master's call: the worker copies the request before it returns.
        unsafe { f(owner, &mut transaction, &request, 2) };
        let invalid = super::read_u32(self.rva(INVALID_TRANSACTION))
            .ok_or("the invalid-transaction value does not read")?;
        if transaction == invalid {
            return Err(format!(
                "the game refused the reward (transaction {transaction:#x})"
            ));
        }
        Ok(transaction)
    }

    /// # Safety
    /// On the title's thread.
    unsafe fn player_ped(&self) -> Result<[u64; 2], String> {
        // SAFETY: forwarded; GET_PLAYER_PED (player 0), as gta6master.
        let r = unsafe { self.call(N::GET_PLAYER_PED, &[0]) }?;
        if r[0] == 0 {
            Err("there is no player".into())
        } else {
            Ok([r[0], r[1]])
        }
    }

    /// One batch of `cash`, logged.
    ///
    /// # Safety
    /// As [`Game::balance`].
    unsafe fn submit(&self, cash: &mut Cash, frame: u64) -> Result<(), String> {
        // SAFETY: forwarded.
        let before = unsafe { self.balance(cash.owner) }.ok_or("the balance does not read")?;
        let amount = cash.remaining.min(BATCH);
        let expected = before
            .checked_add(amount)
            .ok_or("the balance would overflow")?
            .min(cap_now().max(before));
        let transaction = unsafe { self.grant(cash.owner, amount) }?;
        cash.remaining -= amount;
        cash.expected = expected;
        cash.at = Instant::now();
        log(&format!(
            "update {frame}: money: batch ${amount} sent as transaction {transaction:#x}; balance ${before}, waiting for ${expected}; ${} left after it",
            cash.remaining
        ));
        Ok(())
    }

    /// Player > Money: the first batch.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn start_money(&self, amount: u32, frame: u64) -> Result<String, String> {
        missing(self)?;
        if BUSY.swap(true, Ordering::Relaxed) {
            return Err("money is already being added".into());
        }
        // SAFETY: forwarded; the gate passed.
        let started = unsafe {
            (|| {
                let ped = self.player_ped()?;
                let owner = self.inventory();
                if owner < 0x10000 {
                    return Err("the player's inventory was not given".to_owned());
                }
                let balance = self.balance(owner).ok_or("the balance does not read")?;
                log(&format!(
                    "money: +${amount} asked for; wallet (cash) before ${balance}"
                ));
                // v0.5.0: past the game's $20,000 wallet limit, lift it first, with the No wallet limit row's safe
                // write (only from $20,000 or the raised value).
                if needs_lift(balance, i64::from(amount), cap_now()) {
                    match self.set_wallet_limit(true, frame) {
                        Ok(line) => log(&format!("money: wallet limit lifted first: {line}")),
                        Err(why) => {
                            log(&format!("money: wallet limit not lifted: {why}"));
                            return Err(format!("the wallet limit could not be lifted ({why})"));
                        }
                    }
                }
                let cap = cap_now();
                let total = top_up(balance, i64::from(amount), cap).map_err(|b| at_cap(b, cap))?;
                if total == 0 {
                    return Err("no amount was asked for".to_owned());
                }
                let mut cash = Cash {
                    ped,
                    owner,
                    remaining: total,
                    expected: 0,
                    at: Instant::now(),
                    total,
                };
                log(&format!(
                    "update {frame}: money: ${amount} asked for, balance ${balance}; adding ${total} (up to the ${cap} cash limit) in {} batches; inventory {owner:#x}",
                    batches(total).len()
                ));
                self.submit(&mut cash, frame)?;
                *CASH.lock().unwrap_or_else(|e| e.into_inner()) = Some(cash);
                Ok(total)
            })()
        };
        match started {
            Ok(total) if i64::from(amount) > total => Ok(format!(
                "money: adding ${total}, up to the ${} cash limit",
                cap_now()
            )),
            Ok(total) => Ok(format!("money: adding ${total}")),
            Err(why) => {
                BUSY.store(false, Ordering::Relaxed);
                Err(format!("Money not added: {why}."))
            }
        }
    }

    /// Each update while money is being added: the balance read back, the next batch, or the end.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_money(&self, frame: u64) {
        let mut slot = CASH.lock().unwrap_or_else(|e| e.into_inner());
        let Some(cash) = slot.as_mut() else {
            BUSY.store(false, Ordering::Relaxed);
            return;
        };
        let end = |line: String, warn: bool| {
            log(&format!("update {frame}: money: {line}"));
            knobs::notify(format!("Money: {line}"), warn);
            BUSY.store(false, Ordering::Relaxed);
        };
        // SAFETY: forwarded; the gate passed when it started.
        let same = unsafe { self.player_ped() }.is_ok_and(|p| p == cash.ped)
            && unsafe { self.inventory() } == cash.owner;
        if !same {
            end(
                format!(
                    "stopped: the player changed; ${} of ${} not added",
                    cash.remaining, cash.total
                ),
                true,
            );
            *slot = None;
            return;
        }
        let Some(balance) = (unsafe { self.balance(cash.owner) }) else {
            end("stopped: the balance does not read".into(), true);
            *slot = None;
            return;
        };
        let cap = cap_now();
        if balance == cash.expected && balance >= cap && cash.remaining > 0 {
            end(
                format!(
                    "stopped at the ${cap} cash limit; balance ${balance}, ${} not added",
                    cash.remaining
                ),
                true,
            );
            *slot = None;
        } else if balance == cash.expected {
            if cash.remaining == 0 {
                end(format!("${} added; balance ${balance}", cash.total), false);
                *slot = None;
            } else if let Err(why) = unsafe { self.submit(cash, frame) } {
                end(
                    format!("stopped: {why}; ${} not added", cash.remaining),
                    true,
                );
                *slot = None;
            }
        } else if balance >= cap {
            end(
                format!(
                    "stopped: the balance is ${balance}, at the ${cap} cash limit (${} was expected)",
                    cash.expected
                ),
                true,
            );
            *slot = None;
        } else if cash.at.elapsed() > WAIT {
            end(
                format!(
                    "not confirmed: the balance is ${balance}, ${} was expected; stopped",
                    cash.expected
                ),
                true,
            );
            *slot = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(name: &str, rva: u32, size: u32, characteristics: u32) -> SectionInfo {
        SectionInfo {
            name: name.into(),
            rva,
            virtual_size: size,
            file_offset: 0,
            file_size: 0,
            characteristics,
        }
    }

    #[test]
    fn money_tops_up_to_the_cash_limit_and_refuses_at_it() {
        assert_eq!(top_up(0, 10_000, CASH_CAP), Ok(10_000));
        assert_eq!(top_up(0, 10_000_000, CASH_CAP), Ok(CASH_CAP));
        assert_eq!(top_up(15_000, 10_000, CASH_CAP), Ok(5_000));
        assert_eq!(top_up(19_999, 1, CASH_CAP), Ok(1));
        assert_eq!(top_up(CASH_CAP, 1, CASH_CAP), Err(CASH_CAP));
        assert_eq!(top_up(25_000, 100_000, CASH_CAP), Err(25_000));
    }

    #[test]
    fn money_goes_in_batches_of_at_most_100000() {
        assert_eq!(batches(10_000), vec![10_000]);
        assert_eq!(batches(250_000), vec![100_000, 100_000, 50_000]);
        assert_eq!(batches(10_000_000).len(), 100);
        assert!(batches(0).is_empty());
    }

    fn sections() -> Vec<SectionInfo> {
        vec![
            section(".text", 0x1000, 0x0600_0000, SCN_MEM_EXECUTE | SCN_MEM_READ),
            section(".rdata", 0x0660_0000, 0x0100_0000, SCN_MEM_READ),
            section(
                ".data",
                0x0A00_0000,
                0x0100_0000,
                SCN_MEM_READ | 0x8000_0000,
            ),
        ]
    }

    /// An image whose bytes are `before` right before each address and `first` at it.
    fn image(before: u8, first: u8) -> impl Fn(u32, usize) -> Option<Vec<u8>> {
        move |_, len| {
            let mut b = vec![0x48; len];
            b[0] = before;
            b[1] = first;
            Some(b)
        }
    }

    fn sorted(mut f: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
        f.sort_unstable();
        f
    }

    #[test]
    fn the_gate_wants_the_build_the_functions_and_the_sections() {
        let functions = sorted(vec![
            (BALANCE, BALANCE + 0x40),
            (GRANT, GRANT + 0x80),
            (INVENTORY, INVENTORY + 0x20),
        ]);
        let read = image(0x11, 0x22);
        let (ok, lines) = gate(BUILD, &functions, &sections(), &read);
        assert_eq!(ok, Ok(()));
        assert_eq!(lines.len(), 3);
        assert!(
            lines[0].contains("an unwind entry starts there"),
            "{}",
            lines[0]
        );
        assert!(
            gate(BUILD + 1, &functions, &sections(), &read)
                .0
                .unwrap_err()
                .contains("1.0.2.1")
        );
        let code_only = vec![section(
            ".text",
            0x1000,
            0x0F00_0000,
            SCN_MEM_EXECUTE | SCN_MEM_READ,
        )];
        assert!(
            gate(BUILD, &functions, &code_only, &read)
                .0
                .unwrap_err()
                .contains("data section")
        );
    }

    #[test]
    fn a_leaf_function_with_no_unwind_entry_after_padding_is_a_start() {
        // v0.4.1's log under Darner: no entry starts at +0x2ede700. A getter that uses no stack has none.
        let functions = sorted(vec![
            (INVENTORY - 0x40, INVENTORY - 0x13),
            (INVENTORY + 0x10, INVENTORY + 0x80),
            (BALANCE, BALANCE + 0x40),
            (GRANT, GRANT + 0x80),
        ]);
        let (ok, lines) = gate(BUILD, &functions, &sections(), &image(0xCC, 0x48));
        assert_eq!(ok, Ok(()), "{lines:?}");
        assert!(lines[0].contains("a leaf function"), "{}", lines[0]);
        assert!(lines[0].contains("[CC] 48"), "{}", lines[0]);
        assert!(
            lines[0].contains(&format!("nearest below +{:#x}", INVENTORY - 0x40)),
            "{}",
            lines[0]
        );
        // Right after an entry's end, whatever its last byte.
        let touching = sorted(vec![
            (INVENTORY - 0x40, INVENTORY),
            (BALANCE, BALANCE + 0x40),
            (GRANT, GRANT + 0x80),
        ]);
        assert_eq!(
            gate(BUILD, &touching, &sections(), &image(0xE9, 0x48)).0,
            Ok(())
        );
    }

    #[test]
    fn an_address_inside_a_function_or_on_padding_is_refused() {
        let starts = [(BALANCE, BALANCE + 0x40), (GRANT, GRANT + 0x80)];
        let with = |extra: (u32, u32)| sorted([starts.as_slice(), &[extra]].concat());
        let refused = |functions: &[(u32, u32)], read: &dyn Fn(u32, usize) -> Option<Vec<u8>>| {
            gate(BUILD, functions, &sections(), read).0.unwrap_err()
        };
        let inside = with((INVENTORY - 0x10, INVENTORY + 0x30));
        assert!(refused(&inside, &image(0xCC, 0x48)).contains("inside the function"));
        let alone = with((0x1000, 0x1010));
        assert!(refused(&alone, &image(0xCC, 0xCC)).contains("padding"));
        assert!(refused(&alone, &image(0xCC, 0xC3)).contains("bare ret"));
        assert!(refused(&alone, &image(0x8B, 0x48)).contains("byte before it (8B)"));
        assert!(refused(&alone, &|_, _| None).contains("do not read"));
        let not_code = vec![section(".rdata", 0x1000, 0x0F00_0000, SCN_MEM_READ)];
        assert!(
            gate(BUILD, &alone, &not_code, &image(0xCC, 0x48))
                .0
                .unwrap_err()
                .contains("not code")
        );
    }

    #[test]
    fn a_misaligned_address_with_no_entry_is_refused() {
        let p = place(
            0x1008,
            &[(0x1000 - 0x40, 0x1000 - 0x20)],
            &sections(),
            &image(0xCC, 0x48),
        );
        assert!(p.verdict(0x1008).unwrap_err().contains("16-byte"));
    }

    #[test]
    fn money_is_on_unless_the_ini_says_no() {
        // v0.5.0: on by default.
        assert!(leonida_menu::config::Config::default().money);
        assert!(preset("money.add.10000").is_some() && ours("money.status") && !ours("money.other"));
        assert!(!ours("money.give") && !ours("money.amount"));
    }
}
