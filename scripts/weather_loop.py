"""One minute in Hushport, authored entirely with ordinary scene rules and UI."""
import json


HZ = 60
SECONDS = 60
PERIOD = SECONDS * HZ
MIST = 56
BREEZE = 12
DAWN_LAMPS = 25
LANTERNS = {"grove_lamp": (49, 158), "square": (99, 107), "market": (272, 107)}


def set_flag(name, kind, value):
    return {"SetFlag": {"flag": name, "value": {"type": kind, "value": value}}}


def atmosphere(command, **settings):
    return {"Atmosphere": {command: settings} if settings else command}


def layers(seconds, **levels):
    # An off switch preserves the channel's stored intensity for later rules.
    for channel, level in levels.items():
        config = {"enabled": True, "intensity": level} if level else {"enabled": False}
        yield atmosphere("Set", channel=channel, fade_ticks=seconds * HZ, **config)


def lamps(percent, seconds):
    return {"Lighting": {"command": {"SetLightGroup": {
        "group": "lamps", "percent": percent, "ticks": seconds * HZ,
    }}}}


def forecast(time, weather):
    return set_flag("weather_caption", "string", f"{time.upper()}    /    {weather}")


def timeline():
    # The return fade finishes on the minute. Never reload the room or rewind
    # wind travel, active flights, NPC animations or player movement.
    return [
        (5, "clear_skies", [forecast("morning", "Clear skies"), lamps(0, 3),
                           *layers(3, fog=0, wind=0)]),
        (11, "sea_breeze", [forecast("morning", "Sea breeze"),
                            *layers(2, wind=55, leaves=42)]),
        (14, "lunch", [forecast("lunchtime", "Gusts and leaves"),
                       atmosphere("SetTime", time="lunchtime"),
                       *layers(2, wind=76, leaves=65),
                       atmosphere("Gust", strength=75, ticks=108)]),
        (21, "clouds", [forecast("lunchtime", "Clouds rolling in"),
                        *layers(4, clouds=62, wind=35, leaves=30)]),
        (28, "shower", [forecast("afternoon", "Sun shower"),
                        atmosphere("SetTime", time="afternoon"),
                        *layers(3, rain=60, wind=0, leaves=0, clouds=46)]),
        (34, "squall", [forecast("afternoon", "Driving rain"),
                        *layers(2, rain=100, wind=95, leaves=54, clouds=84, fog=16)]),
        (36, "gust", [atmosphere("Gust", strength=85, ticks=100)]),
        (38, "storm", [forecast("afternoon", "Thunderstorm"), lamps(60, 3),
                       atmosphere("Set", channel="thunder", enabled=True),
                       atmosphere("TriggerStrike")]),
        (42, "nightfall", [forecast("night", "Thunderstorm"), lamps(100, 3),
                           atmosphere("SetTime", time="night"),
                           *layers(3, leaves=0, wind=65)]),
        (44, "night_strike", [atmosphere("TriggerStrike")]),
        (46, "clearing", [forecast("night", "Clearing"),
                          atmosphere("Set", channel="thunder", enabled=False),
                          *layers(4, rain=0, clouds=0, fog=0, wind=25)]),
        (50, "lanterns", [forecast("night", "Lantern sparks"), *layers(2, embers=52)]),
        (56, "dawn", [forecast("morning", "Sea mist"), lamps(DAWN_LAMPS, 4),
                      atmosphere("ResetTime", fade_ticks=4 * HZ),
                      *layers(4, embers=0, wind=BREEZE, fog=MIST)]),
    ]


def clock_rules():
    # OnStart and OnUpdate read the same pre-command flags. Skip the old
    # clock on entry, including a return from another Bellwake room.
    later = {"EntryReason": {"any_of": ["Later"]}}
    yield {"id": "weather_start", "trigger": "OnStart", "actions": [
        set_flag("weather_tick", "int", 1), forecast("morning", "Sea mist"),
        lamps(DAWN_LAMPS, 0), {"ShowUi": {"ui_id": "forecast"}},
    ]}
    yield {"id": "weather_clock", "trigger": "OnUpdate", "conditions": [
        later, {"Expression": {"expression": f"flags.weather_tick < {PERIOD - 1}"}},
    ], "actions": [{"IncrementFlag": {"flag": "weather_tick", "amount": 1}}]}
    repeat = (SECONDS, "repeat", [set_flag("weather_tick", "int", 0)])
    for second, name, actions in [*timeline(), repeat]:
        yield {"id": f"weather_{name}", "trigger": "OnUpdate", "conditions": [
            later, {"FlagEquals": {"flag": "weather_tick",
                                   "value": {"type": "int", "value": second * HZ - 1}}},
        ], "actions": actions}


