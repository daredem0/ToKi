"""Generate Ashfall's original pixel tiles and a standalone, editable ToKi project."""
import json
import math
import random
import shutil
import struct
import zlib


W, H = 320, 240
# World centre and radius of each smouldering stump in pixels.
COALS = [(61, 122, 10), (213, 132, 8), (256, 200, 13)]


class Pixels:
    """Small drawing surface for the two 20 by 15 tile layers."""

    def __init__(self):
        self.rows = [[None] * W for _ in range(H)]

    def dot(self, x, y, color):
        if 0 <= x < W and 0 <= y < H:
            self.rows[y][x] = color

    def span(self, x, y, width, color):
        if 0 <= y < H:
            lo, hi = max(0, x), min(W, x + width)
            if hi > lo:
                self.rows[y][lo:hi] = [color] * (hi - lo)

    def oval(self, x, y, rx, ry, color):
        for dy in range(-ry, ry + 1):
            half = round(rx * math.sqrt(1 - (dy / ry) ** 2))
            self.span(x - half, y + dy, 2 * half + 1, color)

    def line(self, a, b, color, size=1):
        steps = max(1, abs(a[0] - b[0]), abs(a[1] - b[1]))
        for i in range(steps + 1):
            x = a[0] + round((b[0] - a[0]) * i / steps)
            y = a[1] + round((b[1] - a[1]) * i / steps)
            self.span(x, y, size, color)


def sky(p, rng):
    # The violet horizon fades behind the distant tree line.
    for y, color in [(0, 0x101125), (12, 0x14162D), (23, 0x191D38), (31, 0x202644),
                     (39, 0x29304D), (48, 0x323959), (57, 0x404465), (67, 0x525071),
                     (76, 0x6E586D), (84, 0x8B626C), (93, 0xB47369), (100, 0xCA8266)]:
        for j in range(y, H):
            p.span(0, j, W, color)
    for _ in range(120):
        p.dot(rng.randrange(W), rng.randrange(72), rng.choice([0x424A6B, 0x556484, 0x8396AD]))
    for r, color in [(25, 0x28334F), (19, 0x34425F), (14, 0x50607A), (11, 0xEBEDD6)]:
        p.oval(158, 33, r, r, color)
    p.oval(162, 30, 10, 10, 0x34425F)
    for x, y in [(120, 45), (162, 50), (63, 26), (82, 62), (221, 55), (241, 40)]:
        for i in range(9):
            p.span(x + rng.randrange(-18, 19), y + rng.randrange(-2, 4),
                   rng.randrange(6, 34), p.rows[y][3])
    for h, shade in [(96, 0x594C63), (110, 0x41405A), (118, 0x2F344D)]:
        for x in range(W):
            y = h + round(5 * math.sin(x * 0.06 + h) + 10 * math.sin(x * 0.022) + rng.randrange(3))
            p.line((x, y), (x, 150), shade)


