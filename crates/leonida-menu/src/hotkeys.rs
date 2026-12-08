//! GHST Trainer's hotkeys: VIper's trainer actions on single keys (VIper's `mods/examples/trainer`), moved off the
//! keys VIctory-NVIDIA uses itself. Platform-free: the poller (`crate::app`) feeds it what is held.
//!
//! Hotkeys are only looked at; they are never kept from the title or from VIctory (unlike the open menu's arrows,
//! `crate::input::Withheld`). A chord matches its modifiers exactly, so F5 does not also fire with Shift+F5.

use crate::input::KEYS;

pub const VK_SHIFT: u8 = 0x10;
pub const VK_CONTROL: u8 = 0x11;
pub const VK_MENU: u8 = 0x12;
pub const VK_ESCAPE: u8 = 0x1B;
pub const VK_F1: u8 = 0x70;

/// Keys VIctory-NVIDIA (and Foxhound) answer to themselves: F1 menu, F2 explainer, F3 panel, F7/F8 flushes and the
/// vehicle camera, F9 mouse capture and frame capture, `[` and `]` mouse sensitivity. A hotkey on one of them would
/// also do VIctory's thing, so none may be bound there.
pub const VICTORY_KEYS: [u8; 8] = [0x70, 0x71, 0x72, 0x76, 0x77, 0x78, 0xDB, 0xDD];

/// A key with the modifiers that must be held with it (and no others).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    pub vk: u8,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

impl Chord {
    pub const fn key(vk: u8) -> Chord {
        Chord {
            vk,
            shift: false,
            ctrl: false,
            alt: false,
        }
    }
    pub const fn shift(vk: u8) -> Chord {
        Chord {
            vk,
            shift: true,
            ctrl: false,
            alt: false,
        }
    }

    /// Text such as `Shift+F12`.
    pub fn name(self) -> String {
        let mut s = String::new();
        for (on, m) in [
            (self.ctrl, "Ctrl+"),
            (self.alt, "Alt+"),
            (self.shift, "Shift+"),
        ] {
            if on {
                s.push_str(m);
            }
        }
        s.push_str(&key_name(self.vk));
        s
    }

    /// Whether `down` says this chord is held: the key and exactly its modifiers.
    pub fn held(self, down: &impl Fn(u8) -> bool) -> bool {
        down(self.vk)
            && down(VK_SHIFT) == self.shift
            && down(VK_CONTROL) == self.ctrl
            && down(VK_MENU) == self.alt
    }
}

fn key_name(vk: u8) -> String {
    match vk {
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        b'0'..=b'9' | b'A'..=b'Z' => (vk as char).to_string(),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        _ => format!("{vk:#04x}"),
    }
}

/// `F5`, `Shift+F12`, `Ctrl+Alt+K`, `Num7` or `0x75` (a virtual key), case-insensitive.
pub fn parse_chord(text: &str) -> Result<Chord, String> {
    let mut chord = Chord::key(0);
    let parts: Vec<&str> = text.split('+').map(str::trim).collect();
    let (key, mods) = parts.split_last().ok_or("an empty key")?;
    for m in mods {
        match m.to_ascii_lowercase().as_str() {
            "shift" => chord.shift = true,
            "ctrl" | "control" => chord.ctrl = true,
            "alt" => chord.alt = true,
            other => return Err(format!("{other:?} is not Shift, Ctrl or Alt")),
        }
    }
    let k = key.to_ascii_uppercase();
    chord.vk = if let Some(n) = k.strip_prefix('F').and_then(|n| n.parse::<u8>().ok()) {
        if !(1..=24).contains(&n) {
            return Err(format!("{key}: no such function key"));
        }
        0x6F + n
    } else if let Some(n) = k.strip_prefix("NUM").and_then(|n| n.parse::<u8>().ok()) {
        if n > 9 {
            return Err(format!("{key}: no such number pad key"));
        }
        0x60 + n
    } else if let Some(hex) = k.strip_prefix("0X") {
        u8::from_str_radix(hex, 16).map_err(|_| format!("{key}: not a virtual key"))?
    } else if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() {
        k.as_bytes()[0]
    } else {
        return Err(format!(
            "{key:?} is not a key GHST Trainer knows (F1-F24, A-Z, 0-9, Num0-Num9 or 0x..)"
        ));
    };
    if chord.vk == 0 {
        return Err("key 0".into());
    }
    Ok(chord)
}

