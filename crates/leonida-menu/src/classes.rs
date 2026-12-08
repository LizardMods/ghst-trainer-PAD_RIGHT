//! The vehicle classes the "Spawn vehicle" page groups apart: boats and aircraft, by model name. The game's vehicle
//! table has no class column, so these were picked by hand from the names in [`crate::catalog::VEHICLES`] (the model,
//! its display name, the maker's other models and the NativeDB's vehicle presets); a model left out stays with the
//! other vehicles and spawns as before. v0.4.8: the lists are completed from the game's own vehicle categories (the PS5
//! menu's category table), so no boat, helicopter or plane is left among the other vehicles.

/// Boats and other water vehicles: spawned only with open water near the player, and set on it. The first 22 were
/// picked by hand from the names; v0.4.8 adds 10 more, which the game's own category table (the PS5 menu's 24 vehicle
/// categories, exported by gta6master, MIT, `analysis/ps5-vehicle-catalog.csv`, joined by model key) puts under Boats:
/// blade500, clarion, cretacean, flatdeck, fortune, hemming, nepa, rhode, tao, torlan.
pub const BOATS: [&str; 32] = [
    "airgator",
    "azure",
    "blade500",
    "bombora",
    "calder",
    "clarion",
    "coastguard",
    "cretacean",
    "dibnah",
    "dinghy",
    "flatdeck",
    "fortune",
    "hemming",
    "inflatableflamingo",
    "inflatabletowring",
    "kayak",
    "lurepredator",
    "marquis",
    "nepa",
    "pontoon",
    "rhode",
    "seacab",
    "seaenchantress",
    "seashark",
    "sedna",
    "shasa",
    "skivvy",
    "speeder700gt",
    "squalo",
    "tao",
    "torlan",
    "yakuruna",
];

/// Helicopters and planes: spawned on the ground, not on water unless they float ([`FLOATS`]). v0.4.8 adds 4 more
/// from the same category table: 216cstreamer (Planes), crake, dzy80 and dzy200 (Helicopters).
pub const AIRCRAFT: [&str; 23] = [
    "216cstreamer",
    "buzzard",
    "cargobob",
    "crake",
    "dodo",
    "duster",
    "duster2",
    "dzy200",
    "dzy80",
    "jet",
    "jet2",
    "lazer",
    "mallard",
    "mammatus",
    "maverick",
    "nimbus",
    "polmav",
    "seasparrow",
    "shamal",
    "supervolito",
    "swift",
    "valkyrie",
    "volatus",
];

/// Aircraft that float, which may be spawned over water: the Dodo seaplane and the Sea Sparrow.
pub const FLOATS: [&str; 2] = ["dodo", "seasparrow"];

/// Trains and their cars (the catalog's train models). They are spawned with the land vehicles, but Teleport
/// vehicle to waypoint does not move them.
pub const TRAINS: [&str; 7] = [
    "train",
    "traincar2",
    "metrotrain2",
    "freight",
    "freightcar",
    "freightgrain",
    "freighttrailer",
];

/// What a model is, for where it may be spawned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Land,
    Boat,
    Aircraft { floats: bool },
}

/// The class of the model named `model` (as the catalog writes it, any case).
pub fn class_of(model: &str) -> Class {
    let is = |list: &[&str]| list.iter().any(|m| m.eq_ignore_ascii_case(model));
    if is(&BOATS) {
        Class::Boat
    } else if is(&AIRCRAFT) {
        Class::Aircraft {
            floats: is(&FLOATS),
        }
    } else {
        Class::Land
    }
}

/// Whether `key` (a model's 64-bit key; the caller hashes the names of `list` the same way) is in `list`.
pub fn key_in(list: &[&str], key_of: &dyn Fn(&str) -> u64, key: u64) -> bool {
    list.iter().any(|m| key_of(m) == key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::VEHICLES;

    #[test]
    fn every_class_member_is_a_catalog_model_once() {
        let mut seen = std::collections::HashSet::new();
        for m in BOATS.iter().chain(AIRCRAFT.iter()) {
            assert!(
                VEHICLES.iter().any(|(_, model)| model == m),
                "{m} is not in the catalog"
            );
            assert!(seen.insert(*m), "{m} twice");
        }
        assert!(FLOATS.iter().all(|m| AIRCRAFT.contains(m)));
    }

    #[test]
    fn the_models_the_category_table_puts_in_boats_and_aircraft_are_classed_so() {
        for m in [
            "blade500",
            "clarion",
            "cretacean",
            "flatdeck",
            "fortune",
            "hemming",
            "nepa",
            "rhode",
            "tao",
            "torlan",
        ] {
            assert_eq!(class_of(m), Class::Boat, "{m}");
        }
        for m in ["216cstreamer", "crake", "dzy80", "dzy200"] {
            assert!(matches!(class_of(m), Class::Aircraft { .. }), "{m}");
        }
        // Trains and off-road cars stay with the other vehicles.
        for m in ["train", "freight", "metrotrain2", "airmule", "swamp"] {
            assert_eq!(class_of(m), Class::Land, "{m}");
        }
    }

    #[test]
    fn models_are_classed() {
        assert_eq!(class_of("dibnah"), Class::Boat);
        assert_eq!(class_of("Seashark"), Class::Boat);
        assert_eq!(class_of("buzzard"), Class::Aircraft { floats: false });
        assert_eq!(class_of("dodo"), Class::Aircraft { floats: true });
        assert_eq!(class_of("sanchez"), Class::Land);
        assert_eq!(
            class_of("trailerboats1"),
            Class::Land,
            "a boat trailer is a land vehicle"
        );
    }
}
