//! Player > Money > Set cash past $20,000 (RISKY): writes the cash item's amount itself, after KillianG's
//! gta6-mod-sdk `src/game/wallet.cpp` and `docs/build-6AF783D4.md` "Wallet" (MIT). The way, the offsets and the
//! byte signatures are theirs; the code is GHST's.
//!
//! The game's own reward (the Add money row) stops at the $20,000 cash limit. Cash is an inventory item
//! (`currency_cash`), and its 64-bit amount at item `+0x18` is the balance, so this row finds that item the way the
//! game's balance getter does and writes a new amount, at most [`MAX_CASH`]. Whether the game keeps an amount over
//! $20,000 (or resets it, or refuses it in a purchase or a save) is not known: GHST reads it back after
//! [`RECHECK`] and logs what it sees.
//!
//! On top of the Add money gate (1.0.2.1's stamp, three function starts, `money = yes`), every function this
//! row calls must start with KillianG's bytes ([`SIGNATURES`]), and before it writes, three readings must agree:
//! the item's amount, the game's balance getter (+0xb1ef00, what Add money reads) and the game's cash getter
//! (+0xb7c9e0, what KillianG reads). Every memory read of the game's objects goes through `ReadProcessMemory`,
//! so a wrong pointer fails the read instead of crashing; the game's functions are called directly (Rust has no
//! SEH), which is why the signatures must match first. The player must be Jason or Lucia.
//!
//! The owner passed to the game's inventory functions is what gta6master's inventory getter (+0x2ede700) gives,
//! the object Add money passes to the balance getter. KillianG passes the player's ped to the same getter and
//! mirrors it here, so both are the object the getter reads (`+0x0c` id, `+0x10` storage).
//!
//! Player > Money > No wallet limit (from v0.4.9) follows the method of worldsmith by worldsmithh
//! (WorldSmithTrainerVI, GPL-3.0-or-later, `core/src/wallet.rs`): see NOTICE.md. No worldsmith code is copied.

use std::sync::atomic::Ordering;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use leonida_menu::knobs;
use leonida_menu::peds;

use super::super::Game;
use super::{BUSY, CASH_CAP, CASH_CURRENCY, CASH_ITEM, NO_LIMIT, missing};
use crate::log::line as log;
use crate::mem;

/// The most this row sets (KillianG stops at $2,000,000,000; acedeeno asked for $2,000,000).
pub const MAX_CASH: i64 = 2_000_000;
/// How long after the write the amount is read again, to see whether the game put it back.
pub const RECHECK: Duration = Duration::from_secs(5);

const ITEM_QUANTITY: usize = 0x18;
const ITEM_DEFINITION: usize = 0x38;
const DEFINITION_HASH: usize = 0x08;

/// KillianG `wallet.cpp:18-31`: the game's functions this row uses.
const LOCAL_BANK: u32 = 0x00B7_C910;
const LOCAL_STASH: u32 = 0x00B7_C990;
const LOCAL_CASH: u32 = 0x00B7_C9E0;
const LOCAL_TOTAL: u32 = 0x00B7_CA30;
const INVENTORY_READY: u32 = 0x0012_9270;
const CURRENCY_DEFINITION: u32 = 0x0333_8D40;
const INVENTORY_FOR_EACH: u32 = 0x02EB_7360;
const ITEM_LOOKUP: u32 = 0x02EB_6CA0;
const CALLBACK_COPY16: u32 = 0x008D_04C0;
const CALLBACK_NOOP: u32 = 0x0000_4380;
const WALLET_HUD_UPDATE: u32 = 0x00B7_CA60;