def forecast_strip():
    # Keep the original painted HUSHPORT title, cover only the button hints.
    night = [4, 4, 16, 255]
    mint = [31, 203, 141, 255]

    def label(name, x, width, color, segments):
        return {
            "id": name,
            "layout": {"offset": [x, 224], "size": [width, 16], "margin": {}, "padding": {}},
            "style": {"fill_color": night, "border_color": night, "text_color": color,
                      "typography": {"font_size_px": 58, "weight": "Bold"}},
            "kind": {"kind": "label", "content": {"segments": segments}},
        }

    caption = label("conditions", 60, 200, [255, 246, 213, 255], [
        {"kind": "binding", "binding": {"kind": "value_path", "path": "flags.weather_caption"}},
    ])
    counter = label("elapsed", 260, 60, mint, [
        {"kind": "binding", "binding": {"kind": "expression", "expression": f"flags.weather_tick / {HZ}"}},
        {"kind": "literal", "text": f" / {SECONDS} s"},
    ])
    progress = {
        "id": "minute",
        "layout": {"offset": [0, 238], "size": [320, 2], "margin": {}, "padding": {}},
        "style": {"fill_color": night, "border_color": night, "accent_color": mint},
        "kind": {"kind": "progress_bar", "value": {"mode": "current_max",
                 "current": {"kind": "value_path", "path": "flags.weather_tick"},
                 "max": {"kind": "expression", "expression": str(PERIOD)}}},
    }
    return {"id": "forecast", "title": "Hushport forecast", "root": {
        "id": "root", "layout": {"anchor": "stretch", "padding": {}, "margin": {}},
        "kind": {"kind": "grid_container", "columns": 1, "spacing": {}},
        "children": [caption, counter, progress],
    }}


def harbour_lights(scene):
    scene["daylight"] = {"time": "morning", "fade_ticks": 3 * HZ}
    scene["lighting"]["style"] = "original"
    lights = scene["lighting"]["lights"]
    lights.append({"id": "square", "radius": 39, "motion": "flicker", "intensity": 1.15})
    lights.append({"id": "bell_crest", "position": [160, 145], "radius": 36,
                   "motion": "pulse", "period": 180, "intensity": 0.62})
    for light in lights:
        light["group"] = "lamps"
        if light["id"] in LANTERNS:
            light["position"] = LANTERNS[light["id"]]


def add_weather_loop(project, scene, rules):
    harbour_lights(scene)
    air = scene["atmosphere"]
    air["wind"]["strength"] = BREEZE
    air["rain"]["enabled"] = air["leaves"]["enabled"] = False
    air.update({
        "fog": {"enabled": True, "density": MIST, "top": 62, "height": 178,
                "edge_fade": 38, "color": "#A0B1C9"},
        "clouds": {"shadow": 58, "softness": 54},
        "storm": {"frequency": 0, "rumble": False},
        "lightning": {"enabled": True, "strength": 85},
        "embers": {"ambient": 0, "wind_response": 50, "cinders": 52,
                   "sources": [{"position": [x - 2, y - 2], "size": [5, 5]}
                               for x, y in LANTERNS.values()]},
    })
    # Keep inventory, conversations, the bell and all exits available during play.
    rules["first_day"]["actions"] = [a for a in rules["first_day"]["actions"] if "StartDialog" not in a]
    for rule in rules.values():
        if any("SwitchScene" in a for a in rule["actions"]):
            rule["actions"].append({"HideUi": {"ui_id": "forecast"}})
    scene["rules"]["rules"].extend(clock_rules())
    with (project / "project.toml").open("a", encoding="utf-8") as file:
        file.write("""
[[runtime.flags.declarations]]
id = "weather_tick"
default_value = { type = "int", value = 0 }

[[runtime.flags.declarations]]
id = "weather_caption"
default_value = { type = "string", value = "MORNING    /    Sea mist" }
""")
    (project / "ui/forecast.json").write_text(
        json.dumps(forecast_strip(), indent=2) + "\n", encoding="utf-8")