def branch(p, rng, origin, dx, dy, color, width, forks):
    x, y = origin
    joint = x + dx // 2, y + dy // 3
    tip = x + dx, y + dy
    p.line(origin, joint, color, width)
    p.line(joint, tip, color, max(1, width - 1))
    if forks:
        branch(p, rng, joint, dx // 4, dy // 2 - rng.randrange(2, 7), color,
               max(1, width - 1), forks - 1)
        bend = rng.choice([-1, 1]) * rng.randrange(2, 7)
        branch(p, rng, tip, dx // 3 + bend, dy // 2, color, 1, forks - 1)


def snag(p, rng, x, foot, height, radius, bark, rim):
    # Bent trunks with snapped forks, thin rim lighting and roots.
    lean = rng.randrange(-9, 10)
    sway = rng.random() * 6
    for i in range(height):
        t = i / height
        y = foot - i
        center = x + round(lean * t + 2 * math.sin(t * 7 + sway))
        w = max(1, round(radius * (0.32 + 0.68 * (1 - t) + 0.6 * (1 - t) ** 14)))
        p.span(center - w, y, 2 * w, bark)
        if i % 21 < 16:
            p.dot(center + (w - 1 if x < 155 else -w), y, rim)
        if radius >= 5 and i % 37 < 18:
            p.dot(center - w // 3, y, rim)
        if i > height // 4 and i % max(9, height // 6) == 0:
            length = rng.randrange(5, max(10, height // 4))
            side = rng.choice([-1, 1])
            branch(p, rng, (center, y), side * length, -rng.randrange(6, length + 8),
                   bark, max(1, w // 2), 2 if radius > 3 else 1)
    if radius > 2:
        for direction in [-1, 1]:
            for dy in [-1, 4, 7]:
                reach = rng.randrange(2, 6) * radius
                p.line((x, foot - rng.randrange(3, 12)), (x + direction * reach, foot + dy),
                       bark, radius // 2)


def forest(p, rng):
    for count, y, bark, rim in [(72, 115, 0x474159, 0x65516A), (39, 124, 0x2C2B44, 0x433E55),
                                (18, 133, 0x181C32, 0x352E46)]:
        for _ in range(count):
            x = rng.randrange(W)
            if 114 < x < 200 and rng.random() < 0.67:
                continue
            height = rng.randrange(18, 90) + abs(160 - x) // 5
            snag(p, rng, x, y, height, rng.choice([1, 1, 2]), bark, rim)
    for x, h, r in [(3, 159, 12), (52, 126, 6), (83, 91, 4), (119, 70, 3),
                    (201, 88, 4), (232, 149, 6), (277, 112, 6), (314, 143, 9)]:
        snag(p, rng, x, 139, h, r, 0x101325, 0x393149)


def clearing(p, rng):
    for x in range(W):
        line = 126 + round(4 * math.sin(x / 21) + 3 * math.cos(x / 14)) + rng.randrange(4)
        p.line((x, line), (x, H), 0x16192C)
        low = 189 + round(7 * math.sin(x / 34))
        high = 148 + round(4 * math.cos(x / 23))
        for pad, color in [(9, 0x212339), (3, 0x292D47), (0, 0x353C58), (-6, 0x424967)]:
            p.line((x, high - pad + rng.randrange(4)), (x, low + pad + rng.randrange(5)), color)
    # A stretch of wet ash catches the moon. A few orange cracks remain near the edges.
    for _ in range(1500):
        x, y = rng.randrange(W), rng.randrange(130, 224)
        if 153 < y < 184:
            tone = rng.choice([0x2C334E, 0x383D59, 0x555F7A, 0x303853])
            if abs(x - 151) < rng.randrange(10, 58):
                tone = rng.choice([0x75849B, 0x596887, 0x505973])
        else:
            tone = rng.choice([0x0C1124, 0x16182D, 0x282B46, 0x454059])
        p.span(x, y, rng.randrange(1, 9), tone)
    for _ in range(118):
        x, y = rng.randrange(W), rng.choice([rng.randrange(126, 149), rng.randrange(191, 239)])
        p.oval(x, y, rng.randrange(2, 8), rng.randrange(1, 4), 0x101021)
        p.span(x - 1, y - 2, 3, rng.choice([0x504058, 0x413C52, 0x91453A]))
    for _ in range(34):
        x, y = rng.randrange(W), rng.randrange(188, 240)
        branch(p, rng, (x, y), rng.randrange(-7, 9), -rng.randrange(3, 12), 0x0B0D1D, 2, 1)


def stump(p, rng, x, y, radius):
    # A broken rim above a bed of coals. Keep the brightest parts in the splits.
    foot = y + radius + 3
    shadow, bark, rim = 0x0C0D1B, 0x251522, 0x613036
    p.oval(x, foot, radius + 10, 4, shadow)
    for sign in (-1, 1):
        for i in range(3):
            start = x + sign * (radius - i * 2)
            end = x + sign * (radius + rng.randint(4, 12))
            p.line((start, y + 3), (end, foot + i), shadow, 4)
            p.line((start, y + 3), (end, foot + i - 1), bark)
    high = rng.choice([-1, 1])
    for dx in range(-radius, radius + 1):
        rise = (dx * high + radius) / (radius * 2)
        top = y - rng.randrange(2, 6) - round(11 * rise ** 4)
        toe = foot + rng.randrange(-1, 2)
        shade = rng.choice([shadow, bark, 0x39202A])
        p.line((x + dx, top), (x + dx, toe), shade)
        p.dot(x + dx, top, rim)
    p.oval(x, y, radius - 1, 3, 0x631824)
    for _ in range(radius * 2):
        dx = rng.randrange(1 - radius, radius - 2)
        dy = rng.randrange(-2, 3)
        p.span(x + dx, y + dy, rng.randint(1, 4),
               rng.choice([bark, 0x351420, 0xAA2820, 0xD04420, 0xFF812D]))
    for dx in range(2 - radius, radius, 5):
        crack = x + dx
        start = y + rng.randrange(-2, 3)
        stop = foot - rng.randrange(2, 7)
        for j in range(start, stop):
            if rng.randrange(4) == 0:
                crack += rng.choice([-1, 1])
            p.dot(crack, j, 0xD4371A if j < start + 3 else 0x80201D)
        p.span(x + dx - 1, start, 3, 0xFF8727)
        p.dot(x + dx, start, 0xFFD87C)
    for _ in range(25):
        dx, dy = rng.randrange(-21, 22), rng.randrange(1, 21)
        p.span(x + dx, y + dy, rng.choice([1, 1, 2]),
               rng.choice([0x5D1C2A, 0xA6331F, 0xF06122, 0xFFB343]))

def draw():
    rng = random.Random(551)
    back, front = Pixels(), Pixels()
    sky(back, rng)
    forest(back, rng)
    clearing(back, rng)
    for i in range(13):
        back.line((210, 126 + i), (286, 142 + i), rng.choice([0x111121, 0x281723, 0x432536]))
    branch(back, rng, (241, 135), 19, -10, 0x141124, 4, 1)
    for x, y, radius in COALS:
        stump(back, rng, x, y, radius)
    for x, y, height, radius in [(25, 198, 250, 12), (93, 146, 166, 6),
                                 (302, 209, 250, 13), (269, 146, 134, 5)]:
        snag(front, rng, x, y, height, radius, 0x080C19, 0x2A263C)
    for x in range(W):
        y = 228 - round(36 * (abs(x - 155) / 170) ** 2) + rng.randrange(9)
        front.line((x, y), (x, H), 0x080B18)
        if rng.randrange(6) == 0:
            branch(front, rng, (x, y + 3), rng.randrange(-7, 9), -rng.randrange(4, 19),
                   0x080B18, 2, 1)
    return back, front


def write_png(path, layers):
    """Stack the two tile grids in one RGBA atlas using unfiltered PNG rows."""
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))

    raster = bytearray()
    for layer in layers:
        for row in layer.rows:
            raster.append(0)
            for color in row:
                raster.extend((0 if color is None else color * 256 + 255).to_bytes(4, "big"))
    header = struct.pack(">IIBBBBB", W, H * len(layers), 8, 6, 0, 0, 0)
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header)
                     + chunk(b"IDAT", zlib.compress(raster, 9)) + chunk(b"IEND", b""))


def dump(path, data):
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def tiles(assets):
    layers = draw()
    write_png(assets / "sprites/ashfall.png", layers)
    atlas = {"image": "ashfall.png", "tile_size": [16, 16], "tiles": {}}
    tileset = {"tile_size": [16, 16], "entries": {}}
    terrain = {"size": [20, 15], "tile_size": [16, 16], "tileset": "wildwood.json", "layers": []}
    for depth, name in enumerate(["clearing", "charred trunks"]):
        layer = {"name": name, "tiles": [], "above_entities": bool(depth),
                 "collision_enabled": not depth}
        for y in range(15):
            for x in range(20):
                key = f"ash_{depth}_{x}_{y}"
                sid = f"ashfall/tile/{key}"
                solid = not depth and not (3 <= x <= 16 and 9 <= y <= 11)
                atlas["tiles"][key] = {
                    "position": [x, y + depth * 15],
                    "properties": {"solid": solid, "trigger": False},
                }
                tileset["entries"][sid] = {"atlas_name": "ashfall.json",
                                           "kind": "tile", "source_name": key}
                layer["tiles"].append(sid)
        terrain["layers"].append(layer)
    dump(assets / "sprites/ashfall.json", atlas)
    dump(assets / "tilesets/wildwood.json", tileset)
    dump(assets / "tilemaps/Ashfall.json", terrain)


def forest_scene(gust):
    sources = [{"position": [x - r + 2, y - 2], "size": [2 * (r - 2), 4]}
               for x, y, r in COALS]
    lights = [{"id": f"coal_{i}", "position": [x, y], "preset": "fire", "motion": "flicker",
               "radius": 39, "intensity": 2.2} for i, (x, y, _) in enumerate(COALS)]
    return {
        "name": "Ashfall", "maps": ["Ashfall"], "entities": [],
        "description": "Walk along the wet ash with WASD. Press E to stir the embers.",
        "anchors": [{"id": "start", "kind": "SpawnPoint", "position": [119, 152], "facing": "Right"}],
        "player_entry": {"entity_definition_name": "kip", "spawn_point_id": "start"},
        "lighting": {
            "style": "original",
            "lights": lights,
            "paint": [{"material": "metal", "position": [177, 139], "size": [49, 13]}],
        },
        "atmosphere": {
            "seed": 114,
            "wind": {"enabled": True, "strength": 68, "direction": "right", "gustiness": 65,
                     "squall_strength": 40,
                     "windbreaks": [{"position": [86, 2], "size": [13, 144]},
                                    {"position": [264, 21], "size": [11, 124]}]},
            "fog": {"enabled": True, "color": "#72799C", "density": 33, "top": 66, "height": 125,
                    "ground": 75, "wind_response": 63, "breakup": 85, "edge_fade": 62},
            "embers": {"enabled": True, "amount": 82, "heat": 91, "ambient": 27, "cinders": 24,
                       "glints": True, "sources": sources},
        },
        "rules": {"rules": [
            {"id": "stir_the_ashes", "trigger": {"OnKey": {"key": "Interact"}}, "actions": [gust]}
        ]},
    }


def create_forest(root, bellwake, gust):
    for folder in ["entities", "scenes", "assets/sprites", "assets/tilesets", "assets/tilemaps",
                   "assets/audio/music", "assets/audio/sfx", "dialogs", "ui"]:
        (root / folder).mkdir(parents=True)
    for file in ["entities/kip.json", "assets/sprites/cast.json", "assets/sprites/cast.png"]:
        shutil.copyfile(bellwake / file, root / file)
    tiles(root / "assets")
    dump(root / "scenes/Ashfall.json", forest_scene(gust))
    (root / "project.toml").write_text("""[project]
name = "Ashfall"
version = "1.0.0"
created = "2026-12-24T00:00:00Z"
modified = "2026-12-24T00:00:00Z"
toki_editor_version = "0.2.5"
description = "A moonlit forest after the fire. Walk with WASD and press E to stir the embers."

[scenes]
Ashfall = "scenes/Ashfall.json"

[assets]
sprites = "assets/sprites/"
tilemaps = "assets/tilemaps/"
audio = "assets/audio/"

[editor]
last_scene = "Ashfall"

[runtime.lighting]
enabled = true
style = "original"

[runtime.display]
resolution_width = 320
resolution_height = 240
show_ground_shadows = false
vsync = true
timing_mode = "fixed"

[runtime.display.viewport]
mode = "integer_scale"
factor = "auto"
""", encoding="utf-8")
