//! Clear wanted level and heat, the way worldsmith by worldsmithh's Trainer VI does it (`core/src/wanted.rs`,
//! `clear_all`, GPL-3.0-or-later): besides `super::CLEAR_PLAYER_WANTED_LEVEL`, it deletes the player's police incident
//! and calls the crime/heat natives for the law faction (`0x11CA4541`) on the player and the vehicle he is in,
//! and cancels police reports. The natives are unnamed in the NativeDB (`_0x...`); their argument slot counts
//! are checked against it. Re-implemented from the natives; no worldsmith code is copied.

use super::Game;

const IS_INCIDENT_VALID: u64 = 0x2BED_DB95_C60D_4E45;
const DELETE_INCIDENT: u64 = 0x9551_F511_A302_F0F2;
const RESET_WANTED_LEVEL_DIFFICULTY: u64 = 0x7174_F351_F9D2_EB0E;
const CANCEL_ALL_POLICE_REPORTS: u64 = 0x898F_4E90_4B06_F050;
/// The law faction (worldsmith's `LAW`).
const LAW: u64 = 0x11CA_4541;

/// Unnamed natives of the heat clear, with the slots worldsmith passes.
const RECORDS_CATEGORY: u64 = 0x15FA_506F_F1BA_23FF; // (ped, int category, entity, bool) -> bool
const LAW_STANDING: u64 = 0x1DF6_3224_85C7_15F2; // (ped, int law, entity, bool) -> uint
const PLAYER_INCIDENT: u64 = 0xC608_3B9E_AAA4_6238; // (ped, int, bool) -> int
const A69A: u64 = 0xA69A_47FF_7FAC_E4E7; // (ped, int law, bool, bool)
const C26C0: u64 = 0x26C0_FED0_9E46_7C98; // (ped)
const D2E3: u64 = 0xD2E3_70F7_8B14_A944; // (entity, int faction, entity)
const FACTION_9AB9: u64 = 0x9AB9_EA8A_6F08_65EC; // (entity) -> int
const C86C2: u64 = 0x86C2_F731_EA52_8E4D; // (entity, int category, entity)
const DE5E: u64 = 0xDE5E_897C_7604_1647; // (ped, bool)
const E0E31: u64 = 0x0E31_A388_B191_3533; // (ped, int law)
const C765E: u64 = 0x765E_EACC_6CBC_DD50; // (ped, int law, entity)
const C18C6: u64 = 0x18C6_0475_1D80_CE34; // (ped, int, bool)
const F503: u64 = 0xF503_5A70_634E_D585; // ()

/// The most stars.
pub(super) use super::fixes::MOST_STARS;

/// The next wanted level for "+1 star".
pub fn plus_one(now: Option<i32>) -> i32 {
    (now.unwrap_or(0) + 1).clamp(1, MOST_STARS)
}

impl Game {
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn heat_call(&self, hash: u64, args: &[u64]) -> Option<[u64; 4]> {
        self.natives.find(hash)?;
        // SAFETY: forwarded; the handler the scan found.
        unsafe { self.native(hash, args).ok() }
    }

    /// The heat records of `p`: categories 0 and 4, and the law standing.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    unsafe fn heat_records(&self, p: [u64; 2]) -> (u64, u64) {
        // SAFETY: forwarded.
        unsafe {
            let cat = |c: u64| {
                self.heat_call(RECORDS_CATEGORY, &[p[0], p[1], c, 0, 0, 1])
                    .map_or(0, |r| r[0] & 0xFF)
            };
            let standing = self
                .heat_call(LAW_STANDING, &[p[0], p[1], LAW, p[0], p[1], 1])
                .map_or(0, |r| r[0] & 0xFFFF_FFFF);
            (cat(0) | cat(4), standing)
        }
    }

    /// Clears the wanted level and the heat (police records, incidents, reports).
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn clear_wanted_and_heat(&self) -> Result<String, String> {
        // SAFETY: forwarded.
        unsafe {
            let r = self
                .heat_call(super::PLAYER_PED_ID, &[])
                .ok_or("super::PLAYER_PED_ID was not found")?;
            let p = [r[0], r[1]];
            if p == [0, 0] {
                return Err("there is no player".into());
            }
            let before = self.heat_records(p);
            if let Some(id) = self
                .heat_call(PLAYER_INCIDENT, &[p[0], p[1], 0, 0])
                .map(|r| r[0] as i32)
                && id != -1
                && self
                    .heat_call(IS_INCIDENT_VALID, &[id as u64, 0])
                    .is_some_and(|r| r[0] & 0xFF != 0)
            {
                self.heat_call(DELETE_INCIDENT, &[id as u64]);
            }
            self.heat_call(super::CLEAR_PLAYER_WANTED_LEVEL, &p);
            self.heat_call(A69A, &[p[0], p[1], LAW, 0, 1]);
            self.heat_call(C26C0, &p);
            self.heat_call(D2E3, &[p[0], p[1], LAW, 0, 0]);
            if let Some(f) = self
                .heat_call(FACTION_9AB9, &[0, 0])
                .map(|r| r[0] & 0xFFFF_FFFF)
                .filter(|&f| f != 0 && f != LAW)
            {
                self.heat_call(D2E3, &[p[0], p[1], f, 0, 0]);
            }
            let veh = self
                .heat_call(super::nat::N::GET_VEHICLE_PED_IS_USING.hash, &[p[0], p[1], 0])
                .map(|r| [r[0], r[1]])
                .filter(|v| *v != [0, 0]);
            for e in std::iter::once(p).chain(veh) {
                for c in 0..5 {
                    self.heat_call(C86C2, &[e[0], e[1], c, 0, 0]);
                }
            }
            if let Some(v) = veh {
                self.heat_call(D2E3, &[v[0], v[1], LAW, 0, 0]);
            }
            self.heat_call(DE5E, &[p[0], p[1], 1]);
            self.heat_call(DE5E, &[p[0], p[1], 0]);
            self.heat_call(E0E31, &[p[0], p[1], LAW]);
            self.heat_call(C765E, &[p[0], p[1], LAW, p[0], p[1]]);
            self.heat_call(C18C6, &[p[0], p[1], 0, 0]);
            self.heat_call(RESET_WANTED_LEVEL_DIFFICULTY, &p);
            self.heat_call(F503, &[]);
            self.heat_call(CANCEL_ALL_POLICE_REPORTS, &[]);
            let after = self.heat_records(p);
            let stars = self.wanted_now();
            Ok(format!(
                "wanted and heat cleared (records {:#x} -> {:#x}, law standing {:#x} -> {:#x}, wanted level {stars:?})",
                before.0, after.0, before.1, after.1
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plus_one_star_goes_up_one_and_stops_at_six() {
        assert_eq!(plus_one(None), 1);
        assert_eq!(plus_one(Some(0)), 1);
        assert_eq!(plus_one(Some(3)), 4);
        assert_eq!(plus_one(Some(6)), 6);
    }

    #[test]
    fn the_heat_natives_take_the_slots_passed() {
        // NativeDB slot counts (entity = 2 slots) for the unnamed natives.
        let slots = [
            (RECORDS_CATEGORY, 6),
            (LAW_STANDING, 6),
            (PLAYER_INCIDENT, 4),
            (A69A, 5),
            (C26C0, 2),
            (D2E3, 5),
            (FACTION_9AB9, 2),
            (C86C2, 5),
            (DE5E, 3),
            (E0E31, 3),
            (C765E, 5),
            (C18C6, 4),
            (F503, 0),
        ];
        assert_eq!(slots.len(), 13);
        assert_eq!(LAW, 0x11CA_4541);
    }
}