/// Why `chord` cannot be a hotkey, if it cannot.
pub fn refused(chord: Chord) -> Option<String> {
    if VICTORY_KEYS.contains(&chord.vk) {
        return Some(format!(
            "{} is VIctory-NVIDIA's own key",
            key_name(chord.vk)
        ));
    }
    if KEYS.iter().any(|(vk, _)| *vk == chord.vk) {
        return Some(format!("{} is one of the menu's keys", key_name(chord.vk)));
    }
    None
}

/// One of VIper's trainer actions: its name in `ghst-trainer.ini`, its default chord (VIper's, unless VIper's is one of
/// [`VICTORY_KEYS`]), the menu item it presses and whether that item is a toggle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    pub name: &'static str,
    pub default: Chord,
    /// VIper's own key for it.
    pub viper: &'static str,
    pub item: &'static str,
    pub toggle: bool,
}

/// VIper's nine action hotkeys. F7, F8 and F9 are VIctory's (hard flush, soft flush and the vehicle camera, mouse
/// capture and frame capture), so VIper's F7, F8 and F9 actions are on Shift+F5, Shift+F6 and Shift+F10 here.
pub const ACTIONS: [Action; 9] = [
    Action {
        name: "spawn_vehicle",
        default: Chord::key(0x74),
        viper: "F5",
        item: "hotkey.spawn_vehicle",
        toggle: false,
    },
    Action {
        name: "give_weapons",
        default: Chord::key(0x75),
        viper: "F6",
        item: "weapons.loadout",
        toggle: false,
    },
    Action {
        name: "clear_wanted",
        default: Chord::shift(0x74),
        viper: "F7",
        item: "player.heat_clear",
        toggle: false,
    },
    Action {
        name: "never_wanted",
        default: Chord::shift(0x75),
        viper: "F8",
        item: "player.never_wanted",
        toggle: true,
    },
    Action {
        name: "invincible",
        default: Chord::shift(0x79),
        viper: "F9",
        item: "player.god",
        toggle: true,
    },
    Action {
        name: "spawn_companion",
        default: Chord::key(0x79),
        viper: "F10",
        item: "world.companion",
        toggle: false,
    },
    Action {
        name: "spawn_prop",
        default: Chord::key(0x7A),
        viper: "F11",
        item: "world.prop",
        toggle: false,
    },
    Action {
        name: "inspect",
        default: Chord::key(0x7B),
        viper: "F12",
        item: "world.inspect",
        toggle: false,
    },
    Action {
        name: "look",
        default: Chord::shift(0x7B),
        viper: "Shift+F12",
        item: "world.look",
        toggle: false,
    },
];

/// The chords in use: one per action (`None`: switched off with `name = off`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bindings(pub [Option<Chord>; ACTIONS.len()]);

impl Default for Bindings {
    fn default() -> Bindings {
        Bindings(ACTIONS.map(|a| Some(a.default)))
    }
}