/// KillianG `wallet.cpp:33-45`: the first 12 bytes of each function on 1.0.2.1.
pub const SIGNATURES: [(&str, u32, [u8; 12]); 11] = [
    (
        "wallet HUD update",
        WALLET_HUD_UPDATE,
        [
            0x48, 0x83, 0xEC, 0x48, 0x48, 0x8D, 0x44, 0x24, 0x40, 0x4C, 0x8D, 0x5C,
        ],
    ),
    (
        "bank getter",
        LOCAL_BANK,
        [
            0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x05, 0x1D, 0xA5, 0xFD, 0x09, 0x48,
        ],
    ),
    (
        "stash getter",
        LOCAL_STASH,
        [
            0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x05, 0x9D, 0xA4, 0xFD, 0x09, 0x48,
        ],
    ),
    (
        "cash getter",
        LOCAL_CASH,
        [
            0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x05, 0x4D, 0xA4, 0xFD, 0x09, 0x48,
        ],
    ),
    (
        "total getter",
        LOCAL_TOTAL,
        [
            0x48, 0x83, 0xEC, 0x28, 0x48, 0x8B, 0x05, 0xFD, 0xA3, 0xFD, 0x09, 0x48,
        ],
    ),
    (
        "inventory ready",
        INVENTORY_READY,
        [
            0x48, 0x89, 0xD0, 0x48, 0x85, 0xD2, 0x74, 0x0A, 0x89, 0xCA, 0x48, 0x89,
        ],
    ),
    (
        "currency definition",
        CURRENCY_DEFINITION,
        [
            0x56, 0x48, 0x8B, 0x05, 0x58, 0xE8, 0x87, 0x07, 0x48, 0x85, 0xC0, 0x74,
        ],
    ),
    (
        "inventory for-each",
        INVENTORY_FOR_EACH,
        [
            0x41, 0x56, 0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xF8, 0x00, 0x00, 0x00,
        ],
    ),
    (
        "item lookup",
        ITEM_LOOKUP,
        [
            0x56, 0x57, 0x66, 0x85, 0xD2, 0x74, 0x6D, 0x0F, 0xB7, 0xD2, 0xC1, 0xE2,
        ],
    ),
    (
        "callback copy",
        CALLBACK_COPY16,
        [
            0x48, 0x85, 0xC9, 0x74, 0x08, 0xC5, 0xF8, 0x10, 0x02, 0xC5, 0xF8, 0x11,
        ],
    ),
    (
        "callback destroy",
        CALLBACK_NOOP,
        [
            0xC3, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC,
        ],
    ),
];

static GATE: OnceLock<Result<(), String>> = OnceLock::new();

/// Checks every signature with `read(rva, len)` over the mapped image; the lines say what each saw.
pub fn signatures_gate(
    read: &dyn Fn(u32, usize) -> Option<Vec<u8>>,
) -> (Result<(), String>, Vec<String>) {
    let mut lines = Vec::new();
    let mut verdict = Ok(());
    for (name, rva, want) in SIGNATURES {
        let got = read(rva, want.len());
        let ok = got.as_deref() == Some(&want[..]);
        lines.push(format!(
            "the {name} at +{rva:#x}: {} (bytes {})",
            if ok {
                "matches KillianG's signature"
            } else {
                "DOES NOT MATCH KillianG's signature"
            },
            got.as_deref().map_or_else(|| "unreadable".to_owned(), hex)
        ));
        if !ok && verdict.is_ok() {
            verdict = Err(format!(
                "the {name} at +{rva:#x} does not match KillianG's signature"
            ));
        }
    }
    (verdict, lines)
}

