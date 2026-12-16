"""Game maps from tools/art/levels.py: checked, then written where the game reads them.

python3 tools/art/maps.py    -> assets/maps/<level>/ground.png, assets/maps/<level>.json, docs/images/<level>-map.png

The JSON is in the game's coordinates: pixels from the map's bottom-left corner, y up. Objects stand with their
bottom-left corner at (x, y); `foot` is the part of the ground they block ([x0, y0, x1, y1]). Flat things (rugs,
windows, the jetty, fences) are drawn into the ground image instead. `blocked` lists the 16 px cells nothing walks
on (water, walls, fences), bottom row first, one string per row. `exits` are spots that lead to another map, arriving
at `arrive`; `things` are spots the hero can look at. A dark map (a mine) also has `dark`, a sheet drawn over
everything on it, clear round its lanterns (dark.png).
"""
import json, os, sys
from levels import LEVELS, FLAT, CELL, foot, layout_problems
from scenes import ENTRANCES
from sheets import ROOT, OUT, scale


# object name -> (what turns, its box's top-left inside the object's sprite, frames)
ANIMS = {"mill": ("wheel", 58, 47, [f"river/wheel_{k}.png" for k in range(5)]),
         "millstone": ("millstone", 0, 0, ["river/millstone.png", "river/millstone_1.png", "river/millstone_2.png"])}

SET_IN_ROCK = {"dome_wall"}  # drawn over rock cells, but lit like the floor in front of them

RADIUS = 72  # how far a lantern lights, fully, before the dark steps in
SHADE = (0, 165, 220)  # the dark's alpha: lit, one step out, two steps out (and rock). The game blends in linear
# light, which makes ink paler than the same alpha blended in sRGB: these are set for the game (dark() shows it)


def lights(s):
    """Where a dark map's light comes from: each lantern's flame, and any extra spots the level names."""
    return [(x + 8, b - 30) if "work_lamp" in getattr(spr, "path", "") else (x + 10, b - 20) for n, spr, x, b in s.objects if n == "lantern"] + getattr(s, "lights", [])


