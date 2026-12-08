//! `ghst-trainer.ini` beside the DLL: the hotkeys ([`crate::hotkeys`]) and what VIper's F5 and F6 actions use
//! (VIper's `[mod]` settings `vehicle`, `weapons` and `ammo`). Every line is optional; what does not read is
//! left at its default and said in the log.
//!
//! ```ini
//! [keys]
//! spawn_vehicle = F5
//! look = off
//! [trainer]
//! vehicle = sanchez
//! weapons = Duke 1922, 0x77080F3E
//! ammo = 250
//! ```

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::catalog::{VEHICLES, WEAPONS};
use crate::hotkeys::Bindings;

/// The file's name, beside the DLL.
pub const FILE_NAME: &str = "ghst-trainer.ini";

/// VIper's default ammo with a weapon.
pub const DEFAULT_AMMO: u32 = 250;

/// F6's weapons when none are set (VIper has no default; these are its example's two and three more): Duke 1922,
/// Wortham W-14, Kozlov KZ-59, Fortune & Son Moreland 850, Wortham W-10.
pub const DEFAULT_LOADOUT: [u32; 5] = [
    0x6370_1876,
    0x7708_0F3E,
    0x5DD5_E66D,
    0xF238_661C,
    0x241C_85A2,
];

/// F5's vehicle when none is set: one seen to spawn in the title (Mandy, run d179).
pub const DEFAULT_VEHICLE: &str = "sanchez";

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub keys: Bindings,
    /// A model name.
    pub vehicle: String,
    /// Item hashes, given in this order.
    pub weapons: Vec<u32>,
    pub ammo: u32,
    /// Weapons are dropped as pickups instead of put in the inventory.
    pub weapon_pickups: bool,
    pub menu_side: u8,
    pub panel_opacity: f32,
    pub motion: u8,
    /// Off by default: Skip mission / Skip checkpoint patch story scripts and can clash with other mods.
    pub mission_patches: bool,
    /// Optional 64-bit model hash for F10 companion (0: copy a nearby ped, or the player).
    pub companion: u64,
    /// Optional 64-bit model hash for F11 prop (0: copy a nearby prop).
    pub prop: u64,
    /// The key held for NOS (a virtual-key code; Left Shift by default).
    pub nos_key: u8,
    /// `[risky] money`: Player > Money may call the game's inventory reward (ONLINE/RISKY). On by default since
    /// v0.5.0 (a missing ini or a missing key); only `money = no` turns it off.
    pub money: bool,
}

/// NOS's key when none is set: Left Shift.
pub const DEFAULT_NOS_KEY: u8 = 0xA0;

impl Default for Config {
    fn default() -> Config {
        Config {
            keys: Bindings::default(),
            vehicle: DEFAULT_VEHICLE.into(),
            weapons: DEFAULT_LOADOUT.to_vec(),
            ammo: DEFAULT_AMMO,
            weapon_pickups: false,
            menu_side: 0,
            panel_opacity: 0.90,
            motion: 0,
            mission_patches: false,
            companion: 0,
            prop: 0,
            nos_key: DEFAULT_NOS_KEY,
            money: true,
        }
    }
}

/// A weapon by its 32-bit hash (`0x...`) or the name the game shows (any case).
fn weapon(text: &str) -> Option<u32> {
    let t = text.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return u32::from_str_radix(&hex.replace('_', ""), 16).ok();
    }
    WEAPONS
        .iter()
        .find(|w| w.name.eq_ignore_ascii_case(t))
        .map(|w| w.hash)
}

