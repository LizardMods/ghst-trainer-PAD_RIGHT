//! The player's ped model, read with `GET_ENTITY_MODEL` on `PLAYER_PED_ID`'s reference. (Changing character is
//! in [`super::character_swap`] since v0.4.9: the player takes over another ped with `CHANGE_PLAYER_TO_PED`,
//! worldsmith by worldsmithh's way, instead of `SET_PLAYER_MODEL`.)

use super::Game;

const GET_ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;

impl Game {
    /// The player's current model hash.
    ///
    /// # Safety
    /// On the title's thread, from the deferred call.
    pub(super) unsafe fn player_model(&self) -> Result<u64, String> {
        // SAFETY: forwarded; PLAYER_PED_ID takes nothing.
        let me = unsafe { self.native(super::PLAYER_PED_ID, &[]) }?;
        if me[0] == 0 && me[1] == 0 {
            return Err("there is no player".into());
        }
        // SAFETY: forwarded; GET_ENTITY_MODEL takes the ped's two slots and returns one hash.
        let out = unsafe { self.native(GET_ENTITY_MODEL, &[me[0], me[1]]) }?;
        (out[0] != 0)
            .then_some(out[0])
            .ok_or_else(|| "the player's model did not read".into())
    }
}
