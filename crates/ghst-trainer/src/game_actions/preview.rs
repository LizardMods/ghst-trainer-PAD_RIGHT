//! Settings > Previews (v0.5.0, acedeeno): a floating in-world preview of the highlighted vehicle list row, a few
//! metres in front of the player, frozen, without collision, invincible, spinning slowly. The lifecycle (when to
//! ask for a model, spawn, swap, delete) is the pure [`Machine`], tested below; the game calls are in
//! [`Game::keep_preview`].
//!
//! Vehicles only: the title's cheat spawn makes a vehicle and GHST finds it in the vehicle pool, and
//! `Engine::VehicleDelete` removes it. Weapons have no weapon-object creator in the NativeDB (tasks/todo.md, "no
//! CREATE_WEAPON_OBJECT"), and GHST has no object delete, so weapon rows get no preview (never a stray entity).
//!
//! The 5 in-game probes of tasks/todo.md are logged with `preview:` so the log shows what worked:
//! 1. pointer -> script reference (`Entity_MakeScriptRef`); 2. freeze + collision off + heading each step;
//! 3. delete on row change / menu close (pool count before and after); 4. a model that does not load;
//! 5. placement a few metres in front of the player.

use std::time::Duration;

/// How long a highlighted row must stay highlighted before its preview is asked for.
pub const DEBOUNCE: Duration = Duration::from_millis(350);
/// How long a requested model is waited for.
pub const MODEL_WAIT: Duration = Duration::from_secs(5);
/// How long the spawned vehicle is waited for in the pool.
pub const SPAWN_WAIT: Duration = Duration::from_secs(6);
/// The player moved this far from where the preview was placed: the preview goes.
pub const MOVE_LIMIT: f32 = 3.0;
/// Degrees per second the preview turns.
pub const SPIN_DEG_PER_S: f32 = 30.0;
/// Metres in front of the player.
pub const AHEAD: f32 = 6.0;
/// Metres above the player.
pub const ABOVE: f32 = 0.5;

/// What the highlighted row is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// A vehicle model row: its 64-bit model key.
    Vehicle(u64),
    /// A weapon row: its 32-bit hash (no preview possible).
    Weapon(u32),
}

/// What the menu shows, published by the menu thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Selection {
    pub menu_open: bool,
    pub row: Option<Row>,
}

/// The game's situation this update.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct World {
    pub enabled: bool,
    pub in_vehicle: bool,
    pub cutscene_or_faded: bool,
}

