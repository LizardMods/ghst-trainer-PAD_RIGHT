//! God mode's fallback: the player's damage multipliers. `SET_ENTITY_INVINCIBLE` is GHST's god mode; acedeeno
//! reported God mode broken, so god mode now also sets the ped's 19 damage multipliers to 0 (and back to 1 when
//! off), the fallback worldsmith by worldsmithh's Trainer VI uses (`core/src/player.rs`, `set_god`): the title's
//! `Ped_SetDamageMultiplier` (VIper's `PED_SET_DAMAGE_MULTIPLIER`, 0x04BE3640 in 1.0.2.1, found by VIper's bytes).
//! Re-implemented; no worldsmith code is copied.

use leonida_sites::engine::{self as eng, Engine};

use super::Game;

/// The value that drops the damage (VIper: below 1e-6).
const NO_DAMAGE: f32 = 0.0;
const NORMAL_DAMAGE: f32 = 1.0;

/// The multiplier for god mode on or off.
pub fn multiplier(on: bool) -> f32 {
    if on { NO_DAMAGE } else { NORMAL_DAMAGE }
}

impl Game {
    /// Sets all of the player's damage multipliers for god mode `on`. Returns a short note for the log.
    pub(super) fn god_damage_fallback(&self, on: bool) -> Result<String, String> {
        let f = self.eng(Engine::PedSetDamageMultiplier)?;
        let ped = self.local_ped()?;
        // SAFETY: the title's function at a site checked by its bytes: (CPed*, int type, float mult in xmm2).
        let set =
            unsafe { std::mem::transmute::<usize, unsafe extern "win64" fn(usize, i32, f32)>(f) };
        for t in 0..eng::DAMAGE_TYPES {
            // SAFETY: the player's ped from the title's own local-player global, on the title's thread.
            unsafe { set(ped, t, multiplier(on)) };
        }
        Ok(format!(
            "damage multipliers ({} types) set to {}",
            eng::DAMAGE_TYPES,
            multiplier(on)
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn god_on_drops_damage_and_off_restores_normal_damage() {
        assert_eq!(multiplier(true), 0.0);
        assert_eq!(multiplier(false), 1.0);
        assert_eq!(eng::DAMAGE_TYPES, 19);
    }
}
