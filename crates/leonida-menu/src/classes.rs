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
/// vehicle to waypoint does not move them. v0.5.1 adds airmule, metromule and tankercar, which the game's class table
/// ([`GAME_CLASS`]) puts under Trains; freighttrailer is a rail car the game lists under Trailers.
pub const TRAINS: [&str; 10] = [
    "train",
    "traincar2",
    "metrotrain2",
    "freight",
    "freightcar",
    "freightgrain",
    "freighttrailer",
    "airmule",
    "metromule",
    "tankercar",
];

/// One of the game's 24 vehicle classes (the PS5 menu's category names).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Game {
    Compact,
    Sedan,
    Coupe,
    Suv,
    Pickup,
    Muscle,
    Sports,
    Super,
    SportsClassic,
    OffRoad,
    Van,
    Utility,
    Service,
    Truck,
    Industrial,
    Emergency,
    Military,
    Trailer,
    Train,
    Motorcycle,
    Cycle,
    Boat,
    Helicopter,
    Plane,
}

/// The menu group a land vehicle is listed under: a header of the Vehicles tab, or of the Motorbikes tab
/// ([`Group::motorbike`]). Several game classes share a group (Regular: compacts, sedans and coupes). The game has no
/// luxury class, so there is no Luxury group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Regular,
    SuvsAndPickups,
    Muscle,
    Sports,
    Exotic,
    Classics,
    OffRoad,
    VansAndUtility,
    TrucksAndIndustrial,
    Emergency,
    Military,
    Trailers,
    Trains,
    Motorcycles,
    Bicycles,
}

impl Group {
    /// Every group, in the order the tabs list them.
    pub const ALL: [Group; 15] = [
        Group::Regular,
        Group::SuvsAndPickups,
        Group::Muscle,
        Group::Sports,
        Group::Exotic,
        Group::Classics,
        Group::OffRoad,
        Group::VansAndUtility,
        Group::TrucksAndIndustrial,
        Group::Emergency,
        Group::Military,
        Group::Trailers,
        Group::Trains,
        Group::Motorcycles,
        Group::Bicycles,
    ];

    /// The header the group's rows are listed under.
    pub fn label(self) -> &'static str {
        match self {
            Group::Regular => "Regular (compacts, sedans, coupes)",
            Group::SuvsAndPickups => "SUVs & pickups",
            Group::Muscle => "Muscle",
            Group::Sports => "Sports",
            Group::Exotic => "Exotic (super)",
            Group::Classics => "Classics",
            Group::OffRoad => "Off-road",
            Group::VansAndUtility => "Vans, buses & utility",
            Group::TrucksAndIndustrial => "Trucks & industrial",
            Group::Emergency => "Emergency",
            Group::Military => "Military",
            Group::Trailers => "Trailers",
            Group::Trains => "Trains",
            Group::Motorcycles => "Motorcycles",
            Group::Bicycles => "Bicycles",
        }
    }

    /// The header's row id.
    pub fn id(self) -> &'static str {
        match self {
            Group::Regular => "hdr.cars.regular",
            Group::SuvsAndPickups => "hdr.cars.suvs",
            Group::Muscle => "hdr.cars.muscle",
            Group::Sports => "hdr.cars.sports",
            Group::Exotic => "hdr.cars.exotic",
            Group::Classics => "hdr.cars.classics",
            Group::OffRoad => "hdr.cars.offroad",
            Group::VansAndUtility => "hdr.cars.vans",
            Group::TrucksAndIndustrial => "hdr.cars.trucks",
            Group::Emergency => "hdr.cars.emergency",
            Group::Military => "hdr.cars.military",
            Group::Trailers => "hdr.cars.trailers",
            Group::Trains => "hdr.cars.trains",
            Group::Motorcycles => "hdr.bikes.motorcycles",
            Group::Bicycles => "hdr.bikes.bicycles",
        }
    }

    /// Listed on the Motorbikes tab rather than the Vehicles tab.
    pub fn motorbike(self) -> bool {
        matches!(self, Group::Motorcycles | Group::Bicycles)
    }
}

