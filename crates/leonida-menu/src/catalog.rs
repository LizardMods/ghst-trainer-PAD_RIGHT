//! What the "Spawn vehicle" and "Weapons" pages list: the title's vehicle models and carryable weapons, by the names
//! the game shows. Generated from the GTA VI NativeDB name tables (`db/1794606036/names/vehicles.tsv` and
//! `weapons.tsv`, the Xbox 1.0.2.1 build) of [ScriptHook VI](https://github.com/modpapi/scripthook-vi), licensed under
//! [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Changed: only the model names and display names of the
//! vehicles, and the `WEAPONSPEC_*_DEFAULT` weapons with a display name (grouped, golf clubs told apart), are kept. The
//! vehicles are made by `tools/vehicle_catalog.py`: rows that are not vehicles are dropped, names that are social-media
//! handles, dialogue or descriptions (the table's label matches) are replaced by the model's, and shared names are told
//! apart by the model. v0.5.2: 13 names that were another vehicle's standout name or description, or had the wrong
//! maker (for example "Burnished Alvino" for phantom3, "Glitterbomb APOC" for slamvan), are replaced by the names in
//! gta6master's `data/vehicles.tsv` (joined by model key), which agree with the GTA Wiki's GTA VI vehicle list.
//! The names themselves are strings from the game, which belong to their owners.