impl Bindings {
    /// Sets action `name` from `value` (a chord, or `off`); a note for the log when it is refused.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        let i = ACTIONS
            .iter()
            .position(|a| a.name == name)
            .ok_or_else(|| format!("{name}: no such action"))?;
        if value.trim().eq_ignore_ascii_case("off") || value.trim().is_empty() {
            self.0[i] = None;
            return Ok(());
        }
        let chord = parse_chord(value)
            .map_err(|why| format!("{name}: {why}; kept {}", ACTIONS[i].default.name()))?;
        if let Some(why) = refused(chord) {
            return Err(format!(
                "{name}: {why}; kept {}",
                self.0[i].map_or("off".into(), Chord::name)
            ));
        }
        if let Some(j) = self
            .0
            .iter()
            .position(|c| *c == Some(chord))
            .filter(|&j| j != i)
        {
            return Err(format!(
                "{name}: {} is already {}'s; kept {}",
                chord.name(),
                ACTIONS[j].name,
                self.0[i].map_or("off".into(), Chord::name)
            ));
        }
        self.0[i] = Some(chord);
        Ok(())
    }

    /// Text for the log and the About line: `name=chord` pairs.
    pub fn describe(&self) -> String {
        ACTIONS
            .iter()
            .zip(&self.0)
            .map(|(a, c)| format!("{} {}", c.map_or("off".into(), Chord::name), a.name))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

static BINDINGS: std::sync::OnceLock<Bindings> = std::sync::OnceLock::new();

/// The hotkeys from `ghst-trainer.ini` (once, before the menu starts; later calls change nothing).
pub fn configure(bindings: Bindings) {
    let _ = BINDINGS.set(bindings);
}

/// The hotkeys in use: [`configure`]'s, else the defaults.
pub fn bindings() -> &'static Bindings {
    BINDINGS.get_or_init(Bindings::default)
}

/// Turns what is held into presses of hotkeys: each fires once when its key goes down with exactly its modifiers.
#[derive(Debug, Default)]
pub struct Hotkeys {
    held: [bool; ACTIONS.len()],
}

impl Hotkeys {
    /// The actions pressed since the last sample (`down`: whether a virtual key is held now).
    pub fn step(&mut self, bindings: &Bindings, down: impl Fn(u8) -> bool) -> Vec<Action> {
        let mut out = Vec::new();
        for (i, chord) in bindings.0.iter().enumerate() {
            let now = chord.is_some_and(|c| c.held(&down));
            if now && !self.held[i] {
                out.push(ACTIONS[i]);
            }
            self.held[i] = now;
        }
        out
    }

    /// The keys a poller has to read for these bindings (and the modifiers).
    pub fn keys(bindings: &Bindings) -> Vec<u8> {
        let mut keys = vec![VK_SHIFT, VK_CONTROL, VK_MENU];
        keys.extend(bindings.0.iter().flatten().map(|c| c.vk));
        keys.sort_unstable();
        keys.dedup();
        keys
    }
}

/// VIctory's F1 menu reads the same arrows and Enter as ours, through the same `GetAsyncKeyState`: F1 pressed while
/// GHST's menu is open closes GHST's menu, so the keys are VIctory's again.
#[derive(Debug, Default)]
pub struct YieldToVictory {
    f1: bool,
}