/// The game class of `model` (any case), or `None` for a model the class table does not have (a model from
/// `ghst-trainer-vehicles.txt` that is not in the catalog).
pub fn game_class(model: &str) -> Option<Game> {
    GAME_CLASS
        .iter()
        .find(|(m, _)| m.eq_ignore_ascii_case(model))
        .map(|&(_, g)| g)
}

/// The menu group of a land vehicle `model`, or `None` for a boat or aircraft or a model with no known class.
pub fn group_of(model: &str) -> Option<Group> {
    Some(match game_class(model)? {
        Game::Compact | Game::Sedan | Game::Coupe => Group::Regular,
        Game::Suv | Game::Pickup => Group::SuvsAndPickups,
        Game::Muscle => Group::Muscle,
        Game::Sports => Group::Sports,
        Game::Super => Group::Exotic,
        Game::SportsClassic => Group::Classics,
        Game::OffRoad => Group::OffRoad,
        Game::Van | Game::Utility | Game::Service => Group::VansAndUtility,
        Game::Truck | Game::Industrial => Group::TrucksAndIndustrial,
        Game::Emergency => Group::Emergency,
        Game::Military => Group::Military,
        Game::Trailer => Group::Trailers,
        Game::Train => Group::Trains,
        Game::Motorcycle => Group::Motorcycles,
        Game::Cycle => Group::Bicycles,
        Game::Boat | Game::Helicopter | Game::Plane => return None,
    })
}