/// Every vehicle model: the name shown, then the model name (whose key the spawn takes). 325 of them, by name.
pub const VEHICLES: [(&str, &str); 325] = [
    ("'07 Bravado Buffalo", "buffalo"),
    ("'19 Bravado Buffalo", "buffalo6"),
    ("'20 Declasse Impaler", "meritlx"),
    ("'32 Vapid Golfer", "golfcarthotrod"),
    ("'32 Vapid Hustler", "hustler"),
    ("'50 Albany Hermes", "hermes"),
    ("'55 Declasse Bobcat 500", "declasse500"),
    ("'55 Vapid Stanier", "stanier55"),
    ("'56 Vapid Slamvan", "slamvan"),
    ("'59 Albany Devanity", "devanity"),
    ("'61 Sirius Sungrazer", "sungrazer"),
    ("'64 Declasse Mamba GT", "mambagt"),
    ("'64 Invetero Coquette", "coquette2"),
    ("'65 Albany Buccaneer", "buccaneer"),
    ("'65 Dundreary Chino", "chino"),
    ("'65 Vapid Dominator", "dominatorclassic"),
    ("'67 Declasse Yosemite", "yosemite"),
    ("'67 Dominator Buggy", "dominatorbuggy"),
    ("'67 Transgressor", "transgressor"),
    ("'68 Classique Stallion", "stallion"),
    ("'69 Bravado Gauntlet Custom", "gauntlet5"),
    ("'70 Vapid Ganado", "ganado"),
    ("'70 Vapid Riata", "riataclassic"),
    ("'71 Declasse Parkland", "parkland"),
    ("'72 Declasse Tulip", "tulip"),
    ("'72 Dinka Enduro", "enduro"),
    ("'72 Schyster Deviant", "deviant"),
    ("'72 Western Cliffhanger", "cliffhanger"),
    ("'73 Injection", "bfinjection4"),
    ("'74 Bravado Youga", "youga2"),
    ("'74 Declasse Vamos", "vamos"),
    ("'77 Albany Manana", "manana"),
    ("'77 BF Bandito", "bandito"),
    ("'77 Imponte Phoenix", "phoenix"),
    ("'78 Declasse Tulip M-100", "tulip2"),
    ("'78 Osprey Journey", "journey"),
    ("'79 Bravado Youga XL", "yougaxl"),
    ("'80 Declasse Impaler", "impaler6"),
    ("'80 Interstate Yankee", "towtruck"),
    ("'81 Declasse Walton", "walton"),
    ("'81 JoBuilt Phantom Custom", "phantom3"),
    ("'82 Canis Crawler", "crawler"),
    ("'82 Imponte Ruiner", "ruiner"),
    ("'82 Maibatsu Caddy", "caddy2"),
    ("'83 Willard Moocher", "moocher"),
    ("'84 Declasse Bobcat XL", "bobcatxl"),
    ("'84 Karin Rebel", "rebel"),
    ("'85 Albany Emperor", "emperor"),
    ("'85 Dinka Blista", "blista2"),
    ("'85 Karin Futo", "futo"),
    ("'85 Schyster Woodland", "woodland"),
    ("'85 Übermacht Sentinel", "sentinelclassic2"),
    ("'86 Declasse Rancher", "rancher"),
    ("'88 Pfister Comet", "cometretro"),
    ("'90 Annis Elegy", "elegy"),
    ("'90 Willard Lasso", "lasso"),
    ("'92 Mammoth Patriot", "patriot3"),
    ("'92 Willard Grouse", "grouse"),
    ("'93 Dundreary Arcturus", "arcturus"),
    ("'95 Annis Hellion", "hellion"),
    ("'95 Bravado Bison 900", "bison900"),
    ("'95 Declasse Impaler SZ", "impaler5"),
    ("'95 Grotti Cheetah", "cheetah2"),
    ("'95 Willard Trotter", "trotter"),
    ("'96 Pegassi Infernus", "infernus2"),
    ("'97 Maibatsu Penumbra FF", "penumbraff"),
    ("'98 Karin Feroci", "feroci"),
    ("'98 Vapid Stanier", "stanier"),
    ("'99 Interstate Stockade", "stockade"),
    ("'99 Jack Sheepe Fieldmaster", "tractor2"),
    ("AML 205", "train"),
    ("AML C2", "traincar2"),
    ("Advert Trailer", "traileradvert"),
    ("Airgator Airboat 09", "airgator"),
    ("Airmule", "airmule"),
    ("Albany Cavalcade XL", "cavalcade3"),
    ("Albany Primo", "primo"),
    ("Albany V-STR", "vstr"),
    ("Animus", "animus"),
    ("Ascot Paragon", "paragon"),
    ("B3000 Excavator", "digger"),
    ("BF Greta", "greta"),
    ("Baggage Trailer (trailerbaggage1)", "trailerbaggage1"),
    ("Baggage Trailer (trailerbaggage2)", "trailerbaggage2"),
    ("Bale Trailer", "baletrailer"),
    ("Benefactor Dubsta", "dubsta"),
    ("Benefactor Schafter S", "schafters"),
    ("Benefactor Schafter V12", "schafter3"),
    ("Benefactor Schutzen", "schutzen"),
    ("Benefactor Spritz", "spritz"),
    ("Benefactor XLS", "xls"),
    ("Benson", "benson"),
    ("Biff", "biff"),
    ("Blade 500", "blade500"),
    ("Boat Trailer (trailerboats1)", "trailerboats1"),
    ("Boat Trailer (trailerboats2)", "trailerboats2"),
    ("Boat Trailer (trailerboats3)", "trailerboats3"),
    ("Boat Trailer (trailerboats4)", "trailerboats4"),
    ("Boat Trailer (trailerboats5)", "trailerboats5"),
    ("Bombora S23 CCS", "bombora"),
    ("Boomazoom", "mobilityscooter"),
    ("Bottcher 015A", "jet2"),
    ("Bottcher 020", "jet"),
    ("Bottcher Buzzard", "buzzard"),
    ("Bottcher Duster", "duster"),
    ("Bravado Aphid", "aphid"),
    ("Bravado Banshee", "banshee"),
    ("Bravado Bison", "bison"),
    ("Bravado Bison (bison4)", "bison4"),
    ("Bravado Bison 1800", "bison1800"),
    ("Bravado Bison 3800", "bison3800"),
    ("Bravado Bogan", "bogan"),
    ("Bravado Dorado", "dorado"),
    ("Bravado Gresley XT", "gresleyxt"),
    ("Bravado Sojourn", "minivan"),
    ("Brute Boxville", "boxville"),
    ("Brute Police Riot", "riot"),
    ("Brute Rental Bus", "rentalbus"),
    ("Brute Ripley", "ripley"),
    ("Brute Taco Van", "taco"),
    ("Buckingham Maverick", "maverick"),
    ("Buckingham Shamal", "shamal"),
    ("Buckingham Swift", "swift"),
    ("Buckingham Valkyrie", "valkyrie"),
    ("Buckingham Volatus", "volatus"),
    ("Burrito", "burrito"),
    ("Bus", "bus2"),
    ("Calder", "calder"),
    ("Calder Dibnah", "dibnah"),
    ("Calder Marquis", "marquis"),
    ("Calder Shasa", "shasa"),
    ("Calder Yakuruna", "yakuruna"),
    ("Canis Kamacho", "kamacho"),
    ("Canis Mesa", "mesa"),
    ("Carbon RS", "carbonrs"),
    ("Cartright Hauler", "hauler"),
    ("Clarion", "clarion"),
    ("Coach", "coach"),
    ("Coil Raiden", "raiden"),
    ("Contender", "contender"),
    ("Crest Kayak", "kayak"),
    ("DZY 200", "dzy200"),
    ("DZY 80", "dzy80"),
    ("Decker Crake", "crake"),
    ("Declasse Akane", "akane"),
    ("Declasse Ambulance", "ambulance"),
    ("Declasse Granger", "granger"),
    ("Declasse Granger 3600LX", "granger3600lx"),
    ("Declasse Vigero ZX Convertible", "vigero3"),
    ("Declasse Yosemite 1500", "yosemite1500"),
    ("Del Perro Erode", "erode"),
    ("Del Perro Scorcher", "scorcher"),
    ("Dingus Como", "dinghy"),
    ("Dingus Garda", "coastguard"),
    ("Dingus Nepa", "nepa"),
    ("Dinka Chavos XS", "chavosxs"),
    ("Dinka Double-T", "double"),
    ("Dinka Sugoi", "sugoi"),
    ("Dinka Verus", "verus"),
    ("Dump", "dump"),
    ("Dundreary Landstalker XL", "landstalker2"),
    ("Emperor Sultan", "sultan"),
    ("Emperor Vectre", "vectre"),
    ("Endurex Aerobike", "tribike"),
    ("Fathom FR36", "fr36"),
    ("Flatdeck", "flatdeck"),
    ("Freight '86", "freight"),
    ("Freight Car", "freightcar"),
    ("Freight Grain", "freightgrain"),
    ("Freight Trailer", "freighttrailer"),
    ("Furrow TC 2350", "furrowtc2350"),
    ("Gallivanter Baller", "baller2"),
    ("Gallivanter Baller ST-D", "baller8"),
    ("Gauntlet (gauntlet4)", "gauntlet4"),
    ("Gooseneck Trailer", "trailergooseneck"),
    ("Grain Trailer", "graintrailer"),
    ("Granforma Zorrusso", "zorrusso"),
    ("Grotti Carbonizzare", "carbonizzare"),
    ("Grotti Itali RSX", "italirsx"),
    ("HVY Airtug", "airtug"),
    ("HVY Bulldozer", "bulldozer"),
    ("HVY Wastelander", "wastelander"),
    ("Hauners APC", "apc"),
    ("Hauners Brigade", "brigade"),
    ("Hauners Cargobob", "cargobob"),
    ("Hauners P-996 LAZER", "lazer"),
    ("Hauners Rhino Tank", "rhino"),
    ("Hauners Ridgway", "ridgway"),
    ("Hulls Pontoon", "pontoon"),
    ("Hulls Seacab", "seacab"),
    ("Hydroblast", "seashark"),
    ("Inflatable Flamingo", "inflatableflamingo"),
    ("Inflatable Towring", "inflatabletowring"),
    ("Interstate Ambulance", "ambulance2"),
    ("Invetero Coquette", "coquette"),
    ("Invetero Coquette D10", "coquette4"),
    ("JoBuilt MB2-10", "mb210"),
    ("JoBuilt Rubble", "rubble"),
    ("Jubilee", "jubilee"),
    ("Karin Allander", "allander"),
    ("Karin Asterope GZ", "asterope2"),
    ("Karin Intruder", "intruder"),
    ("Karin Vivanite", "vivanite"),
    ("L35P", "lurepredator"),
    ("LCC Avarus", "avarus"),
    ("Lapwing 300-H", "duster2"),
    ("Lapwing Mallard", "mallard"),
    ("Lapwing Mammatus", "mammatus"),
    ("Lifta", "forklift"),
    ("Lure Predator L20S", "skivvy"),
    ("MTL CR5013", "crane"),
    ("MTL Packer", "packer"),
    ("MTL Pumper", "firetruk2"),
    ("Maibatsu Caddy", "caddy"),
    ("Maibatsu Iota", "iota"),
    ("Maibatsu Manchez", "manchez"),
    ("Maibatsu Mule", "mule"),
    ("Maibatsu Penumbra", "penumbra"),
    ("Maibatsu Sanchez", "sanchez"),
    ("Mammoth Dodo", "dodo"),
    ("Marshall", "marshall"),
    ("Mer-Can Blast", "blast"),
    ("Mer-Can Outlaw", "outlaw"),
    ("Metromule", "metromule"),
    ("Metrotrain", "metrotrain2"),
    ("Mucker", "muckspreader"),
    ("Nagasaki Nimbe", "nimbe"),
    ("Nagasaki SFB 1000", "sfb1000"),
    ("Nagasaki Sea Sparrow", "seasparrow"),
    ("Nagasaki Street Blazer", "blazer4"),
    ("Nagasaki Tao", "tao"),
    ("Nimbus", "nimbus"),
    ("Obey 8F Drafter", "drafter"),
    ("Obey Tailgater S", "tailgater2"),
    ("Ocelot Jugular", "jugular"),
    ("Pegassi Tempesta", "tempesta"),
    ("Pegassi Toros", "toros"),
    ("Pegassi Vitello", "vitello"),
    ("Pfister Astron", "astron"),
    ("Pfister Comet S2", "comet7"),
    ("Pfister Growler", "growler"),
    ("Pfister Neon", "neon"),
    ("Picador", "picador"),
    ("Piccia Furia", "furia"),
    ("Police Maverick", "polmav"),
    ("Principe Alvino V1", "alvinov1"),
    ("Principe Esskey", "esskey"),
    ("Principe Lectro", "lectro"),
    ("Progen Emerus", "emerus"),
    ("Pulsebike", "pulsebike"),
    ("Quad Trailer", "quadtrailer"),
    ("Reclaimer Classic", "reclaimerclassic"),
    ("Reynolds Kit Car", "wymankitcar"),
    ("Rugger Cretacean", "cretacean"),
    ("Rugger Fortune", "fortune"),
    ("Rugger Hemming", "hemming"),
    ("Rugger Rhode", "rhode"),
    ("Schyster PMP 700", "pmp700"),
    ("Sea Enchantress", "seaenchantress"),
    ("Seashark Azure", "azure"),
    ("Seashark Sedna", "sedna"),
    ("Shift-E FAN-E", "eboost"),
    ("Shitzu Squalo", "squalo"),
    ("Sovereign 107", "sovereign107"),
    ("Speeder 700 GT", "speeder700gt"),
    ("Sprayer", "sprayer"),
    ("Spreader", "spreader"),
    ("Streamer 216-C", "216cstreamer"),
    ("SuperVolito", "supervolito"),
    ("Swamp", "swamp"),
    ("TH42 Telehandler", "telehandler"),
    ("Taci Ragno", "ragno"),
    ("Tanker", "tankercar"),
    ("Tipper Truck", "tiptruck"),
    ("Torlan", "torlan"),
    ("Trailer (trailerbox)", "trailerbox"),
    ("Trailer (trailercar)", "trailercar"),
    ("Trailer (trailerfood)", "trailerfood"),
    ("Trailer (trailerfuel)", "trailerfuel"),
    ("Trailer (trailergenerator)", "trailergenerator"),
    ("Trailer (trailerjetfuel)", "trailerjetfuel"),
    ("Trailer (trailerlivestock)", "trailerlivestock"),
    ("Trailer (trailermotorbike)", "trailermotorbike"),
    ("Trailer (trailersmall)", "trailersmall"),
    ("Trailer (trailersmoker)", "trailersmoker"),
    ("Trailer (trailertip)", "trailertip"),
    ("Trailer (traileruld1)", "traileruld1"),
    ("Trailer (traileruld2)", "traileruld2"),
    ("Trailers", "trailers"),
    ("Truffade Thrax", "thrax"),
    ("Tuff BMX", "bmx"),
    ("Vapid Aleutian", "aleutian"),
    ("Vapid Caracara 4x4", "caracara4x4"),
    ("Vapid Dominator", "dominator"),
    ("Vapid Dominator ASP", "dominator7"),
    ("Vapid Dominator GT", "dominator9"),
    ("Vapid Guardian TX2", "guardiantx2"),
    ("Vapid Lowline", "lowline"),
    ("Vapid Montagne", "montagne"),
    ("Vapid Montagne Pickup", "montagnepu"),
    ("Vapid Montagne XL", "montagnexl"),
    ("Vapid Reclaimer", "reclaimer"),
    ("Vapid Riata", "riata"),
    ("Vapid Rumpo", "rumpo"),
    ("Vapid Sandking XL", "sandking_4dr"),
    ("Vapid Sandking XT", "sandkingxt"),
    ("Vapid Shifter", "shifter"),
    ("Vapid Shuttle", "shuttle"),
    ("Vapid Speedo", "speedo"),
    ("Vapid Stanier G2", "stanierg2"),
    ("Voyager", "voyager"),
    ("Walter Cruiser", "cruiser"),
    ("Walter Crusher", "crusher"),
    ("Walter Lombike", "lombike"),
    ("Western Nightblade", "nightblade2"),
    ("Western Zombie Bobber", "zombieb"),
    ("Wheelchair", "wheelchair"),
    ("Whiffler Airport Bus", "airbus"),
    ("Willard Transient", "willard"),
    ("Windsor", "windsor2"),
    ("Wyman Trailer", "trailerwyman"),
    ("Übermacht APOC", "zion2"),
    ("Übermacht Cypher", "cypher"),
    ("Übermacht FCR 1000", "fcr"),
    ("Übermacht Rebla GTS", "reblagts"),
];
/// A weapon the player can carry: its group, the name shown, and its item hash (joaat of its `WEAPONSPEC_*_DEFAULT` name).
pub struct Weapon {
    pub group: &'static str,
    pub name: &'static str,
    pub hash: u32,
}