/// A vehicle by its model name, or by the name the game shows (any case): its model name.
fn vehicle(text: &str) -> Option<String> {
    let t = text.trim();
    if let Some((_, model)) = VEHICLES
        .iter()
        .find(|(shown, model)| shown.eq_ignore_ascii_case(t) || model.eq_ignore_ascii_case(t))
    {
        return Some((*model).to_owned());
    }
    // A model the built-in list does not have: a plain model name is still tried.
    (!t.is_empty() && t.len() <= 64 && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'))
        .then(|| t.to_ascii_lowercase())
}

/// The settings in `text`, and a note for each line that was not used.
pub fn parse(text: &str) -> (Config, Vec<String>) {
    let mut config = Config::default();
    let mut notes = Vec::new();
    let mut section = String::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.split(['#', ';']).next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let at = format!("{FILE_NAME} line {}", n + 1);
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = name.trim().to_ascii_lowercase();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            notes.push(format!("{at}: not `name = value`"));
            continue;
        };
        let (key, value) = (key.trim().to_ascii_lowercase(), value.trim());
        match (section.as_str(), key.as_str()) {
            ("keys", name) => {
                if let Err(why) = config.keys.set(name, value) {
                    notes.push(format!("{at}: {why}"));
                }
            }
            ("trainer", "vehicle") => match vehicle(value) {
                Some(model) => config.vehicle = model,
                None => notes.push(format!("{at}: {value:?} is not a vehicle")),
            },
            ("trainer", "weapons") => {
                let mut list = Vec::new();
                for part in value.split(',').filter(|p| !p.trim().is_empty()) {
                    match weapon(part) {
                        Some(hash) => list.push(hash),
                        None => notes.push(format!("{at}: {:?} is not a weapon", part.trim())),
                    }
                }
                if !list.is_empty() {
                    config.weapons = list;
                }
            }
            ("trainer", "ammo") => match value.parse::<u32>() {
                Ok(ammo) => config.ammo = ammo.min(9999),
                Err(_) => notes.push(format!("{at}: ammo {value:?} is not a number")),
            },
            ("trainer", "weapon_pickups") => match parse_bool(value) {
                Some(on) => config.weapon_pickups = on,
                None => notes.push(format!("{at}: weapon_pickups {value:?} is not on or off")),
            },
            ("trainer", "menu_side") => match value.to_ascii_lowercase().as_str() {
                "right" => config.menu_side = 0,
                "left" => config.menu_side = 1,
                _ => notes.push(format!("{at}: menu_side {value:?} is not right or left")),
            },
            ("trainer", "panel_opacity") => match value.trim_end_matches('%').parse::<f32>() {
                Ok(v) if (80.0..=100.0).contains(&v) => config.panel_opacity = v / 100.0,
                _ => notes.push(format!("{at}: panel_opacity {value:?} is not 80-100")),
            },
            ("trainer", "motion") => match value.to_ascii_lowercase().as_str() {
                "full" => config.motion = 0,
                "reduced" => config.motion = 1,
                "off" => config.motion = 2,
                _ => notes.push(format!(
                    "{at}: motion {value:?} is not full, reduced or off"
                )),
            },
            ("trainer", "mission_patches") => match parse_bool(value) {
                Some(on) => config.mission_patches = on,
                None => notes.push(format!("{at}: mission_patches {value:?} is not on or off")),
            },
            ("trainer", "nos_key") => match value.to_ascii_lowercase().as_str() {
                "shift" | "lshift" | "left shift" => config.nos_key = DEFAULT_NOS_KEY,
                "ctrl" | "lctrl" | "left ctrl" => config.nos_key = 0xA2,
                "alt" | "lalt" | "left alt" => config.nos_key = 0xA4,
                "caps" | "capslock" => config.nos_key = 0x14,
                v if v.len() == 1 && v.as_bytes()[0].is_ascii_alphanumeric() => {
                    config.nos_key = v.as_bytes()[0].to_ascii_uppercase()
                }
                _ => notes.push(format!(
                    "{at}: nos_key {value:?} is not shift, ctrl, alt, caps or a letter"
                )),
            },
            ("risky", "money") => match parse_bool(value) {
                Some(on) => config.money = on,
                None => notes.push(format!("{at}: money {value:?} is not on or off")),
            },
            ("trainer", "companion") => match parse_model_hash(value) {
                Some(h) => config.companion = h,
                None => notes.push(format!(
                    "{at}: companion {value:?} is not a model hash or ped name"
                )),
            },
            ("trainer", "prop") => match parse_model_hash(value) {
                Some(h) => config.prop = h,
                None => notes.push(format!("{at}: prop {value:?} is not a model hash")),
            },
            _ => notes.push(format!("{at}: [{section}] {key} is not a setting")),
        }
    }
    (config, notes)
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Some(true),
        "0" | "false" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// A 64-bit model hash (`0x...`) or a Character-page ped name.