/// The game's own class of every catalog model (v0.5.1): the PS5 menu's 24 vehicle categories (`category_en` of
/// gta6master's `analysis/ps5-vehicle-catalog.csv`, MIT), joined to [`crate::catalog::VEHICLES`] by model key. All
/// 325 catalog models are in it; the Vehicles and Motorbikes tabs group their rows by it ([`Group`]).
pub const GAME_CLASS: [(&str, Game); 325] = [
    ("buffalo", Game::Sports),
    ("buffalo6", Game::Sedan),
    ("meritlx", Game::Sedan),
    ("golfcarthotrod", Game::Muscle),
    ("hustler", Game::Muscle),
    ("hermes", Game::SportsClassic),
    ("declasse500", Game::Pickup),
    ("stanier55", Game::SportsClassic),
    ("devanity", Game::Coupe),
    ("sungrazer", Game::Coupe),
    ("mambagt", Game::Sedan),
    ("coquette2", Game::SportsClassic),
    ("buccaneer", Game::Muscle),
    ("chino", Game::Muscle),
    ("dominatorclassic", Game::Sedan),
    ("yosemite", Game::Muscle),
    ("dominatorbuggy", Game::Sedan),
    ("transgressor", Game::Sedan),
    ("stallion", Game::Sedan),
    ("gauntlet5", Game::Muscle),
    ("ganado", Game::Pickup),
    ("riataclassic", Game::Pickup),
    ("parkland", Game::Sedan),
    ("tulip", Game::SportsClassic),
    ("enduro", Game::Motorcycle),
    ("deviant", Game::Muscle),
    ("cliffhanger", Game::Motorcycle),
    ("bfinjection4", Game::OffRoad),
    ("youga2", Game::Van),
    ("vamos", Game::SportsClassic),
    ("manana", Game::SportsClassic),
    ("bandito", Game::OffRoad),
    ("phoenix", Game::Muscle),
    ("tulip2", Game::SportsClassic),
    ("journey", Game::Van),
    ("yougaxl", Game::Van),
    ("impaler6", Game::Muscle),
    ("towtruck", Game::Utility),
    ("walton", Game::Pickup),
    ("crawler", Game::Pickup),
    ("ruiner", Game::Muscle),
    ("caddy2", Game::Utility),
    ("moocher", Game::Van),
    ("bobcatxl", Game::Pickup),
    ("rebel", Game::Pickup),
    ("emperor", Game::Sedan),
    ("blista2", Game::Compact),
    ("futo", Game::Sports),
    ("woodland", Game::Sedan),
    ("sentinelclassic2", Game::Sedan),
    ("rancher", Game::Pickup),
    ("cometretro", Game::Sedan),
    ("elegy", Game::Sports),
    ("lasso", Game::Coupe),
    ("patriot3", Game::Sedan),
    ("grouse", Game::Sedan),
    ("arcturus", Game::Sedan),
    ("hellion", Game::Suv),
    ("bison900", Game::Pickup),
    ("impaler5", Game::Sedan),
    ("cheetah2", Game::SportsClassic),
    ("trotter", Game::Service),
    ("infernus2", Game::SportsClassic),
    ("penumbraff", Game::Coupe),
    ("feroci", Game::Compact),
    ("stanier", Game::Sedan),
    ("stockade", Game::Truck),
    ("tractor2", Game::Utility),
    ("train", Game::Train),
    ("traincar2", Game::Train),
    ("traileradvert", Game::Trailer),
    ("airgator", Game::Boat),
    ("airmule", Game::Train),
    ("cavalcade3", Game::Suv),
    ("primo", Game::Sedan),
    ("vstr", Game::Sedan),
    ("dubsta", Game::Pickup),
    ("guardiantx2", Game::OffRoad),
    ("ambulance2", Game::Emergency),
    ("animus", Game::Sedan),
    ("paragon", Game::Sports),
    ("digger", Game::Industrial),
    ("greta", Game::Sedan),
    ("intruder", Game::Sedan),
    ("trailerbaggage1", Game::Trailer),
    ("trailerbaggage2", Game::Trailer),
    ("baletrailer", Game::Trailer),
    ("schafters", Game::Sedan),
    ("schafter3", Game::Sports),
    ("schutzen", Game::Sedan),
    ("spritz", Game::Van),
    ("xls", Game::Suv),
    ("benson", Game::Truck),
    ("biff", Game::Truck),
    ("blade500", Game::Boat),
    ("trailerboats1", Game::Trailer),
    ("trailerboats2", Game::Trailer),
    ("trailerboats3", Game::Trailer),
    ("trailerboats4", Game::Trailer),
    ("trailerboats5", Game::Trailer),
    ("bombora", Game::Boat),
    ("mobilityscooter", Game::Utility),
    ("jet2", Game::Plane),
    ("jet", Game::Plane),
    ("buzzard", Game::Helicopter),
    ("duster", Game::Plane),
    ("aphid", Game::Cycle),
    ("banshee", Game::Sports),
    ("bison", Game::Pickup),
    ("bison4", Game::Pickup),
    ("bison1800", Game::Industrial),
    ("bison3800", Game::Pickup),
    ("bogan", Game::Sedan),
    ("gresleyxt", Game::Suv),
    ("minivan", Game::Van),
    ("boxville", Game::Van),
    ("riot", Game::Emergency),
    ("rentalbus", Game::Service),
    ("ripley", Game::Utility),
    ("taco", Game::Van),
    ("maverick", Game::Helicopter),
    ("shamal", Game::Plane),
    ("swift", Game::Helicopter),
    ("valkyrie", Game::Helicopter),
    ("volatus", Game::Helicopter),
    ("phantom3", Game::Truck),
    ("burrito", Game::Van),
    ("bus2", Game::Service),
    ("calder", Game::Boat),
    ("dibnah", Game::Boat),
    ("marquis", Game::Boat),
    ("shasa", Game::Boat),
    ("yakuruna", Game::Boat),
    ("kamacho", Game::Pickup),
    ("mesa", Game::Suv),
    ("carbonrs", Game::Motorcycle),
    ("hauler", Game::Truck),
    ("clarion", Game::Boat),
    ("coach", Game::Service),
    ("raiden", Game::Compact),
    ("contender", Game::Pickup),
    ("kayak", Game::Boat),
    ("cypher", Game::Coupe),
    ("dzy200", Game::Helicopter),
    ("dzy80", Game::Helicopter),
    ("crake", Game::Helicopter),
    ("akane", Game::Compact),
    ("ambulance", Game::Emergency),
    ("granger", Game::Suv),
    ("granger3600lx", Game::Suv),
    ("vigero3", Game::Coupe),
    ("erode", Game::Cycle),
    ("scorcher", Game::Cycle),
    ("dinghy", Game::Boat),
    ("coastguard", Game::Boat),
    ("chavosxs", Game::Sedan),
    ("double", Game::Motorcycle),
    ("sugoi", Game::Coupe),
    ("verus", Game::Industrial),
    ("dump", Game::Industrial),
    ("landstalker2", Game::Suv),
    ("sultan", Game::Sports),
    ("vectre", Game::Coupe),
    ("tribike", Game::Cycle),
    ("fr36", Game::Coupe),
    ("flatdeck", Game::Boat),
    ("freight", Game::Train),
    ("freightcar", Game::Train),
    ("freightgrain", Game::Train),
    ("freighttrailer", Game::Trailer),
    ("furrowtc2350", Game::Utility),
    ("baller2", Game::Suv),
    ("baller8", Game::Suv),
    ("gauntlet4", Game::Muscle),
    ("slamvan", Game::Muscle),
    ("trailergooseneck", Game::Trailer),
    ("graintrailer", Game::Trailer),
    ("zorrusso", Game::Super),
    ("carbonizzare", Game::Sports),
    ("italirsx", Game::Super),
    ("airtug", Game::Utility),
    ("bulldozer", Game::Industrial),
    ("dorado", Game::Suv),
    ("wastelander", Game::Truck),
    ("apc", Game::Military),
    ("brigade", Game::Truck),
    ("cargobob", Game::Helicopter),
    ("lazer", Game::Plane),
    ("rhino", Game::Military),
    ("ridgway", Game::Military),
    ("pontoon", Game::Boat),
    ("seacab", Game::Boat),
    ("seashark", Game::Boat),
    ("inflatableflamingo", Game::Boat),
    ("inflatabletowring", Game::Boat),
    ("yosemite1500", Game::Pickup),
    ("coquette", Game::Sports),
    ("coquette4", Game::Sports),
    ("mb210", Game::Truck),
    ("rubble", Game::Industrial),
    ("jubilee", Game::Suv),
    ("allander", Game::Suv),
    ("asterope2", Game::Sedan),
    ("vivanite", Game::Van),
    ("lurepredator", Game::Boat),
    ("avarus", Game::Motorcycle),
    ("duster2", Game::Plane),
    ("mallard", Game::Plane),
    ("mammatus", Game::Plane),
    ("forklift", Game::Utility),
    ("skivvy", Game::Boat),
    ("crane", Game::Industrial),
    ("packer", Game::Truck),
    ("firetruk2", Game::Emergency),
    ("caddy", Game::Utility),
    ("iota", Game::Truck),
    ("manchez", Game::Motorcycle),
    ("mule", Game::Truck),
    ("penumbra", Game::Coupe),
    ("sanchez", Game::Motorcycle),
    ("dodo", Game::Plane),
    ("marshall", Game::Suv),
    ("blast", Game::Industrial),
    ("outlaw", Game::OffRoad),
    ("metromule", Game::Train),
    ("metrotrain2", Game::Train),
    ("muckspreader", Game::Industrial),
    ("nimbe", Game::Motorcycle),
    ("sfb1000", Game::Motorcycle),
    ("seasparrow", Game::Helicopter),
    ("blazer4", Game::OffRoad),
    ("tao", Game::Boat),
    ("nepa", Game::Boat),
    ("nimbus", Game::Plane),
    ("drafter", Game::Coupe),
    ("tailgater2", Game::Sedan),
    ("jugular", Game::Sedan),
    ("tempesta", Game::Super),
    ("toros", Game::Suv),
    ("vitello", Game::Super),
    ("astron", Game::Suv),
    ("comet7", Game::Sports),
    ("growler", Game::Sports),
    ("neon", Game::Sports),
    ("picador", Game::Pickup),
    ("furia", Game::Super),
    ("polmav", Game::Helicopter),
    ("esskey", Game::Motorcycle),
    ("lectro", Game::Motorcycle),
    ("emerus", Game::Super),
    ("pulsebike", Game::Motorcycle),
    ("quadtrailer", Game::Trailer),
    ("reclaimerclassic", Game::Pickup),
    ("wymankitcar", Game::Sedan),
    ("cretacean", Game::Boat),
    ("fortune", Game::Boat),
    ("hemming", Game::Boat),
    ("rhode", Game::Boat),
    ("pmp700", Game::Sedan),
    ("seaenchantress", Game::Boat),
    ("azure", Game::Boat),
    ("sedna", Game::Boat),
    ("alvinov1", Game::Motorcycle),
    ("eboost", Game::Motorcycle),
    ("squalo", Game::Boat),
    ("shuttle", Game::Van),
    ("sovereign107", Game::Motorcycle),
    ("speeder700gt", Game::Boat),
    ("sprayer", Game::Utility),
    ("spreader", Game::Utility),
    ("216cstreamer", Game::Plane),
    ("supervolito", Game::Helicopter),
    ("swamp", Game::OffRoad),
    ("telehandler", Game::Utility),
    ("ragno", Game::Motorcycle),
    ("tankercar", Game::Train),
    ("tiptruck", Game::Industrial),
    ("torlan", Game::Boat),
    ("trailerbox", Game::Trailer),
    ("trailercar", Game::Trailer),
    ("trailerfood", Game::Trailer),
    ("trailerfuel", Game::Trailer),
    ("trailergenerator", Game::Trailer),
    ("trailerjetfuel", Game::Trailer),
    ("trailerlivestock", Game::Trailer),
    ("trailermotorbike", Game::Trailer),
    ("trailersmall", Game::Trailer),
    ("trailersmoker", Game::Trailer),
    ("trailertip", Game::Trailer),
    ("traileruld1", Game::Trailer),
    ("traileruld2", Game::Trailer),
    ("trailers", Game::Trailer),
    ("thrax", Game::Super),
    ("bmx", Game::Cycle),
    ("aleutian", Game::Suv),
    ("caracara4x4", Game::Pickup),
    ("dominator", Game::Muscle),
    ("dominator7", Game::Coupe),
    ("dominator9", Game::Muscle),
    ("lowline", Game::Sedan),
    ("montagne", Game::Muscle),
    ("montagnepu", Game::Pickup),
    ("montagnexl", Game::Suv),
    ("reclaimer", Game::Pickup),
    ("riata", Game::Pickup),
    ("rumpo", Game::Van),
    ("sandking_4dr", Game::Pickup),
    ("sandkingxt", Game::Pickup),
    ("shifter", Game::Van),
    ("speedo", Game::Van),
    ("stanierg2", Game::Sedan),
    ("voyager", Game::Utility),
    ("cruiser", Game::Cycle),
    ("crusher", Game::Cycle),
    ("lombike", Game::Cycle),
    ("nightblade2", Game::Motorcycle),
    ("zombieb", Game::Motorcycle),
    ("wheelchair", Game::Utility),
    ("airbus", Game::Service),
    ("willard", Game::Sedan),
    ("windsor2", Game::Coupe),
    ("trailerwyman", Game::Trailer),
    ("zion2", Game::Coupe),
    ("fcr", Game::Motorcycle),
    ("reblagts", Game::Suv),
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
    fn the_game_class_table_has_every_catalog_model_once_and_agrees_with_the_lists() {
        let mut seen = std::collections::HashSet::new();
        for &(m, g) in GAME_CLASS.iter() {
            assert!(seen.insert(m), "{m} twice");
            assert!(VEHICLES.iter().any(|(_, model)| *model == m), "{m} not in the catalog");
            assert_eq!(g == Game::Boat, BOATS.contains(&m), "{m}");
            assert_eq!(
                matches!(g, Game::Helicopter | Game::Plane),
                AIRCRAFT.contains(&m),
                "{m}"
            );
            if g == Game::Train {
                assert!(TRAINS.contains(&m), "{m} is a train");
            }
        }
        assert_eq!(seen.len(), VEHICLES.len());
        for (_, m) in VEHICLES {
            assert_eq!(group_of(m).is_none(), class_of(m) != Class::Land, "{m}");
        }
    }

    #[test]
    fn groups_are_the_real_classes() {
        assert_eq!(group_of("sanchez"), Some(Group::Motorcycles));
        assert_eq!(group_of("BMX"), Some(Group::Bicycles));
        assert_eq!(group_of("thrax"), Some(Group::Exotic));
        assert_eq!(group_of("ambulance"), Some(Group::Emergency));
        assert_eq!(group_of("buffalo"), Some(Group::Sports));
        assert_eq!(group_of("dinghy"), None);
        assert_eq!(group_of("not_a_model"), None);
        let ids: std::collections::HashSet<_> = Group::ALL.iter().map(|g| g.id()).collect();
        let labels: std::collections::HashSet<_> = Group::ALL.iter().map(|g| g.label()).collect();
        assert_eq!((ids.len(), labels.len()), (Group::ALL.len(), Group::ALL.len()));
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