/// The weapons, by group. 57 of them.
pub const WEAPONS: [Weapon; 57] = [
    Weapon {
        group: "Pistol",
        name: "Duke 1922",
        hash: 0x63701876,
    }, // WEAPONSPEC_PISTOL_SERVICE_DEFAULT
    Weapon {
        group: "Pistol",
        name: "Fairview Kalinga .50",
        hash: 0x29EB8AE0,
    }, // WEAPONSPEC_PISTOL_FIFTYCAL_DEFAULT
    Weapon {
        group: "Pistol",
        name: "Girardi ES9",
        hash: 0x362C337E,
    }, // WEAPONSPEC_PISTOL_MILITARY_DEFAULT
    Weapon {
        group: "Pistol",
        name: "Klose K17",
        hash: 0x5875B5DC,
    }, // WEAPONSPEC_PISTOL_POLYMER_DEFAULT
    Weapon {
        group: "Pistol",
        name: "Schlamm DRX",
        hash: 0x9FCAD864,
    }, // WEAPONSPEC_PISTOL_TACTICAL_DEFAULT
    Weapon {
        group: "Pistol",
        name: "Scorpio Nipper .38",
        hash: 0xA0F6D6A7,
    }, // WEAPONSPEC_PISTOL_CIVILIAN_DEFAULT
    Weapon {
        group: "Revolver",
        name: "Duke Mustang .357",
        hash: 0x63900E61,
    }, // WEAPONSPEC_REVOLVER_MAGNUM_DEFAULT
    Weapon {
        group: "Revolver",
        name: "Hawk & Little .38",
        hash: 0xB0942FB7,
    }, // WEAPONSPEC_REVOLVER_CIVILIAN_DEFAULT
    Weapon {
        group: "Revolver",
        name: "Hawk & Little Morgan",
        hash: 0x796A1F2A,
    }, // WEAPONSPEC_REVOLVER_LONG_DEFAULT
    Weapon {
        group: "Revolver",
        name: "Scorpio Akulus",
        hash: 0xA96D4140,
    }, // WEAPONSPEC_REVOLVER_HEAVY_DEFAULT
    Weapon {
        group: "Revolver",
        name: "Wortham WCR1",
        hash: 0x40C2BFB8,
    }, // WEAPONSPEC_REVOLVER_COMPACT_DEFAULT
    Weapon {
        group: "SMG",
        name: "AdB PD-90",
        hash: 0x78F78BAD,
    }, // WEAPONSPEC_SMG_ASSAULT_DEFAULT
    Weapon {
        group: "SMG",
        name: "BZI Vatra",
        hash: 0x5EA6E528,
    }, // WEAPONSPEC_SMG_HEAVY_DEFAULT
    Weapon {
        group: "SMG",
        name: "Deever Tech DSG",
        hash: 0x3B209582,
    }, // WEAPONSPEC_SMG_TACTICAL_DEFAULT
    Weapon {
        group: "SMG",
        name: "Schlamm DW-9",
        hash: 0x42A2194A,
    }, // WEAPONSPEC_SMG_COMBATPDW_DEFAULT
    Weapon {
        group: "SMG",
        name: "Vom Feuer VF5",
        hash: 0x9B877501,
    }, // WEAPONSPEC_SMG_COMPACT_DEFAULT
    Weapon {
        group: "SMG",
        name: "Wortham W-10",
        hash: 0x241C85A2,
    }, // WEAPONSPEC_SMG_MICRO_DEFAULT
    Weapon {
        group: "SMG",
        name: "Zhang Wu Type 9",
        hash: 0x817F229B,
    }, // WEAPONSPEC_SMG_MACHINE_DEFAULT
    Weapon {
        group: "Shotgun",
        name: "Fortune & Son Moreland 850",
        hash: 0xF238661C,
    }, // WEAPONSPEC_SHOTGUN_PUMPACTION_DEFAULT
    Weapon {
        group: "Shotgun",
        name: "Girardi AZ1200",
        hash: 0x2E40179C,
    }, // WEAPONSPEC_SHOTGUN_SEMIAUTO_DEFAULT
    Weapon {
        group: "Shotgun",
        name: "Girardi Super400",
        hash: 0xA4C51AAE,
    }, // WEAPONSPEC_SHOTGUN_COMBAT_DEFAULT
    Weapon {
        group: "Shotgun",
        name: "Goodwin Comshot 12",
        hash: 0x8A47693C,
    }, // WEAPONSPEC_SHOTGUN_ASSAULT_DEFAULT
    Weapon {
        group: "Shotgun",
        name: "Kozlov KVGA-12",
        hash: 0x62315124,
    }, // WEAPONSPEC_SHOTGUN_AUTO_DEFAULT
    Weapon {
        group: "Shotgun",
        name: "Mason & Keen Longshot",
        hash: 0x6EE185AC,
    }, // WEAPONSPEC_SHOTGUN_DOUBLE_DEFAULT
    Weapon {
        group: "Shotgun",
        name: "Shrewsbury Drifter",
        hash: 0x3A7F4DE1,
    }, // WEAPONSPEC_SHOTGUN_SBS_DEFAULT
    Weapon {
        group: "Rifle",
        name: "AdB FRA",
        hash: 0xD20C3144,
    }, // WEAPONSPEC_AUTORIFLE_BATTLE_DEFAULT
    Weapon {
        group: "Rifle",
        name: "Duke 556",
        hash: 0x298D4E30,
    }, // WEAPONSPEC_AUTORIFLE_CARBINE_DEFAULT
    Weapon {
        group: "Rifle",
        name: "Hawk & Little Mediator",
        hash: 0xE685E32F,
    }, // WEAPONSPEC_TACRIFLE_CARBINE_DEFAULT
    Weapon {
        group: "Rifle",
        name: "Hillinger Heathen",
        hash: 0x1CDD313E,
    }, // WEAPONSPEC_AUTORIFLE_BULLPUP_DEFAULT
    Weapon {
        group: "Rifle",
        name: "Hillinger M306",
        hash: 0xACBF3E81,
    }, // WEAPONSPEC_TACRIFLE_MARKSMAN_DEFAULT
    Weapon {
        group: "Rifle",
        name: "Kozlov KZ-59",
        hash: 0x5DD5E66D,
    }, // WEAPONSPEC_AUTORIFLE_ASSAULT_DEFAULT
    Weapon {
        group: "Rifle",
        name: "Vom Feuer VF-G1",
        hash: 0xB371B958,
    }, // WEAPONSPEC_AUTORIFLE_SPECIAL_DEFAULT
    Weapon {
        group: "Rifle",
        name: "Wortham W-14",
        hash: 0x77080F3E,
    }, // WEAPONSPEC_TACRIFLE_HUNTING_DEFAULT
    Weapon {
        group: "Rifle",
        name: "Wortham W-22",
        hash: 0x5694B416,
    }, // WEAPONSPEC_TACRIFLE_SPORTING_DEFAULT
    Weapon {
        group: "Sniper",
        name: "Fairview FF-50",
        hash: 0xF6F083A9,
    }, // WEAPONSPEC_SNIPER_HEAVY_DEFAULT
    Weapon {
        group: "Sniper",
        name: "Fairview FF-SR",
        hash: 0x2F824957,
    }, // WEAPONSPEC_SNIPER_SERVICE_DEFAULT
    Weapon {
        group: "Sniper",
        name: "Fortune & Son Laird 350",
        hash: 0x13A8DC79,
    }, // WEAPONSPEC_SNIPER_COUNTRY_DEFAULT
    Weapon {
        group: "Sniper",
        name: "Shrewsbury SM-69",
        hash: 0x3DB03763,
    }, // WEAPONSPEC_SNIPER_HUNTER_DEFAULT
    Weapon {
        group: "Heavy",
        name: "AdB M350",
        hash: 0xD1882243,
    }, // WEAPONSPEC_HEAVY_COMBATMG_DEFAULT
    Weapon {
        group: "Heavy",
        name: "Goodwin LMG 6",
        hash: 0xF2FB85F4,
    }, // WEAPONSPEC_HEAVY_GPMG_DEFAULT
    Weapon {
        group: "Launcher",
        name: "Deever Tech GLR40",
        hash: 0x7115D13A,
    }, // WEAPONSPEC_LAUNCHED_GRENADE_DEFAULT
    Weapon {
        group: "Launcher",
        name: "Hauners H-AT",
        hash: 0x1FEF3CBD,
    }, // WEAPONSPEC_LAUNCHED_RPG_DEFAULT
    Weapon {
        group: "Launcher",
        name: "Hillinger Boomer",
        hash: 0x9A605B86,
    }, // WEAPONSPEC_LAUNCHED_COMPACTGL_DEFAULT
    Weapon {
        group: "Thrown",
        name: "Flash Grenade",
        hash: 0x82ACE2D4,
    }, // WEAPONSPEC_THROWN_FLASHBANG_DEFAULT
    Weapon {
        group: "Thrown",
        name: "Frag Grenade",
        hash: 0xC24E18BF,
    }, // WEAPONSPEC_THROWN_GRENADE_DEFAULT
    Weapon {
        group: "Thrown",
        name: "Molotov",
        hash: 0x517AB3F0,
    }, // WEAPONSPEC_THROWN_MOLOTOV_DEFAULT
    Weapon {
        group: "Thrown",
        name: "Sticky Bomb",
        hash: 0x25EAE03C,
    }, // WEAPONSPEC_THROWN_BOMB_DEFAULT
    Weapon {
        group: "Melee",
        name: "Baseball Bat",
        hash: 0x29E48687,
    }, // WEAPONSPEC_MELEE_BAT_DEFAULT
    Weapon {
        group: "Melee",
        name: "Brass Knuckles",
        hash: 0xE9578D10,
    }, // WEAPONSPEC_MELEE_KNUCKLE_DEFAULT
    Weapon {
        group: "Melee",
        name: "Golf Club (driver)",
        hash: 0x0208AC5F,
    }, // WEAPONSPEC_SPORTS_GOLF_DRIVER_DEFAULT
    Weapon {
        group: "Melee",
        name: "Golf Club (iron)",
        hash: 0x2B14D923,
    }, // WEAPONSPEC_SPORTS_GOLF_IRON_DEFAULT
    Weapon {
        group: "Melee",
        name: "Golf Club (putter)",
        hash: 0x1D1EABBB,
    }, // WEAPONSPEC_SPORTS_GOLF_PUTTER_DEFAULT
    Weapon {
        group: "Melee",
        name: "Golf Club (wedge)",
        hash: 0x6D3C24F6,
    }, // WEAPONSPEC_SPORTS_GOLF_WEDGE_DEFAULT
    Weapon {
        group: "Melee",
        name: "Hunting Knife",
        hash: 0x6B992EEE,
    }, // WEAPONSPEC_MELEE_KNIFE_DEFAULT
    Weapon {
        group: "Melee",
        name: "Machete",
        hash: 0xED6E6008,
    }, // WEAPONSPEC_MELEE_MACHETE_DEFAULT
    Weapon {
        group: "Melee",
        name: "Pool Cue",
        hash: 0x25DCBACC,
    }, // WEAPONSPEC_MELEE_POOLCUE_DEFAULT
    Weapon {
        group: "Tool",
        name: "Metal Detector",
        hash: 0xD17E2826,
    }, // WEAPONSPEC_TOOL_DETECTOR_DEFAULT
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicle_rows_are_vehicle_names_once_each() {
        for (shown, model) in VEHICLES {
            assert!(!shown.is_empty() && shown.len() <= 40, "{shown:?}");
            assert!(
                !shown.contains(['@', '#', '~', '!', '?']),
                "{shown:?} reads as a handle or a line, not a name"
            );
            assert!(
                model
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'),
                "{model}"
            );
            assert!(
                !model.ends_with("_dmg") && !model.ends_with("_frag"),
                "{model}"
            );
        }
        for (i, (shown, model)) in VEHICLES.iter().enumerate() {
            assert!(
                VEHICLES[i + 1..]
                    .iter()
                    .all(|(s, m)| s != shown && m != model),
                "{shown} / {model} twice"
            );
        }
        assert!(VEHICLES.windows(2).all(|w| w[0].0 < w[1].0), "by name");
        assert!(
            VEHICLES.contains(&("Swamp", "swamp"))
                && VEHICLES.contains(&("Whiffler Airport Bus", "airbus"))
        );
    }
}
