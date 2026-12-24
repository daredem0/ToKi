"""Create the lighting and atmosphere demos in a new directory."""
import argparse
import json
from pathlib import Path
import shutil

from ashfall import create_forest

GUST = {"Atmosphere": {"Gust": {"strength": 65, "ticks": 84}}}


def effect(target, name, channel="spell"):
    command = {"StopEffect": {"channel": channel}}
    if name:
        command = {"PlayEffect": {"channel": channel, "effect": name,
                                  "stack": False, "follow": False}}
    return {"Lighting": {"target": target, "command": command}}


def port(scene, rules):
    scene["atmosphere"] = {
        "seed": 28,
        "wind": {"enabled": True, "direction": "left", "strength": 52, "gustiness": 68,
                 "windbreaks": [{"position": [228, 39], "size": [48, 50]}]},
        "rain": {"enabled": True, "density": 100, "wind_response": 85},
        "leaves": {"enabled": True, "amount": 36, "wind_response": 93,
                   "sources": [{"position": [272, 27], "size": [49, 26]},
                               {"position": [181, 39], "size": [34, 30]},
                               {"position": [317, 63], "size": [20, 72]}]},
    }
    scene["lighting"] = {
        "lights": [
            {"id": "grove_lamp", "group": "lamps", "position": [40, 160],
             "radius": 56, "motion": "flicker", "intensity": 1.65},
            {"id": "market", "group": "lamps", "position": [264, 142],
             "radius": 53, "intensity": 1.6},
            {"id": "pier", "position": [160, 194], "preset": "jade",
             "radius": 54, "motion": "pulse", "period": 180},
        ],
        "timelines": [{
            "id": "harbor_bell",
            "tracks": [
                {"preset": "jade", "shape": "ring", "offset": [0, 6], "glow": 48,
                 "keys": [
                     {"tick": 0, "radius": 4, "percent": 125},
                     {"tick": 24, "radius": 82, "percent": 85},
                     {"tick": 48, "radius": 160, "percent": 0},
                 ]},
                {"effect": "sparkle", "start": 4, "offset": [0, 6]},
            ],
        }],
        "paint": [
            {"material": "unlit", "position": [0, 0], "size": [320, 19]},
            {"material": "water", "position": [0, 211], "size": [320, 12]},
            {"material": "unlit", "position": [0, 223], "size": [320, 17]},
            {"material": "unlit", "position": [6, 112], "size": [46, 13]},
            {"material": "unlit", "position": [270, 112], "size": [46, 13]},
        ],
    }
    rules["satchel"]["actions"].append({"Lighting": {"target": "Player", "command": {
        "SetEntityLight": {"preset": "warm_lantern", "enabled": True}
    }}})
    scene["rules"]["rules"].append({
        "id": "bell_preview", "trigger": {"OnKey": {"key": "Interact"}},
        "actions": [{"Lighting": {"target": "Player", "command": {
            "PlayTimeline": {"timeline": "harbor_bell", "channel": "bell",
                             "follow": False, "stack": False}
        }}}, GUST],
    })


def glassworks(scene, rules):
    marker = {"Entity": 71}
    rules["blast_mark"]["actions"].append(effect(marker, "charge"))
    rules["blast_burst"]["actions"].insert(0, effect(marker, "lightning"))
    for name in ("blast_cancel", "blast_fade"):
        rules[name]["actions"].append(effect(marker, None))


def stars(scene, rules):
    lamps = [{"id": "sail", "attachment": 40, "radius": 30, "preset": "moonlight"}]
    scene["lighting"] = {"lights": lamps}
    for name in ("star_1", "star_2", "star_3"):
        actions = rules[name]["actions"]
        star = actions[0]["SetEntityActive"]["target"]
        lamps.append({"id": name, "attachment": star["Entity"], "radius": 14,
                      "motion": "pulse", "period": 90})
        actions.insert(0, effect(star, "sparkle"))
    rules["raise_sail"]["actions"].append(effect({"Entity": 40}, "bell"))


def create(destination):
    root = Path(__file__).resolve().parents[1] / "example_project"
    if destination.resolve().is_relative_to(root):
        raise ValueError("Choose a directory outside example_project")
    destination.mkdir(parents=True, exist_ok=False)
    for game, scenes in (
        ("Bellwake", {"01_Hushport": port, "05_Glassworks": glassworks}),
        ("StarfallFerry", {"03_TwoBells": stars}),
    ):
        copy = destination / game
        shutil.copytree(root / game, copy)
        with (copy / "project.toml").open("a", encoding="utf-8") as file:
            file.write('\n[runtime.lighting]\nenabled = true\nstyle = "harbor_dusk"\n')
        for name, edit in scenes.items():
            path = copy / "scenes" / f"{name}.json"
            scene = json.loads(path.read_text(encoding="utf-8"))
            edit(scene, {r["id"]: r for r in scene["rules"]["rules"]})
            path.write_text(json.dumps(scene, ensure_ascii=False, indent=2) + "\n",
                            encoding="utf-8")

    create_forest(destination / "Ashfall", root / "Bellwake", GUST)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    create(parser.parse_args().destination)
