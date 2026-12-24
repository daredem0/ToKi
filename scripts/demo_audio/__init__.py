"""Install original clips and opt disposable demos into ToKi's cue system."""

import json
from pathlib import Path
import shutil


def save(path, data):
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


class SoundLibrary:
    def __init__(self, project):
        self.audio = project / "assets/audio"
        (self.audio / "sfx").mkdir(parents=True, exist_ok=True)
        (self.audio / "cues").mkdir(exist_ok=True)

    def cue(self, name, *clips, kind="one_shot", bus="combat", **options):
        for clip in clips:
            if clip.startswith("bw_"):
                source = Path(__file__).parent / "sfx" / f"{clip}.ogg"
                shutil.copyfile(source, self.audio / "sfx" / source.name)
        save(self.audio / "cues" / f"{name}.json", {
            "version": 1, "id": name, "kind": kind, "bus": bus, "clips": clips, **options,
        })

    def weather(self, rain):
        layers = {"wind": "breeze", "gust": "gust", "thunder": "thunder"}
        if rain:
            layers.update(rain="rain", heavy_rain="downpour")
        for slot, name in layers.items():
            if slot != "thunder":
                self.cue(name, "bw_" + name, kind="loop", bus="environment",
                         gain_db=-5 if slot == "gust" else -2, fade_ms=320, priority=68)
        self.cue("thunder", "bw_thunder_near", "bw_thunder_far", bus="environment",
                 priority=86, pitch_cents=[-55, 20], limit={"voices": 3})
        return layers

    def combat(self):
        def attack(name, *clips, cooldown=2, **properties):
            self.cue(name, *clips, radius_px=220, cooldown_ticks=cooldown,
                     limit={"scope": "source", "voices": 3}, **properties)

        attack("reed_swing", "bw_swing_a", "bw_swing_b", pitch_cents=[-90, 85], gain_db=-6, gain_variation_db=2)
        attack("sun_swing", "bw_swing_a", "bw_swing_b", pitch_cents=[-260, -165], gain_db=-4, gain_variation_db=2)
        attack("reed_hit", "bw_strike", pitch_cents=[-120, 110], gain_db=-3, gain_variation_db=2)
        attack("sun_hit", "bw_metal", pitch_cents=[-90, 80], gain_db=-3)
        attack("guardian_hurt", "bw_bark", "bw_growl", pitch_cents=[-420, -295], cooldown=28, gain_db=-4)
        attack("critter_hurt", "bw_yelp", "bw_growl", pitch_cents=[70, 165], cooldown=19, gain_db=-6)
        attack("creature_fall", "bw_fall", pitch_cents=[-135, 80], priority=85, gain_db=-3)
        attack("kip_hurt", "hurt", priority=100, gain_db=-3)
        attack("kip_fall", "defeat", priority=100, gain_db=-3)
        attack("loot", "drop", gain_db=-8, priority=25)
        self.cue("enemy_warning", "warn", gain_db=-2, priority=95)
        self.cue("enemy_attack", "blast", gain_db=-5, priority=78, pitch_cents=[-70, 40])


def bind_combat(room):
    for actor in room["entities"]:
        if "enemy" not in actor.get("tags", []):
            continue
        small = actor["category"] in {"moth", "sprout", "eye"}
        actor.setdefault("audio", {"footstep_trigger_distance": 32})["cues"] = {
            "hurt": "critter_hurt" if small else "guardian_hurt", "death": "creature_fall",
        }
    for rule in room["rules"]["rules"]:
        # Keep the existing damage flashes and loot logic. The actor now owns the reactions.
        converted = []
        for action in rule["actions"]:
            clip = action.get("PlaySound", {}).get("sound_id")
            if (rule["id"], clip) in {("impact", "swing"), ("hit", "hurt"), ("adrift", "defeat")}:
                continue
            if clip == "drop" and "OnDeath" in rule["trigger"]:
                action = {"PlayCue": {"cue": "loot", "target": "TriggerSelf"}}
            elif clip in ("warn", "blast"):
                action = {"PlayCue": {"cue": "enemy_warning" if clip == "warn" else "enemy_attack"}}
            converted.append(action)
        rule["actions"] = converted


def bellwake(project):
    library = SoundLibrary(project)
    library.combat()
    layers = library.weather(rain=True)
    file = project / "entities/kip.json"
    kip = json.loads(file.read_text(encoding="utf-8"))
    kip["audio"]["cues"] = {
        "swing": "reed_swing", "impact": "reed_hit", "hurt": "kip_hurt", "death": "kip_fall",
        "weapons": [{"item": "Sunblade", "swing": "sun_swing", "impact": "sun_hit"}],
    }
    save(file, kip)
    for file in sorted((project / "scenes").glob("*.json")):
        room = json.loads(file.read_text(encoding="utf-8"))
        if file.stem == "01_Hushport":
            room["atmosphere"]["audio"] = layers
        elif any("enemy" in e.get("tags", []) for e in room["entities"]):
            bind_combat(room)
        else:
            continue
        save(file, room)


def ashfall(project):
    path = project / "scenes/Ashfall.json"
    scene = json.loads(path.read_text(encoding="utf-8"))
    scene["atmosphere"]["audio"] = SoundLibrary(project).weather(rain=False)
    save(path, scene)
