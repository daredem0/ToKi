"""Create the lighting and atmosphere demos in a new directory."""
import argparse
import json
from pathlib import Path
import shutil

import demo_audio
from ashfall import create_forest
from weather_loop import add_weather_loop

GUST = {"Atmosphere": {"Gust": {"strength": 65, "ticks": 84}}}


def effect(target, name, channel="spell"):
    command = {"StopEffect": {"channel": channel}}
    if name:
        command = {"PlayEffect": {"channel": channel, "effect": name,
                                  "stack": False, "follow": False}}
    return {"Lighting": {"target": target, "command": command}}


def port(scene, rules, *, player_lantern=True):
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
        # Match the four painted lanterns flanking the two bridge entrances.
        "lights": [
            {"id": f"{bridge}_{end}", "group": "lamps", "position": [x, y],
             "preset": "warm_lantern", "radius": 28, "motion": "flicker",
             "period": 150, "intensity": 1.8}
            for bridge, x in (("grove", 49), ("market", 271))
            for end, y in (("north", 107), ("south", 158))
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
    if player_lantern:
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


def copy_project(source, project, edits):
    shutil.copytree(source, project)
    with (project / "project.toml").open("a", encoding="utf-8") as file:
        file.write('\n[runtime.lighting]\nenabled = true\nstyle = "harbor_dusk"\n')
    for name, edit in edits.items():
        path = project / "scenes" / f"{name}.json"
        scene = json.loads(path.read_text(encoding="utf-8"))
        edit(scene, {r["id"]: r for r in scene["rules"]["rules"]})
        path.write_text(json.dumps(scene, ensure_ascii=False, indent=2) + "\n",
                        encoding="utf-8")


def create(destination, *, weather_loop=False):
    root = Path(__file__).resolve().parents[1] / "example_project"
    if destination.resolve().is_relative_to(root):
        raise ValueError("Choose a directory outside example_project")
    destination.mkdir(parents=True, exist_ok=False)
    bellwake = destination / "Bellwake"
    if weather_loop:
        def tour(scene, rules):
            port(scene, rules, player_lantern=False)
            add_weather_loop(bellwake, scene, rules)

        copy_project(root / "Bellwake", bellwake, {"01_Hushport": tour})
        demo_audio.bellwake(bellwake)
        return

    copy_project(root / "Bellwake", bellwake, {"01_Hushport": port, "05_Glassworks": glassworks})
    copy_project(root / "StarfallFerry", destination / "StarfallFerry", {"03_TwoBells": stars})
    create_forest(destination / "Ashfall", root / "Bellwake", GUST)
    demo_audio.bellwake(bellwake)
    demo_audio.ashfall(destination / "Ashfall")


def weather_variant(destination):
    """Keep the original demos reproducible and add two optional weather studies."""
    harbour = destination / "Bellwake/scenes/01_Hushport.json"
    port_scene = json.loads(harbour.read_text(encoding="utf-8"))
    port_scene["daylight"] = {"time": "afternoon", "fade_ticks": 180}
    port_scene["lighting"]["style"] = "original"
    port_scene["atmosphere"]["clouds"] = {"enabled": True, "cover": 55}
    bell = next(r for r in port_scene["rules"]["rules"] if r["id"] == "bell_preview")
    bell["actions"].append({"Atmosphere": {"SetTime": {"time": "night"}}})
    harbour.write_text(json.dumps(port_scene, ensure_ascii=False, indent=2) + "\n",
                       encoding="utf-8")

    forest = destination / "Ashfall/scenes/Ashfall.json"
    ash = json.loads(forest.read_text(encoding="utf-8"))
    ash["atmosphere"].update({
        "clouds": {"enabled": True, "cover": 54, "shadow": 20,
                   "sky": {"position": [0, 0], "size": [320, 68]}},
        "storm": {"enabled": True, "frequency": 50, "rumble": True},
        "lightning": {"enabled": True, "strength": 85},
    })
    ash["rules"]["rules"][0]["actions"].append({"Atmosphere": "TriggerStrike"})
    forest.write_text(json.dumps(ash, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    variants = parser.add_mutually_exclusive_group()
    variants.add_argument("--weather", action="store_true",
                          help="Show afternoon turning to night and a dry storm over Ashfall")
    variants.add_argument("--weather-loop", action="store_true",
                          help="Cycle through a full day of weather in Hushport every 60 seconds")
    args = parser.parse_args()
    create(args.destination, weather_loop=args.weather_loop)
    if args.weather:
        weather_variant(args.destination)