fn hex(b: &[u8]) -> String {
    b.iter()
        .map(|x| format!("{x:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Logs and keeps [`signatures_gate`]'s verdict; `build_ok` is whether the Money gate ([`super::check`]) passed.
pub fn check(base: usize, build_ok: bool) {
    let verdict = if build_ok {
        let read = |rva: u32, len: usize| mem::read_vec(base + rva as usize, len);
        let (verdict, lines) = signatures_gate(&read);
        for line in lines {
            log(&format!("set cash gate: {line}"));
        }
        verdict
    } else {
        Err("the Money gate did not pass (see the money gate: lines)".to_owned())
    };
    log(&format!(
        "set cash gate: {}",
        verdict.as_ref().map_or_else(
            |why| format!("off: {why}"),
            |()| "all signatures match".to_owned()
        )
    ));
    let _ = GATE.set(verdict);
}

/// Why Set cash is off, if it is.
pub fn missing_here(game: &Game) -> Result<(), String> {
    missing(game)?;
    match GATE.get() {
        Some(Ok(())) => Ok(()),
        Some(Err(why)) => Err(format!("Not in this executable: {why}.")),
        None => Err("Not yet: the executable has not been checked.".into()),
    }
}

/// The amount Set cash writes: `before` plus `asked`, at most [`MAX_CASH`]; `None` when that is no more.
pub fn new_amount(before: i64, asked: i64) -> Option<i64> {
    let after = before.saturating_add(asked.max(0)).min(MAX_CASH);
    (after > before).then_some(after)
}

/// A believable balance (KillianG's bound).
fn plausible(v: i64) -> bool {
    (0..=1_000_000_000_000).contains(&v)
}

/// The three readings of the cash, which must agree before a write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Readings {
    /// The cash item's amount (`+0x18`).
    pub item: i64,
    /// The game's balance getter (+0xb1ef00), what Add money reads.
    pub balance: Option<i64>,
    /// The game's cash getter (+0xb7c9e0).
    pub cash: Option<i64>,
}

impl Readings {
    pub fn agree(&self) -> bool {
        self.balance == Some(self.item) && self.cash == Some(self.item)
    }

    pub fn describe(&self) -> String {
        let show = |v: Option<i64>| v.map_or_else(|| "unreadable".to_owned(), |v| format!("${v}"));
        format!(
            "item amount ${}, balance getter +0xb1ef00 {}, cash getter +0xb7c9e0 {}",
            self.item,
            show(self.balance),
            show(self.cash)
        )
    }
}

struct Recheck {
    owner: usize,
    wrote: i64,
    before: i64,
    at: Instant,
}
static RECHECKING: Mutex<Option<Recheck>> = Mutex::new(None);

/// The cash item definition's limits: a table of 16-byte entries at `+0x40`, their count (u16) at `+0x48`; an
/// entry holds an i64 limit at `+0` and a slot hash at `+8`. The wallet slot (`0xF8248DC6`) holds $20,000, the
/// cash the player can carry. Method and values: worldsmith by worldsmithh (`core/src/wallet.rs`,
/// `core/src/build.rs`, GPL-3.0-or-later), which lifts that limit to `0x7FFFFFFF` for its "No wallet limit".
const DEF_TABLE: usize = 0x40;
const DEF_COUNT: usize = 0x48;
const ENTRY: usize = 16;
const ENTRY_SLOT: usize = 8;
pub const WALLET_SLOT: u32 = 0xF824_8DC6;
pub const STOCK_LIMIT: i64 = 20_000;
pub const RAISED_LIMIT: i64 = 0x7FFF_FFFF;
/// More entries than this is not the table.
const MAX_ENTRIES: usize = 256;

/// Where in `table` (16-byte entries) the entry of `slot` is, as a byte offset.
pub fn find_entry(table: &[u8], slot: u32) -> Option<usize> {
    table
        .as_chunks::<ENTRY>()
        .0
        .iter()
        .position(|e| u32::from_le_bytes(e[ENTRY_SLOT..ENTRY_SLOT + 4].try_into().unwrap()) == slot)
        .map(|i| i * ENTRY)
}

/// What to write into the wallet limit entry to turn No wallet limit `on` or off; `None` when it already is.
/// Only the stock $20,000 and the raised value are touched: any other value is left alone.
pub fn limit_change(current: i64, on: bool) -> Result<Option<i64>, String> {
    match (current, on) {
        (STOCK_LIMIT, true) => Ok(Some(RAISED_LIMIT)),
        (RAISED_LIMIT, false) => Ok(Some(STOCK_LIMIT)),
        (RAISED_LIMIT, true) | (STOCK_LIMIT, false) => Ok(None),
        (other, _) => Err(format!(
            "the wallet limit entry holds {other}, neither ${STOCK_LIMIT} nor the raised value; left alone"
        )),
    }
}

/// The game's inplace callback: a 0x50-byte payload, then invoke, copy and destroy (KillianG `wallet.cpp:63-73`).
#[repr(C, align(16))]
struct GameCallback {
    payload: [usize; 10],
    invoke: usize,
    copy: usize,
    destroy: usize,
}
const _: () = assert!(std::mem::offset_of!(GameCallback, invoke) == 0x50);
const _: () = assert!(std::mem::offset_of!(GameCallback, destroy) == 0x60);

struct Scan {
    lookup: usize,
    items: [usize; 8],
    count: usize,
}

/// Called by the game's for-each for each container: the cash item in it, if any (KillianG `wallet.cpp:107-116`).
unsafe extern "win64" fn collect(payload: *mut usize, element: usize, variant: u32) -> u32 {
    // SAFETY: the payload's first word is the `Scan` this file put there, alive for the for-each call.
    let scan = unsafe { &mut *(*payload as *mut Scan) };
    let list = mem::read_u64(element + 0x08).unwrap_or(0) as usize;
    let mut count = [0u8; 2];
    if list == 0 || !mem::read(element + 0x10, &mut count) {
        return 1;
    }
    let lookup: unsafe extern "win64" fn(usize, u16, u32, u32) -> usize =
        // SAFETY: the item lookup, its signature checked.
        unsafe { std::mem::transmute(scan.lookup) };
    // SAFETY: the list and count the game gave this element, as the game's balance getter passes them.
    let item = unsafe { lookup(list, u16::from_le_bytes(count), CASH_ITEM, variant) };
    if item != 0 && scan.count < scan.items.len() {
        scan.items[scan.count] = item;
        scan.count += 1;
    }
    1
}

impl Game {
    fn getter(&self, rva: u32) -> i64 {
        // SAFETY: one of the four balance getters, its signature checked; they take nothing.
        unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn() -> i64>(self.rva(rva))() }
    }

    /// The cash items of `owner`, found as the game's balance getter finds them.
    ///
    /// # Safety
    /// On the title's thread; the gates passed; `owner` is what [`Game::inventory`] gave.
    unsafe fn cash_items(&self, owner: usize) -> Result<Vec<usize>, String> {
        let id = super::super::read_u32(owner + 0x0C).ok_or("the inventory's id does not read")?;
        let storage = mem::read_u64(owner + 0x10).ok_or("the inventory's storage does not read")?;
        let ready: unsafe extern "win64" fn(u32, u64) -> u32 =
            // SAFETY: signature checked.
            unsafe { std::mem::transmute(self.rva(INVENTORY_READY)) };
        // SAFETY: as the game's balance getter calls it, with the owner's id and storage.
        if unsafe { ready(id, storage) } == 0 {
            return Err("the inventory is not ready".into());
        }
        let definition: unsafe extern "win64" fn(u32) -> usize =
            // SAFETY: signature checked.
            unsafe { std::mem::transmute(self.rva(CURRENCY_DEFINITION)) };
        // SAFETY: takes a currency hash.
        let currency = unsafe { definition(CASH_CURRENCY) };
        if currency == 0 {
            return Err("the cash currency is not known yet".into());
        }
        let mut scan = Scan {
            lookup: self.rva(ITEM_LOOKUP),
            items: [0; 8],
            count: 0,
        };
        let mut payload = [0usize; 10];
        payload[0] = &raw mut scan as usize;
        let mut callback = GameCallback {
            payload,
            invoke: collect as *const () as usize,
            copy: self.rva(CALLBACK_COPY16),
            destroy: self.rva(CALLBACK_NOOP),
        };
        let for_each: unsafe extern "win64" fn(usize, usize, *mut GameCallback) =
            // SAFETY: signature checked.
            unsafe { std::mem::transmute(self.rva(INVENTORY_FOR_EACH)) };
        // SAFETY: as KillianG calls it; `scan` and `callback` outlive the call.
        unsafe { for_each(owner, currency, &mut callback) };
        Ok(scan.items[..scan.count].to_vec())
    }

    /// The one cash item of `owner` and the three readings.
    ///
    /// # Safety
    /// As [`Game::cash_items`].
    unsafe fn cash_item(&self, owner: usize) -> Result<(usize, Readings), String> {
        // SAFETY: forwarded.
        let items = unsafe { self.cash_items(owner) }?;
        let [item] = items[..] else {
            return Err(format!("{} cash items were found, not one", items.len()));
        };
        let definition = mem::read_u64(item + ITEM_DEFINITION).unwrap_or(0) as usize;
        let hash = super::super::read_u32(definition + DEFINITION_HASH);
        if definition == 0 || hash != Some(CASH_ITEM) {
            return Err(format!(
                "the item at {item:#x} is not cash (type {hash:x?})"
            ));
        }
        let amount = mem::read_u64(item + ITEM_QUANTITY)
            .map(|v| v as i64)
            .filter(|v| plausible(*v))
            .ok_or("the cash item's amount does not read")?;
        let readings = Readings {
            item: amount,
            // SAFETY: forwarded; the gate passed.
            balance: unsafe { self.balance(owner) },
            cash: Some(self.getter(LOCAL_CASH)).filter(|v| plausible(*v)),
        };
        Ok((item, readings))
    }

    /// Player > Money > Set cash: writes the new amount once, then reads it back after [`RECHECK`].
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(in super::super) unsafe fn set_cash(
        &self,
        amount: u32,
        frame: u64,
    ) -> Result<String, String> {
        missing_here(self)?;
        if BUSY.swap(true, Ordering::Relaxed) {
            return Err("money is already being added".into());
        }
        // SAFETY: forwarded; the gates passed.
        let done = unsafe { self.set_cash_now(amount, frame) };
        if done.is_err() {
            BUSY.store(false, Ordering::Relaxed);
        }
        done.map_err(|why| format!("Cash not set: {why}."))
    }

    unsafe fn set_cash_now(&self, amount: u32, frame: u64) -> Result<String, String> {
        // SAFETY: forwarded.
        let model = unsafe { self.player_model() }?;
        if model != peds::JASON && model != peds::LUCIA {
            return Err(
                "story mode only: play as Jason or Lucia (switch back from another character)"
                    .into(),
            );
        }
        // SAFETY: forwarded.
        let owner = unsafe { self.inventory() };
        if owner < 0x10000 {
            return Err("the player's inventory was not given".into());
        }
        // SAFETY: forwarded.
        let (item, before) = unsafe { self.cash_item(owner) }?;
        log(&format!(
            "update {frame}: set cash (RISKY): before: {}; cash item at {item:#x}",
            before.describe()
        ));
        if !before.agree() {
            return Err(format!(
                "the game's readings of the cash do not agree ({}); nothing written",
                before.describe()
            ));
        }
        let Some(after) = new_amount(before.item, i64::from(amount)) else {
            return Err(format!(
                "the player already carries ${}, the most Set cash sets is ${MAX_CASH}",
                before.item
            ));
        };
        if !mem::write(item + ITEM_QUANTITY, &after.to_le_bytes()) {
            return Err("the cash item's amount could not be written".into());
        }
        // SAFETY: forwarded.
        let now = unsafe { self.cash_item(owner) };
        let hud = self.post_hud();
        log(&format!(
            "update {frame}: set cash (RISKY): wrote ${after} (was ${}); right after: {}; {hud}",
            before.item,
            now.as_ref().map_or_else(
                |why| format!("re-read failed: {why}"),
                |(_, r)| r.describe()
            ),
        ));
        *RECHECKING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Recheck {
            owner,
            wrote: after,
            before: before.item,
            at: Instant::now(),
        });
        Ok(format!(
            "Set cash (RISKY): ${} -> ${after}; checking in {} s if the game keeps it (back up your save first).",
            before.item,
            RECHECK.as_secs()
        ))
    }

    /// Posts the HUD's "wallet updated" message with the four balances, as the game's wallet handler does.
    fn post_hud(&self) -> String {
        let (cash, stash, bank, total) = (
            self.getter(LOCAL_CASH),
            self.getter(LOCAL_STASH),
            self.getter(LOCAL_BANK),
            self.getter(LOCAL_TOTAL),
        );
        let post: unsafe extern "win64" fn(i64, i64, i64, i64) =
            // SAFETY: signature checked.
            unsafe { std::mem::transmute(self.rva(WALLET_HUD_UPDATE)) };
        // SAFETY: as the game's wallet-changed handler calls it.
        unsafe { post(total, cash, stash, bank) };
        format!(
            "HUD update posted (total ${total}, cash ${cash}, stash ${stash}, bank ${bank}); the HUD may redraw only on the next purchase"
        )
    }

    /// The wallet limit entry of the cash item `item`: its address and the i64 it holds.
    fn wallet_limit_entry(&self, item: usize) -> Result<(usize, i64), String> {
        let definition = mem::read_u64(item + ITEM_DEFINITION).unwrap_or(0) as usize;
        if definition == 0
            || super::super::read_u32(definition + DEFINITION_HASH) != Some(CASH_ITEM)
        {
            return Err("the cash item's definition does not read".into());
        }
        let table = mem::read_u64(definition + DEF_TABLE).unwrap_or(0) as usize;
        let mut count = [0u8; 2];
        if table < 0x10000 || !mem::read(definition + DEF_COUNT, &mut count) {
            return Err("the cash definition's limit table does not read".into());
        }
        let count = usize::from(u16::from_le_bytes(count));
        if count == 0 || count > MAX_ENTRIES {
            return Err(format!(
                "the cash definition's limit table has {count} entries, not 1 to {MAX_ENTRIES}"
            ));
        }
        let bytes = mem::read_vec(table, count * ENTRY)
            .ok_or("the cash definition's limit table is not readable")?;
        let at = find_entry(&bytes, WALLET_SLOT)
            .ok_or("the cash definition has no wallet limit entry (slot 0xf8248dc6)")?;
        let current = i64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
        Ok((table + at, current))
    }

    /// Player > Money > No wallet limit: lifts the cash definition's wallet limit from $20,000 to
    /// `0x7FFFFFFF`, or puts $20,000 back (worldsmith by worldsmithh's way, `core/src/wallet.rs`).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(in super::super) unsafe fn set_wallet_limit(
        &self,
        on: bool,
        frame: u64,
    ) -> Result<String, String> {
        missing_here(self)?;
        // SAFETY: forwarded; the gates passed.
        let owner = unsafe { self.inventory() };
        if owner < 0x10000 {
            return Err("No wallet limit: the player's inventory was not given.".into());
        }
        // SAFETY: as above.
        let items =
            unsafe { self.cash_items(owner) }.map_err(|w| format!("No wallet limit: {w}."))?;
        let mut seen = Vec::new();
        for item in items {
            let (at, current) = self
                .wallet_limit_entry(item)
                .map_err(|w| format!("No wallet limit: {w}."))?;
            if seen.iter().any(|&(a, _)| a == at) {
                continue;
            }
            seen.push((at, current));
        }
        let [(at, current)] = seen[..] else {
            return Err(format!(
                "No wallet limit: {} different wallet limit entries were found, not one; nothing written.",
                seen.len()
            ));
        };
        let change = limit_change(current, on).map_err(|w| format!("No wallet limit: {w}."))?;
        let Some(to) = change else {
            NO_LIMIT.store(on, Ordering::Relaxed);
            return Ok(format!(
                "No wallet limit is already {}: the wallet limit entry holds {current}.",
                if on { "on" } else { "off" }
            ));
        };
        if !mem::write(at, &to.to_le_bytes()) {
            return Err("No wallet limit: the wallet limit entry could not be written.".into());
        }
        let back = mem::read_u64(at).map(|v| v as i64);
        log(&format!(
            "update {frame}: no wallet limit {}: entry at {at:#x} was {current}, written {to}, reads {back:?}",
            if on { "on" } else { "off" }
        ));
        if back != Some(to) {
            return Err(
                "No wallet limit: the wallet limit entry did not keep the new value.".into(),
            );
        }
        NO_LIMIT.store(on, Ordering::Relaxed);
        Ok(if on {
            "No wallet limit on: the wallet limit went from $20,000 to $2,147,483,647. Add money now goes past $20,000. Turn it off to put $20,000 back.".to_owned()
        } else {
            "No wallet limit off: the wallet limit is $20,000 again.".to_owned()
        })
    }
    /// Each update while Set cash waits: after [`RECHECK`], the amount read again and the end. `false` when Set
    /// cash is not waiting.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(in super::super) unsafe fn keep_set_cash(&self, frame: u64) -> bool {
        let mut slot = RECHECKING.lock().unwrap_or_else(|e| e.into_inner());
        let Some(r) = slot.as_ref() else { return false };
        if r.at.elapsed() < RECHECK {
            return true;
        }
        // SAFETY: forwarded; the same owner if the inventory getter still gives it.
        let same = unsafe { self.inventory() } == r.owner;
        let (line, warn) = if !same {
            (
                "re-check skipped: the player's inventory changed".to_owned(),
                true,
            )
        } else {
            // SAFETY: as above.
            match unsafe { self.cash_item(r.owner) } {
                Err(why) => (format!("re-check failed: {why}"), true),
                Ok((_, now)) if now.item == r.wrote && now.agree() => (
                    format!(
                        "${} kept {} s later ({}); spend some to see if purchases take it",
                        r.wrote,
                        RECHECK.as_secs(),
                        now.describe()
                    ),
                    false,
                ),
                Ok((_, now)) => (
                    format!(
                        "NOT kept: wrote ${} (was ${}), {} s later {}{}",
                        r.wrote,
                        r.before,
                        RECHECK.as_secs(),
                        now.describe(),
                        if now.item <= CASH_CAP {
                            "; the game seems to put it back"
                        } else {
                            ""
                        }
                    ),
                    true,
                ),
            }
        };
        log(&format!("update {frame}: set cash (RISKY): {line}"));
        knobs::notify(format!("Set cash: {line}"), warn);
        *slot = None;
        BUSY.store(false, Ordering::Relaxed);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_cash_adds_up_to_two_million() {
        assert_eq!(new_amount(20_000, 100_000), Some(120_000));
        assert_eq!(new_amount(20_000, 10_000_000), Some(MAX_CASH));
        assert_eq!(new_amount(1_990_000, 100_000), Some(MAX_CASH));
        assert_eq!(new_amount(MAX_CASH, 10_000), None);
        assert_eq!(new_amount(3_000_000, 10_000), None);
        assert_eq!(new_amount(0, 0), None);
    }

    #[test]
    fn readings_must_all_agree() {
        let r = Readings {
            item: 20_000,
            balance: Some(20_000),
            cash: Some(20_000),
        };
        assert!(r.agree());
        assert!(
            !Readings {
                cash: Some(19_000),
                ..r
            }
            .agree()
        );
        assert!(!Readings { balance: None, ..r }.agree());
        assert!(r.describe().contains("cash getter +0xb7c9e0 $20000"));
    }

    #[test]
    fn every_signature_must_match() {
        let good = |rva: u32, len: usize| {
            SIGNATURES
                .iter()
                .find(|s| s.1 == rva)
                .map(|s| s.2[..len].to_vec())
        };
        let (verdict, lines) = signatures_gate(&good);
        assert!(verdict.is_ok());
        assert_eq!(lines.len(), SIGNATURES.len());
        let one_off = |rva: u32, len: usize| {
            let mut b = good(rva, len)?;
            if rva == ITEM_LOOKUP {
                b[11] ^= 1;
            }
            Some(b)
        };
        let (verdict, lines) = signatures_gate(&one_off);
        assert!(verdict.unwrap_err().contains("item lookup"));
        assert!(lines.iter().any(|l| l.contains("DOES NOT MATCH")));
        let unreadable =
            |rva: u32, len: usize| (rva != LOCAL_CASH).then(|| good(rva, len)).flatten();
        assert!(
            signatures_gate(&unreadable)
                .0
                .unwrap_err()
                .contains("cash getter")
        );
    }

    #[test]
    fn signatures_are_killiangs() {
        assert_eq!(SIGNATURES.len(), 11);
        assert_eq!(SIGNATURES[3].1, 0x00B7_C9E0);
        assert_eq!(SIGNATURES[10].2[0], 0xC3);
        let mut rvas: Vec<u32> = SIGNATURES.iter().map(|s| s.1).collect();
        rvas.sort_unstable();
        rvas.dedup();
        assert_eq!(rvas.len(), 11);
    }

    fn entry(limit: i64, slot: u32) -> Vec<u8> {
        let mut e = limit.to_le_bytes().to_vec();
        e.extend_from_slice(&slot.to_le_bytes());
        e.extend_from_slice(&[0; 4]);
        e
    }

    #[test]
    fn the_wallet_limit_entry_is_found_by_its_slot() {
        let t = [
            entry(400_000, 0x9E5F_7B71),
            entry(20_000, WALLET_SLOT),
            entry(-1, 1),
        ]
        .concat();
        assert_eq!(find_entry(&t, WALLET_SLOT), Some(16));
        assert_eq!(find_entry(&t, 0x1234), None);
        assert_eq!(
            find_entry(&t[..40], WALLET_SLOT),
            Some(16),
            "a cut-off last entry is ignored"
        );
        assert_eq!(find_entry(&[], WALLET_SLOT), None);
    }

    #[test]
    fn the_wallet_limit_only_moves_between_stock_and_raised() {
        assert_eq!(limit_change(20_000, true), Ok(Some(RAISED_LIMIT)));
        assert_eq!(limit_change(RAISED_LIMIT, false), Ok(Some(STOCK_LIMIT)));
        assert_eq!(limit_change(RAISED_LIMIT, true), Ok(None));
        assert_eq!(limit_change(20_000, false), Ok(None));
        assert!(limit_change(50_000, true).is_err());
        assert!(limit_change(-1, false).is_err());
    }
}