fn parse_model_hash(value: &str) -> Option<u64> {
    let t = value.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        return u64::from_str_radix(&hex.replace('_', ""), 16).ok();
    }
    if let Ok(n) = t.parse::<u64>() {
        return Some(n);
    }
    crate::peds::PEDS
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(t))
        .map(|p| p.hash)
}

static INI_PATH: OnceLock<PathBuf> = OnceLock::new();
static WEAPON_PICKUPS: AtomicBool = AtomicBool::new(false);
static MISSION_PATCHES: AtomicBool = AtomicBool::new(false);

/// Remembers the ini path and the loaded pickup toggle (called once when the DLL starts).
pub fn apply(config: &Config, path: PathBuf) {
    let _ = INI_PATH.set(path);
    WEAPON_PICKUPS.store(config.weapon_pickups, Ordering::Relaxed);
    crate::knobs::MENU_SIDE.store(config.menu_side, Ordering::Relaxed);
    crate::knobs::MENU_OPACITY.set(config.panel_opacity);
    crate::knobs::MENU_MOTION.store(config.motion, Ordering::Relaxed);
    MISSION_PATCHES.store(config.mission_patches, Ordering::Relaxed);
}

pub fn weapon_pickups() -> bool {
    WEAPON_PICKUPS.load(Ordering::Relaxed)
}

pub fn mission_patches() -> bool {
    MISSION_PATCHES.load(Ordering::Relaxed)
}

/// Sets the mission-script-patch opt-in and writes it into `ghst-trainer.ini`.
pub fn set_mission_patches(on: bool) -> Result<(), String> {
    MISSION_PATCHES.store(on, Ordering::Relaxed);
    let path = INI_PATH
        .get()
        .ok_or("ghst-trainer.ini's path is not known yet")?;
    write_key(
        path,
        "trainer",
        "mission_patches",
        if on { "yes" } else { "no" },
    )
}

/// Sets the pickup toggle in memory and writes `weapon_pickups` into `ghst-trainer.ini` (creating or updating that line only).
pub fn set_weapon_pickups(on: bool) -> Result<(), String> {
    WEAPON_PICKUPS.store(on, Ordering::Relaxed);
    let path = INI_PATH
        .get()
        .ok_or("ghst-trainer.ini's path is not known yet")?;
    write_key(
        path,
        "trainer",
        "weapon_pickups",
        if on { "yes" } else { "no" },
    )
}

/// Writes a `[trainer]` key beside the DLL (no-op until [`apply`] has the path).
pub fn write_setting(key: &str, value: &str) -> Result<(), String> {
    let path = INI_PATH
        .get()
        .ok_or("ghst-trainer.ini's path is not known yet")?;
    write_key(path, "trainer", key, value)
}

