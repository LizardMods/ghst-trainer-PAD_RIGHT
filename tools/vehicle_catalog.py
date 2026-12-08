#!/usr/bin/env python3
"""Prints `catalog.rs`'s VEHICLES array from ScriptHook VI's NativeDB `names/vehicles.tsv` (build 1794606036).

That table pairs each model with a text label found by hash, and some of those pairs are wrong: social-media handles
from the in-game feed ("@money_mane" for swamp), lines of dialogue, mission text and vehicle descriptions; some rows are
not vehicles at all (animation dictionaries, clothing, damage models). Those rows are dropped or given the plain name of
their model below, and names shared by several models get the model in brackets, so every row reads as a vehicle and
spawns the model it names.

v0.5.2: some of the table's texts are another vehicle's standout name ("Burnished Alvino" for phantom3, "Glitterbomb
APOC" for slamvan, "Ambergris Torlan" for dubsta, "Interstate Ambulance" for yosemite1500), a description of a standout
("... custom finish ..." for cypher, shuttle and nepa) or have the wrong maker ("HVY Dorado"). Those are replaced by
the names in gta6master's `data/vehicles.tsv` (https://github.com/oakboat/gta6master, joined by the model key), which
agree with the GTA Wiki's "Vehicles in GTA VI" list.

    python3 tools/vehicle_catalog.py path/to/vehicles.tsv > /tmp/vehicles.rs
"""

import re
import sys

# Rows whose model is not a vehicle one can spawn.
NOT_VEHICLES = re.compile(r"[@]|^(char|core|head|tshirt)[a-z]*_|_(dmg|frag)$")
# The table's name is a handle, a line or a description: the name used instead.
NAMES = {
    "alvinov1": "Principe Alvino V1",
    "ambulance2": "Interstate Ambulance",
    "animus": "Animus",
    "benson": "Benson",
    "biff": "Biff",
    "bison4": "Bravado Bison (bison4)",
    "burrito": "Burrito",
    "bus2": "Bus",
    "calder": "Calder",
    "carbonrs": "Carbon RS",
    "coach": "Coach",
    "contender": "Contender",
    "cypher": "Übermacht Cypher",
    "dorado": "Bravado Dorado",
    "dubsta": "Benefactor Dubsta",
    "guardiantx2": "Vapid Guardian TX2",
    "flatdeck": "Flatdeck",
    "gauntlet4": "Gauntlet (gauntlet4)",
    "intruder": "Karin Intruder",
    "jubilee": "Jubilee",
    "marshall": "Marshall",
    "nepa": "Dingus Nepa",
    "nimbus": "Nimbus",
    "picador": "Picador",
    "phantom3": "'81 JoBuilt Phantom Custom",
    "polmav": "Police Maverick",
    "reclaimerclassic": "Reclaimer Classic",
    "shuttle": "Vapid Shuttle",
    "sovereign107": "Sovereign 107",
    "slamvan": "'56 Vapid Slamvan",
    "swamp": "Swamp",
    "tiptruck": "Tipper Truck",
    "torlan": "Torlan",
    "willard": "Willard Transient",
    "windsor2": "Windsor",
    "yosemite1500": "Declasse Yosemite 1500",
}


def rows(path):
    with open(path, encoding="utf-8") as f:
        next(f)
        for line in f:
            model, _key, _label, display = (line.rstrip("\n").split("\t") + [""] * 4)[:4]
            if not model or NOT_VEHICLES.search(model):
                continue
            yield NAMES.get(model, display.strip()) or model, model


def main():
    vehicles = list(rows(sys.argv[1]))
    seen = {}
    for name, _ in vehicles:
        seen[name] = seen.get(name, 0) + 1
    vehicles = sorted(((f"{n} ({m})" if seen[n] > 1 else n), m) for n, m in vehicles)
    print(f"pub const VEHICLES: [(&str, &str); {len(vehicles)}] = [")
    for name, model in vehicles:
        print(f'    ("{name}", "{model}"),')
    print("];")


if __name__ == "__main__":
    main()