impl YieldToVictory {
    /// Whether GHST's menu, `open`, should close now (`f1`: F1 held, in this sample).
    pub fn step(&mut self, open: bool, f1: bool) -> bool {
        let pressed = f1 && !self.f1;
        self.f1 = f1;
        open && pressed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(keys: &'static [u8]) -> impl Fn(u8) -> bool {
        move |vk| keys.contains(&vk)
    }

    #[test]
    fn chords_read_and_name_themselves() {
        assert_eq!(parse_chord("F5"), Ok(Chord::key(0x74)));
        assert_eq!(parse_chord("shift+f12"), Ok(Chord::shift(0x7B)));
        let c = parse_chord("Ctrl + Alt + k").unwrap();
        assert_eq!((c.vk, c.ctrl, c.alt, c.shift), (b'K', true, true, false));
        assert_eq!(c.name(), "Ctrl+Alt+K");
        assert_eq!(parse_chord("Num7").unwrap().vk, 0x67);
        assert_eq!(parse_chord("0x75").unwrap().vk, 0x75);
        assert!(parse_chord("F25").is_err());
        assert!(parse_chord("Hyper+F5").is_err());
        assert!(parse_chord("PageUp").is_err());
        assert!(parse_chord("").is_err());
        for a in ACTIONS {
            assert_eq!(parse_chord(&a.default.name()), Ok(a.default), "{}", a.name);
        }
    }

    #[test]
    fn the_defaults_keep_off_victorys_and_the_menus_keys() {
        let b = Bindings::default();
        let mut seen = Vec::new();
        for (a, c) in ACTIONS.iter().zip(&b.0) {
            let c = c.unwrap();
            assert_eq!(refused(c), None, "{}", a.name);
            assert!(!seen.contains(&c), "{} twice", c.name());
            seen.push(c);
        }
        // VIper's keys where they are free; F7, F8, F9 moved.
        assert_eq!(
            b.describe(),
            "F5 spawn_vehicle, F6 give_weapons, Shift+F5 clear_wanted, Shift+F6 never_wanted, \
             Shift+F10 invincible, F10 spawn_companion, F11 spawn_prop, F12 inspect, Shift+F12 look"
        );
        for vk in VICTORY_KEYS {
            assert!(
                Hotkeys::keys(&b).iter().all(|&k| k != vk),
                "{vk:#x} is never even read for a hotkey"
            );
        }
    }

    #[test]
    fn ini_values_are_checked() {
        let mut b = Bindings::default();
        assert!(b.set("clear_wanted", "F7").unwrap_err().contains("VIctory"));
        assert!(
            b.set("clear_wanted", "Shift+F9")
                .unwrap_err()
                .contains("VIctory"),
            "a modifier does not help"
        );
        assert!(b.set("inspect", "F4").unwrap_err().contains("menu"));
        assert!(b.set("inspect", "Num8").unwrap_err().contains("menu"));
        assert!(b.set("inspect", "F6").unwrap_err().contains("give_weapons"));
        assert!(b.set("nothing", "F6").is_err());
        assert_eq!(b, Bindings::default(), "refused values change nothing");
        b.set("inspect", "Ctrl+I").unwrap();
        b.set("look", "off").unwrap();
        assert_eq!(
            b.0[7],
            Some(Chord {
                vk: b'I',
                shift: false,
                ctrl: true,
                alt: false
            })
        );
        assert_eq!(b.0[8], None);
    }

    #[test]
    fn a_hotkey_fires_once_per_press_with_exactly_its_modifiers() {
        let b = Bindings::default();
        let mut h = Hotkeys::default();
        let names = |v: Vec<Action>| v.iter().map(|a| a.name).collect::<Vec<_>>();
        assert!(h.step(&b, held(&[])).is_empty());
        assert_eq!(names(h.step(&b, held(&[0x74]))), ["spawn_vehicle"]);
        assert!(h.step(&b, held(&[0x74])).is_empty(), "held: no repeat");
        assert!(h.step(&b, held(&[])).is_empty());
        // Shift+F5 is clear_wanted, not spawn_vehicle as well.
        assert_eq!(names(h.step(&b, held(&[VK_SHIFT, 0x74]))), ["clear_wanted"]);
        assert!(h.step(&b, held(&[])).is_empty());
        // Ctrl+F5 is nothing bound.
        assert!(h.step(&b, held(&[VK_CONTROL, 0x74])).is_empty());
        // Other keys (W, the arrows, F7) are nothing to the hotkeys.
        assert!(h.step(&b, held(&[b'W', 0x26, 0x76])).is_empty());
        // Shift+F12 then F12 alone (Shift let go first): look, then inspect.
        assert_eq!(names(h.step(&b, held(&[VK_SHIFT, 0x7B]))), ["look"]);
        assert_eq!(names(h.step(&b, held(&[0x7B]))), ["inspect"]);
        // A switched-off action never fires.
        let mut off = Bindings::default();
        off.set("inspect", "off").unwrap();
        let mut h = Hotkeys::default();
        assert!(h.step(&off, held(&[0x7B])).is_empty());
    }

    #[test]
    fn f1_hands_the_keys_back_to_victorys_menu() {
        let mut y = YieldToVictory::default();
        assert!(!y.step(false, true), "closed: nothing to hand back");
        assert!(
            !y.step(true, true),
            "F1 still held from before: not a new press"
        );
        assert!(!y.step(true, false));
        assert!(y.step(true, true));
        assert!(!y.step(true, true));
    }
}