def overlay(s):
    """A dark map (a mine) gets one sheet of dark drawn over everything on it, ground, objects, the hero, Pip, foes
    alike: clear round each lantern, ink a step out, darker beyond and on the rock but for the lantern itself (dithered at each edge). So
    whoever walks by a lantern is lit like the ground under them (Henry 2026-12-15: the lights lit only the
    rails). None for a map in daylight."""
    if not getattr(s, "dark", False):
        return None
    from PIL import Image
    ls, radius = lights(s), getattr(s, "radius", RADIUS)
    boxes = [(x, b - spr.height, x + spr.width, b) for n, spr, x, b in s.objects if n in SET_IN_ROCK]
    lamps = {(x + i, b - spr.height + j) for n, spr, x, b in s.objects if n == "lantern"
             for i in range(spr.width) for j in range(spr.height) if spr.getpixel((i, j))[3]}
    im = Image.new("RGBA", (s.w, s.h), (0, 0, 0, 0))
    px = im.load()
    for y in range(s.h):
        for x in range(s.w):
            d = min(((x - lx) ** 2 + (y - ly) ** 2) ** 0.5 for lx, ly in ls) if ls else 1e9
            d += 3 if (x + y) % 2 else -3
            k = 0 if d < radius else 1 if d < 2 * radius else 2
            if any(x0 <= x < x1 and y0 <= y < y1 for x0, y0, x1, y1 in boxes):
                k = min(k, 1)  # a thing set into the rock (the grey door) is part of the room, not the rock's dark
            elif s.terrain((x + 8) // 16, (y + 8) // 16) == "rock":
                k = 0 if (x, y) in lamps else 2
            if k:
                px[x, y] = (0x14, 0x10, 0x1a, SHADE[k])
    return im


def lit_problems(s, sheet):
    """Every light must light the ground round it: the sheet clear under and beside each flame, wherever that is
    floor (rock stays dark), and at least the spot under it must be floor."""
    out = []
    for lx, ly in lights(s):
        for dx, dy in ((0, 0), (0, 24), (-24, 16), (24, 16)):
            x, y = lx + dx, ly + dy
            if not (0 <= x < s.w and 0 <= y < s.h):
                continue
            rock = s.terrain((x + 8) // 16, (y + 8) // 16) == "rock"
            if dy == 24 and rock:
                out.append(f"light at {lx},{ly} stands with no floor under it")
            elif not rock and sheet.getpixel((x, y))[3]:
                out.append(f"light at {lx},{ly} leaves {x},{y} dark")
    return out


def dark(s, im):
    """`im` as the game shows it: the dark sheet laid over it, blended in linear light like the game."""
    sheet = overlay(s)
    if sheet is None:
        return im
    lin = [((c / 255) / 12.92 if c / 255 <= 0.04045 else ((c / 255 + 0.055) / 1.055) ** 2.4) for c in range(256)]
    srgb = lambda v: round(255 * (12.92 * v if v <= 0.0031308 else 1.055 * v ** (1 / 2.4) - 0.055))
    out = im.convert("RGBA").copy()
    po, ps = out.load(), sheet.load()
    for y in range(s.h):
        for x in range(s.w):
            r, g, b, a = ps[x, y]
            if a:
                k = a / 255
                p = po[x, y]
                po[x, y] = tuple(srgb(lin[d] * (1 - k) + lin[c] * k) for d, c in zip(p[:3], (r, g, b))) + (p[3],)
    return out


def build(name):
    level = LEVELS[name]()
    s = level.scene
    im, problems = s.render(people=level.people + level.foes)
    im = dark(s, im)
    problems += layout_problems(level)
    sheet = overlay(s)
    if sheet is not None:
        problems += lit_problems(s, sheet)
    return level, im, problems


def arrival(levels, to, door):
    """Where the hero stands after going through a door into `to`: just inside a room's front gap, or just in
    front of a building's door in town."""
    target = levels[to]
    if door in getattr(target, "arrivals", {}):  # a level that names where you step out (its spot below the door is a scene's)
        return target.arrivals[door]
    for x, y, t, d in target.exits:
        if d == door:  # the matching exit back: step off it, in from a map's side edge, up from a room's front gap,
            # else down
            if x < 24:
                return (x + 20, y)
            if x > target.scene.w - 24:
                return (x - 20, y)
            front_gap = y > target.scene.h - 24
            return (x, y - 20) if front_gap else (x, y + 18)
    raise SystemExit(f"{to} has no way back through {door}")


def sprite_width(path):
    from PIL import Image
    return Image.open(os.path.join(ROOT, "assets", "textures", path)).width


def export(name, level, levels):
    s = level.scene
    flat = [o for o in s.objects if o[0] in FLAT or o[0] == "gate"]
    ground, _ = s.ground()
    for n, spr, x, b in flat:
        ground.alpha_composite(spr, (x, b - spr.height))
    s.fences(ground)
    s.draw_rails(ground)
    sheet = overlay(s)
    H = s.h
    up = lambda r: [r[0], H - r[3], r[2], H - r[1]]  # level rect (y down) -> game rect (y up)
    objects = []
    for n, spr, x, b in s.objects:
        if (n, spr, x, b) in flat:
            continue
        o = {"name": n, "sprite": "textures/" + spr.path, "x": x, "y": H - b, "w": spr.width, "h": spr.height}
        f = foot(n, spr, x, b)
        if f:
            o["foot"] = up(f)
        objects.append(o)
    grid = level.blocked_grid(feet=False)
    for cx, cy in s.fence:
        grid[cy][cx] = True
    blocked = ["".join("#" if c else "." for c in row) for row in reversed(grid)]  # bottom row first
    exits = []
    for x, y, to, door in level.exits:
        e = {"x": x, "y": H - y, "to": to, "door": door}
        if to in levels:
            ax, ay = arrival(levels, to, door if to == "hearthvale" else door)
            e["arrive"] = [ax, levels[to].scene.h - ay]
        exits.append(e)
    data = {"width": s.w, "height": H, "ground": f"maps/{name}/ground.png",
            "spawn": [level.spawn[0], H - level.spawn[1]], "blocked": blocked, "objects": objects,
            "people": [{"name": n, "sprite": "textures/" + p, "x": x, "y": H - y, **({} if sprite_width(p) == 32 else {"w": sprite_width(p)})} for n, p, x, y in level.people],
            "exits": exits, "things": [{"name": n, "x": x, "y": H - y} for n, x, y in level.things],
            "foes": [{"name": n, "sprite": "textures/" + p, "x": x, "y": H - y, "w": sprite_width(p)} for n, p, x, y in level.foes]}
    # flat things are part of the ground image, but the game must know where their pictures are to take a tap on them
    # (Henry 2026-12-16: tapping the ring's window did nothing)
    data["flat"] = [{"name": n, "sprite": "", "x": x, "y": H - b, "w": spr.width, "h": spr.height}
                    for n, spr, x, b in flat if n not in ("wall_face", "glow_pipe", "row_mark")]
    # things that move (Henry 2026-12-15: what the story says turns or flows must, on screen): frames laid over
    # an object, which the game steps through while the story says it moves (Story::animated), else shows frame 0
    from PIL import Image as _Image
    anims = []
    for n, spr, x, b in s.objects:
        if n in ANIMS:
            what, ox, oy, frames = ANIMS[n]
            fw, fh = _Image.open(os.path.join(ROOT, "assets", "textures", frames[0])).size
            anims.append({"name": what, "x": x + ox, "y": H - (b - spr.height + oy + fh), "base": H - b,
                          "frames": ["textures/" + f for f in frames]})
    # the corridor's numbered squares: a marker laid over each floor_plate, pulsing while it is the next to step on
    plates = sorted((x, b) for n, spr, x, b in s.objects if n == "floor_plate")
    for i, (x, b) in enumerate(plates, 1):
        anims.append({"name": f"plate_{i}", "x": x, "y": H - b, "base": 200,
                      "frames": [f"textures/corridor/plate_{i}_{k}.png" for k in (0, 1, 2, 3, 4, 3, 2, 1)]})
    if anims:
        data["animations"] = anims
    if getattr(s, "stream", None):  # a river's channel, where ripples run while it flows (Story::flowing)
        x0, x1 = s.stream
        skip = [[H - b, H - b + spr.height] for n, spr, x, b in flat if x < x1 and x + spr.width > x0]
        data["stream"] = {"x": [x0, x1], "skip": sorted(skip)}
    d = os.path.join(ROOT, "assets", "maps")
    os.makedirs(os.path.join(d, name), exist_ok=True)
    ground.save(os.path.join(d, name, "ground.png"))
    if sheet is not None:
        data["dark"] = f"maps/{name}/dark.png"
        sheet.save(os.path.join(d, name, "dark.png"))
    with open(os.path.join(d, f"{name}.json"), "w") as f:
        json.dump(data, f, separators=(",", ":"))
    return data


if __name__ == "__main__":
    names = sys.argv[1:] or list(LEVELS)
    built, bad = {}, 0
    for name in LEVELS:
        built[name] = build(name)
    for name in names:
        level, im, problems = built[name]
        for p in problems:
            print(f"{name}: {p}")
        bad += len(problems)
        scale(im, 2).save(os.path.join(OUT, f"{name}-map.png"))
    if bad:
        sys.exit(f"{bad} problems")
    levels = {n: b[0] for n, b in built.items()}
    for name in names:
        data = export(name, built[name][0], levels)
        print(f"{name}: {data['width']}x{data['height']}, {len(data['objects'])} objects, "
              f"{len(data['people'])} people, {len(data['exits'])} exits")