/// What the machine wants done this update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Nothing,
    /// Ask the game for the model (REQUEST_MODEL).
    Request(u64),
    /// The model is loaded: spawn it (the title's cheat spawn).
    Spawn(u64),
    /// Delete the preview entity, and release its model.
    Delete { why: &'static str },
    /// The model did not load in time: release it, nothing spawned.
    GiveUpModel(u64),
    /// The spawned vehicle did not show up: release the model.
    GiveUpSpawn(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    /// Waiting for the selection to settle.
    Settling { key: u64, since: Duration },
    /// Model asked for.
    Loading { key: u64, since: Duration },
    /// Spawn called, waiting for the vehicle in the pool.
    Spawning { key: u64, since: Duration },
    /// Preview shown.
    Shown { key: u64 },
}

#[derive(Debug, Default)]
pub struct Machine {
    phase: Option<Phase>,
    /// The selection seen last, and since when.
    seen: Option<(Option<Row>, Duration)>,
    /// A weapon row was logged (once per row).
    weapon_logged: Option<u32>,
}

impl Machine {
    fn phase(&self) -> Phase {
        self.phase.unwrap_or(Phase::Idle)
    }

    /// The model the machine is loading, spawning or showing.
    pub fn pending_key(&self) -> Option<u64> {
        match self.phase() {
            Phase::Loading { key, .. } | Phase::Spawning { key, .. } | Phase::Shown { key } => Some(key),
            _ => None,
        }
    }

    /// Whether the spawn was called and the vehicle is waited for.
    pub fn spawning(&self) -> bool {
        matches!(self.phase(), Phase::Spawning { .. })
    }

    /// The preview's model key, if one is shown.
    pub fn shown(&self) -> Option<u64> {
        match self.phase() {
            Phase::Shown { key } => Some(key),
            _ => None,
        }
    }

    /// Whether a preview entity exists or is on its way (so at most one).
    #[cfg(test)]
    pub fn busy(&self) -> bool {
        !matches!(self.phase(), Phase::Idle | Phase::Settling { .. })
    }

    /// One update. `loaded`: whether the loading model is loaded; `appeared`: whether the spawned vehicle was
    /// found; `moved`: whether the player moved or entered a vehicle since the preview was placed.
    pub fn update(
        &mut self,
        now: Duration,
        sel: Selection,
        world: World,
        loaded: bool,
        appeared: bool,
        moved: bool,
    ) -> Step {
        let wanted = if world.enabled && sel.menu_open && !world.in_vehicle && !world.cutscene_or_faded {
            sel.row
        } else {
            None
        };
        let why = if !world.enabled {
            "previews are off"
        } else if !sel.menu_open {
            "the menu closed"
        } else if world.in_vehicle {
            "you are in a vehicle"
        } else if world.cutscene_or_faded {
            "a cutscene or a fade"
        } else if moved {
            "you moved"
        } else if matches!((sel.row, self.shown()), (Some(Row::Vehicle(a)), Some(b)) if a != b) {
            "the selection changed"
        } else {
            "you left the list"
        };
        if self.seen.map(|(r, _)| r) != Some(sel.row) {
            self.seen = Some((sel.row, now));
        }
        let stable_since = self.seen.map_or(now, |(_, t)| t);
        let key_wanted = match wanted {
            Some(Row::Vehicle(k)) if !moved => Some(k),
            _ => None,
        };
        match self.phase() {
            Phase::Idle | Phase::Settling { .. } => {
                self.phase = Some(Phase::Idle);
                let Some(k) = key_wanted else { return Step::Nothing };
                if now.saturating_sub(stable_since) < DEBOUNCE {
                    self.phase = Some(Phase::Settling { key: k, since: stable_since });
                    return Step::Nothing;
                }
                self.phase = Some(Phase::Loading { key: k, since: now });
                Step::Request(k)
            }
            Phase::Loading { key, since } => {
                if key_wanted != Some(key) {
                    // Nothing spawned yet: release the model only.
                    self.phase = Some(Phase::Idle);
                    return Step::GiveUpModel(key);
                }
                if loaded {
                    self.phase = Some(Phase::Spawning { key, since: now });
                    return Step::Spawn(key);
                }
                if now.saturating_sub(since) >= MODEL_WAIT {
                    self.phase = Some(Phase::Idle);
                    return Step::GiveUpModel(key);
                }
                Step::Nothing
            }
            Phase::Spawning { key, since } => {
                if appeared {
                    self.phase = Some(Phase::Shown { key });
                    return Step::Nothing;
                }
                if now.saturating_sub(since) >= SPAWN_WAIT || key_wanted != Some(key) {
                    self.phase = Some(Phase::Idle);
                    return Step::GiveUpSpawn(key);
                }
                Step::Nothing
            }
            Phase::Shown { key } => {
                if key_wanted != Some(key) {
                    self.phase = Some(Phase::Idle);
                    return Step::Delete { why };
                }
                Step::Nothing
            }
        }
    }

    /// The preview entity was deleted by the game side (or could not be kept).
    pub fn cleared(&mut self) {
        if matches!(self.phase(), Phase::Shown { .. } | Phase::Spawning { .. }) {
            self.phase = Some(Phase::Idle);
        }
    }

    /// A weapon row highlighted: log once.
    pub fn weapon_note(&mut self, row: Option<Row>) -> Option<u32> {
        match row {
            Some(Row::Weapon(h)) if self.weapon_logged != Some(h) => {
                self.weapon_logged = Some(h);
                Some(h)
            }
            Some(Row::Weapon(_)) => None,
            _ => {
                self.weapon_logged = None;
                None
            }
        }
    }
}

/// The next heading of the spin.
pub fn spin(heading: f32, dt: f32) -> f32 {
    (heading + SPIN_DEG_PER_S * dt.clamp(0.0, 0.2)).rem_euclid(360.0)
}

use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use leonida_menu::knobs::{self, PreviewRow};
use leonida_sites::engine::Engine;

use super::Game;
use super::nat::N;

/// `super::viper_port::HAS_MODEL_LOADED(hash)`: corroborated. GHST does not poll it for its own spawns (MandyMenu: it faults off a
/// script); the preview runs on the title's thread like the deferred calls.
const IS_SCREEN_FADED_OUT: u64 = 0x20D0_07B8_0AB8_D37F;
/// worldsmith's IS_CUTSCENE_PLAYING.
const IS_CUTSCENE_PLAYING: u64 = 0x5729_0336_25ED_A6F2;
const SET_ENTITY_HEADING: u64 = 0xBA3B_9AE4_30D4_63F9;

static START: OnceLock<Instant> = OnceLock::new();

struct Live {
    machine: Machine,
    /// The preview vehicle and its script reference.
    entity: Option<(usize, [u64; 2])>,
    /// Vehicles of the model there before the spawn.
    before: Vec<usize>,
    /// Where the player stood when the preview was placed.
    anchor: Option<[f32; 3]>,
    heading: f32,
    last: Duration,
    pool_before: Option<usize>,
}

static LIVE: Mutex<Option<Live>> = Mutex::new(None);

fn plog(line: &str) {
    crate::log::line(&format!("preview: {line}"));
}

impl Game {
    /// Settings > Previews: one step of the preview each update.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn keep_preview(&self) {
        let now = START.get_or_init(Instant::now).elapsed();
        let (open, row) = knobs::preview_selection();
        let row = match row {
            Some(PreviewRow::Vehicle(name)) => Some(Row::Vehicle(super::model_key(&name))),
            Some(PreviewRow::Weapon(h)) => Some(Row::Weapon(h)),
            None => None,
        };
        let mut guard = LIVE.lock().unwrap_or_else(|e| e.into_inner());
        let live = guard.get_or_insert_with(|| Live {
            machine: Machine::default(),
            entity: None,
            before: Vec::new(),
            anchor: None,
            heading: 0.0,
            last: now,
            pool_before: None,
        });
        if let Some(h) = live.machine.weapon_note(row) {
            plog(&format!(
                "weapon {h:#010x} highlighted: no preview (this game has no weapon-object creator, and GHST has no object delete)"
            ));
        }
        // SAFETY: forwarded from this function's contract.
        let in_vehicle = unsafe { self.my_vehicle_ptr() }.is_ok();
        // SAFETY: forwarded.
        let cutscene = unsafe {
            self.native(IS_SCREEN_FADED_OUT, &[]).is_ok_and(|r| r[0] & 0xFF != 0)
                || self.native(IS_CUTSCENE_PLAYING, &[]).is_ok_and(|r| r[0] & 0xFF != 0)
        };
        let world = World {
            enabled: knobs::PREVIEWS.load(std::sync::atomic::Ordering::Relaxed),
            in_vehicle,
            cutscene_or_faded: cutscene,
        };
        let me = self.ped().and_then(|p| self.position_of(p));
        let moved = match (live.anchor, me) {
            (Some(a), Some(p)) => {
                (a[0] - p[0]).hypot(a[1] - p[1]).hypot(a[2] - p[2]) > MOVE_LIMIT
            }
            _ => false,
        };
        let key = live.machine.pending_key();
        // SAFETY: forwarded.
        let loaded = key.is_some_and(|k| unsafe { self.loaded(k) });
        if live.machine.spawning()
            && let Some(k) = key
        {
            // SAFETY: forwarded.
            unsafe { self.preview_adopt(live, k) };
        }
        let appeared = live.entity.is_some();
        let step = live
            .machine
            .update(now, Selection { menu_open: open, row }, world, loaded, appeared, moved);
        let dt = now.saturating_sub(live.last).as_secs_f32();
        live.last = now;
        // SAFETY: forwarded.
        unsafe { self.preview_step(live, step, dt) };
    }

    /// The model the machine is loading or spawning.
    unsafe fn loaded(&self, key: u64) -> bool {
        // SAFETY: forwarded; super::viper_port::HAS_MODEL_LOADED takes the model key.
        unsafe { self.native(super::viper_port::HAS_MODEL_LOADED, &[key]) }.is_ok_and(|r| r[0] & 0xFF != 0)
    }

    fn release_model(&self, key: u64) {
        // SAFETY: on the title's thread; the release native takes the model key.
        let _ = unsafe { self.native(super::viper_port::SET_MODEL_AS_NO_LONGER_NEEDED, &[key]) };
    }

    /// One step the machine asked for.
    ///
    /// # Safety
    /// On the title's thread.
    unsafe fn preview_step(&self, live: &mut Live, step: Step, dt: f32) {
        // SAFETY: forwarded.
        unsafe {
            match step {
                Step::Nothing => {}
                Step::Request(key) => {
                    live.pool_before = self.pool_live(Engine::VehiclePool).ok().map(|v| v.len());
                    let r = self.native(N::REQUEST_MODEL.hash, &[key, 1]);
                    plog(&format!("model {key:#018x} asked for: {r:?}"));
                }
                Step::Spawn(key) => {
                    let spawn = match self.spawn_function() {
                        Ok(s) => s,
                        Err(why) => {
                            plog(&format!("probe 3: not spawned: {why}"));
                            live.machine.cleared();
                            self.release_model(key);
                            return;
                        }
                    };
                    live.before = self
                        .vehicles_of(key)
                        .map(|v| v.into_iter().map(|(p, _, _)| p).collect())
                        .unwrap_or_default();
                    let call: unsafe extern "win64" fn(u64) = std::mem::transmute(spawn);
                    call(key);
                    plog(&format!(
                        "vehicle {key:#018x}: the title's spawn called ({} of that model there before)",
                        live.before.len()
                    ));
                }
                Step::Delete { why } => self.preview_delete(live, why),
                Step::GiveUpModel(key) => {
                    plog(&format!("probe 4: model {key:#018x} did not load; nothing spawned"));
                    self.release_model(key);
                }
                Step::GiveUpSpawn(key) => {
                    // Never leave a stray: a vehicle of the model that showed up late is deleted too.
                    self.preview_delete(live, "the selection changed or it did not show up in time");
                    if let Ok(seen) = self.vehicles_of(key) {
                        for (p, _, _) in seen {
                            if !live.before.contains(&p) {
                                let ok = self.delete_vehicle_ptr(p);
                                plog(&format!("probe 3: late preview vehicle {p:#x} deleted: {ok}"));
                            }
                        }
                    }
                    plog(&format!("preview {key:#018x} given up; model released"));
                    self.release_model(key);
                }
            }
            if live.entity.is_some() {
                self.preview_hold(live, dt);
            }
        }
    }

    /// Finds the spawned preview vehicle (new in the pool, of the model) and prepares it.
    ///
    /// # Safety
    /// On the title's thread.
    unsafe fn preview_adopt(&self, live: &mut Live, key: u64) {
        if live.entity.is_some() {
            return;
        }
        let Ok(seen) = self.vehicles_of(key) else { return };
        let new: Vec<usize> = seen
            .iter()
            .filter(|(p, _, in_world)| *in_world && !live.before.contains(p))
            .map(|(p, _, _)| *p)
            .collect();
        let [veh] = new[..] else {
            if new.len() > 1 {
                plog(&format!("{} new vehicles of {key:#018x}: not used as a preview", new.len()));
            }
            return;
        };
        // Probe 1: pointer -> script reference.
        let vref = match self.script_ref(veh) {
            Ok(r) => {
                plog(&format!("probe 1: pointer {veh:#x} -> script reference {:#x} {:#x}", r[0], r[1]));
                r
            }
            Err(why) => {
                plog(&format!("probe 1: pointer {veh:#x} has no script reference ({why}); deleting it"));
                self.delete_vehicle_ptr(veh);
                live.machine.cleared();
                return;
            }
        };
        // Probe 5: a few metres in front of the player.
        let ped = self.ped();
        let at = ped.and_then(|p| {
            let pos = self.position_of(p)?;
            let h = self.heading_of(p)?;
            Some([pos[0] - h.sin() * AHEAD, pos[1] + h.cos() * AHEAD, pos[2] + ABOVE])
        });
        if let Some(at) = at {
            // SAFETY: the preview vehicle is live this update.
            let set = unsafe { self.set_position(veh, at, true) };
            plog(&format!("probe 5: placed {AHEAD} m in front of you at {at:?}: {set:?}"));
        }
        live.anchor = ped.and_then(|p| self.position_of(p));
        // Probe 2: frozen, no collision, invincible.
        // SAFETY: natives on the preview's reference.
        unsafe {
            let frozen = self.native(N::FREEZE_ENTITY_POSITION.hash, &[vref[0], vref[1], 1]).is_ok();
            let collision = self
                .native(N::SET_ENTITY_COLLISION.hash, &[vref[0], vref[1], 0, 0, 0])
                .is_ok();
            let inv = self.native(N::SET_ENTITY_INVINCIBLE.hash, &[vref[0], vref[1], 1]).is_ok();
            plog(&format!(
                "probe 2: frozen {frozen}, collision off {collision}, invincible {inv}"
            ));
        }
        live.entity = Some((veh, vref));
        live.heading = 0.0;
    }

    /// Keeps the preview frozen in front and turns it.
    ///
    /// # Safety
    /// On the title's thread.
    unsafe fn preview_hold(&self, live: &mut Live, dt: f32) {
        let Some((_, vref)) = live.entity else { return };
        live.heading = spin(live.heading, dt);
        // SAFETY: natives on the preview's reference.
        unsafe {
            let _ = self.native(SET_ENTITY_HEADING, &[vref[0], vref[1], u64::from(live.heading.to_bits())]);
            let _ = self.native(N::FREEZE_ENTITY_POSITION.hash, &[vref[0], vref[1], 1]);
        }
    }

    fn delete_vehicle_ptr(&self, veh: usize) -> bool {
        let Ok(f) = self.eng(Engine::VehicleDelete) else { return false };
        // SAFETY: VIper's VEHICLE_DELETE at a site checked by its bytes: (CVehicle*, u32 0).
        unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(usize, u32)>(f)(veh, 0) };
        true
    }

    /// Probe 3: delete the preview and compare pool counts.
    ///
    /// # Safety
    /// On the title's thread.
    unsafe fn preview_delete(&self, live: &mut Live, why: &str) {
        let Some((veh, _)) = live.entity.take() else { return };
        let ok = self.delete_vehicle_ptr(veh);
        let after = self.pool_live(Engine::VehiclePool).ok().map(|v| v.len());
        plog(&format!(
            "probe 3: preview {veh:#x} deleted ({why}): {ok}; vehicle pool {:?} -> {after:?}",
            live.pool_before
        ));
        live.anchor = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON: World = World {
        enabled: true,
        in_vehicle: false,
        cutscene_or_faded: false,
    };

    fn sel(row: Option<Row>) -> Selection {
        Selection { menu_open: true, row }
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn shown(m: &mut Machine, key: u64) {
        assert_eq!(m.update(ms(0), sel(Some(Row::Vehicle(key))), ON, false, false, false), Step::Nothing);
        assert_eq!(m.update(ms(400), sel(Some(Row::Vehicle(key))), ON, false, false, false), Step::Request(key));
        assert_eq!(m.update(ms(450), sel(Some(Row::Vehicle(key))), ON, true, false, false), Step::Spawn(key));
        assert_eq!(m.update(ms(500), sel(Some(Row::Vehicle(key))), ON, true, true, false), Step::Nothing);
        assert_eq!(m.shown(), Some(key));
    }

    #[test]
    fn a_preview_waits_for_the_selection_to_settle_then_loads_then_spawns() {
        let mut m = Machine::default();
        let a = sel(Some(Row::Vehicle(1)));
        assert_eq!(m.update(ms(0), a, ON, false, false, false), Step::Nothing);
        assert_eq!(m.update(ms(300), a, ON, false, false, false), Step::Nothing);
        assert_eq!(m.update(ms(350), a, ON, false, false, false), Step::Request(1));
        assert_eq!(m.update(ms(400), a, ON, false, false, false), Step::Nothing);
        assert_eq!(m.update(ms(500), a, ON, true, false, false), Step::Spawn(1));
        assert!(m.busy());
    }

    #[test]
    fn browsing_fast_only_asks_for_the_row_it_stops_on() {
        let mut m = Machine::default();
        for (t, k) in [(0, 1), (100, 2), (200, 3)] {
            assert_eq!(m.update(ms(t), sel(Some(Row::Vehicle(k))), ON, false, false, false), Step::Nothing);
        }
        assert_eq!(m.update(ms(560), sel(Some(Row::Vehicle(3))), ON, false, false, false), Step::Request(3));
    }

    #[test]
    fn changing_the_row_deletes_the_preview_before_the_next_one() {
        let mut m = Machine::default();
        shown(&mut m, 1);
        assert_eq!(
            m.update(ms(900), sel(Some(Row::Vehicle(2))), ON, false, false, false),
            Step::Delete { why: "the selection changed" }
        );
        assert_eq!(m.shown(), None);
        assert!(!m.busy());
        // The next preview only after the debounce, so the old one is gone first.
        assert_eq!(m.update(ms(1000), sel(Some(Row::Vehicle(2))), ON, false, false, false), Step::Nothing);
        assert_eq!(m.update(ms(1300), sel(Some(Row::Vehicle(2))), ON, false, false, false), Step::Request(2));
    }

    #[test]
    fn leaving_the_list_closing_the_menu_moving_or_entering_a_vehicle_deletes_it() {
        for (s, w, moved, why) in [
            (sel(None), ON, false, "you left the list"),
            (Selection { menu_open: false, row: Some(Row::Vehicle(1)) }, ON, false, "the menu closed"),
            (sel(Some(Row::Vehicle(1))), ON, true, "you moved"),
            (
                sel(Some(Row::Vehicle(1))),
                World { in_vehicle: true, ..ON },
                false,
                "you are in a vehicle",
            ),
            (
                sel(Some(Row::Vehicle(1))),
                World { cutscene_or_faded: true, ..ON },
                false,
                "a cutscene or a fade",
            ),
            (
                sel(Some(Row::Vehicle(1))),
                World { enabled: false, ..ON },
                false,
                "previews are off",
            ),
        ] {
            let mut m = Machine::default();
            shown(&mut m, 1);
            assert_eq!(m.update(ms(800), s, w, false, false, moved), Step::Delete { why });
            assert!(!m.busy());
        }
    }

    #[test]
    fn a_model_that_does_not_load_is_given_up_and_nothing_is_spawned() {
        let mut m = Machine::default();
        let a = sel(Some(Row::Vehicle(9)));
        m.update(ms(0), a, ON, false, false, false);
        assert_eq!(m.update(ms(400), a, ON, false, false, false), Step::Request(9));
        assert_eq!(m.update(ms(5000), a, ON, false, false, false), Step::Nothing);
        assert_eq!(m.update(ms(5400), a, ON, false, false, false), Step::GiveUpModel(9));
        assert!(!m.busy());
    }

    #[test]
    fn nothing_starts_in_a_vehicle_or_with_previews_off_or_on_a_weapon_row() {
        let mut m = Machine::default();
        let a = sel(Some(Row::Vehicle(1)));
        m.update(ms(0), a, World { in_vehicle: true, ..ON }, false, false, false);
        assert_eq!(m.update(ms(1000), a, World { in_vehicle: true, ..ON }, false, false, false), Step::Nothing);
        m.update(ms(0), a, World { enabled: false, ..ON }, false, false, false);
        assert_eq!(m.update(ms(1000), a, World { enabled: false, ..ON }, false, false, false), Step::Nothing);
        let w = sel(Some(Row::Weapon(5)));
        m.update(ms(0), w, ON, false, false, false);
        assert_eq!(m.update(ms(1000), w, ON, false, false, false), Step::Nothing);
    }

    #[test]
    fn a_spawn_that_never_shows_up_is_given_up() {
        let mut m = Machine::default();
        let a = sel(Some(Row::Vehicle(4)));
        m.update(ms(0), a, ON, false, false, false);
        m.update(ms(400), a, ON, false, false, false);
        assert_eq!(m.update(ms(450), a, ON, true, false, false), Step::Spawn(4));
        assert_eq!(m.update(ms(6500), a, ON, true, false, false), Step::GiveUpSpawn(4));
    }

    #[test]
    fn weapon_rows_are_noted_once() {
        let mut m = Machine::default();
        assert_eq!(m.weapon_note(Some(Row::Weapon(7))), Some(7));
        assert_eq!(m.weapon_note(Some(Row::Weapon(7))), None);
        assert_eq!(m.weapon_note(None), None);
        assert_eq!(m.weapon_note(Some(Row::Weapon(7))), Some(7));
    }

    #[test]
    fn the_spin_turns_slowly_and_wraps() {
        assert!((spin(0.0, 0.1) - 3.0).abs() < 1e-4);
        assert!((spin(359.0, 0.1) - 2.0).abs() < 1e-3);
    }
}