/// Updates or appends `key = value` under `[section]` in `path`, leaving every other line as it was.
fn write_key(path: &Path, section: &str, key: &str, value: &str) -> Result<(), String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("{} not written ({e})", path.display())),
    };
    let want = section.to_ascii_lowercase();
    let mut out = String::new();
    let mut in_section = false;
    let mut seen_section = false;
    let mut replaced = false;
    for line in text.lines() {
        let trimmed = line.split(['#', ';']).next().unwrap_or("").trim();
        if let Some(name) = trimmed.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            if in_section && !replaced {
                out.push_str(&format!("{key} = {value}\n"));
                replaced = true;
            }
            in_section = name.trim().eq_ignore_ascii_case(&want);
            seen_section |= in_section;
        } else if in_section
            && !replaced
            && let Some((k, _)) = trimmed.split_once('=')
            && k.trim().eq_ignore_ascii_case(key)
        {
            let comment = line
                .split_once('#')
                .or_else(|| line.split_once(';'))
                .map(|(_, c)| format!(" #{c}"))
                .unwrap_or_default();
            out.push_str(&format!("{key} = {value}{comment}\n"));
            replaced = true;
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    if in_section && !replaced {
        out.push_str(&format!("{key} = {value}\n"));
        replaced = true;
    }
    if !replaced {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        if !seen_section {
            out.push_str(&format!("[{section}]\n"));
        }
        out.push_str(&format!("{key} = {value}\n"));
    }
    std::fs::write(path, out).map_err(|e| format!("{} not written ({e})", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hotkeys::Chord;

    #[test]
    fn no_file_means_vipers_defaults() {
        let (c, notes) = parse("");
        assert_eq!(c, Config::default());
        assert!(notes.is_empty());
        for hash in DEFAULT_LOADOUT {
            assert!(
                WEAPONS.iter().any(|w| w.hash == hash),
                "{hash:#x} is a listed weapon"
            );
        }
        assert!(VEHICLES.iter().any(|(_, m)| *m == DEFAULT_VEHICLE));
    }

    #[test]
    fn the_example_file_reads_as_the_defaults() {
        let (c, notes) = parse(include_str!("../../../ghst-trainer.example.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(c, Config::default());
    }

    #[test]
    fn a_file_sets_keys_and_the_f5_f6_settings() {
        let text = "[keys]\nspawn_vehicle = Shift+F11 # mine\nlook = off\nclear_wanted = F8\n\n[trainer]\nvehicle = Airgator Airboat 09\n\
                    weapons = duke 1922, 0x77080F3E, Laser Gun\nammo = 99999\nfoo = 1\n[other]\nx = y\nnonsense\n";
        let (c, notes) = parse(text);
        assert_eq!(c.keys.0[0], Some(Chord::shift(0x7A)));
        assert_eq!(c.keys.0[8], None);
        assert_eq!(
            c.keys.0[2],
            Some(Chord::shift(0x74)),
            "F8 is VIctory's: kept"
        );
        assert_eq!(c.vehicle, "airgator");
        assert_eq!(c.weapons, [0x6370_1876, 0x7708_0F3E]);
        assert_eq!(c.ammo, 9999);
        assert_eq!(notes.len(), 5, "{notes:?}");
        assert!(notes[0].contains("line 4") && notes[0].contains("VIctory"));
        assert!(notes[1].contains("Laser Gun"));
        assert!(!c.weapon_pickups);
    }

    #[test]
    fn nos_key_and_risky_money_read_and_default_on() {
        assert!(
            Config::default().money,
            "money is on unless the user sets money = no"
        );
        let (c, _) = parse("[trainer]\nvehicle = bati\n");
        assert!(c.money, "a missing key leaves money on");
        let (c, _) = parse("[risky]\nmoney = no\n");
        assert!(!c.money, "money = no turns it off");
        let (c, notes) = parse("[trainer]\nnos_key = x\n[risky]\nmoney = yes\n");
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(c.nos_key, b'X');
        assert!(c.money);
        let (c, notes) = parse("[trainer]\nnos_key = f13\n");
        assert_eq!(c.nos_key, DEFAULT_NOS_KEY);
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn weapon_pickups_reads_and_a_file_keeps_its_other_lines() {
        let (c, notes) = parse("[trainer]\nweapon_pickups = yes\n");
        assert!(notes.is_empty(), "{notes:?}");
        assert!(c.weapon_pickups);
        let dir = std::env::temp_dir().join(format!("ghst-ini-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("ghst-trainer.ini");
        std::fs::write(
            &path,
            "[trainer]\nvehicle = sanchez\nammo = 250\n# keep me\n",
        )
        .unwrap();
        write_key(&path, "trainer", "weapon_pickups", "yes").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("vehicle = sanchez"));
        assert!(text.contains("ammo = 250"));
        assert!(text.contains("# keep me"));
        assert!(text.contains("weapon_pickups = yes"));
        write_key(&path, "trainer", "weapon_pickups", "no").unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("weapon_pickups = no"));
        assert_eq!(text.matches("weapon_pickups").count(), 1);
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);
    }
}
