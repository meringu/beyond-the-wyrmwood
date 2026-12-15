"""Game maps from tools/art/levels.py: checked, then written where the game reads them.

python3 tools/art/maps.py    -> assets/maps/<level>/ground.png, assets/maps/<level>.json, docs/images/<level>-map.png

The JSON is in the game's coordinates: pixels from the map's bottom-left corner, y up. Objects stand with their
bottom-left corner at (x, y); `foot` is the part of the ground they block ([x0, y0, x1, y1]). Flat things (rugs,
windows, the jetty, fences) are drawn into the ground image instead. `blocked` lists the 16 px cells nothing walks
on (water, walls, fences), bottom row first, one string per row. `exits` are spots that lead to another map, arriving
at `arrive`; `things` are spots the hero can look at.
"""
import json, os, sys
from levels import LEVELS, FLAT, CELL, foot, layout_problems
from scenes import ENTRANCES
from sheets import ROOT, OUT, scale


def dark(s, im):
    """A mine is dark but for its lanterns (scenes.darken), the rock darkest. Only the ground is darkened in the game:
    what stands on it is drawn as it is."""
    if not getattr(s, "dark", False):
        return im
    from scenes import darken
    lights = [(x + 10, b - 20) for n, spr, x, b in s.objects if n == "lantern"] + getattr(s, "lights", [])
    return darken(im, lights, unlit=lambda x, y: s.terrain((x + 8) // 16, (y + 8) // 16) == "rock")


def build(name):
    level = LEVELS[name]()
    s = level.scene
    im, problems = s.render(people=level.people + level.foes)
    im = dark(s, im)
    problems += layout_problems(level)
    return level, im, problems


def arrival(levels, to, door):
    """Where the hero stands after going through a door into `to`: just inside a room's front gap, or just in
    front of a building's door in town."""
    target = levels[to]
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


def export(name, level, levels):
    s = level.scene
    flat = [o for o in s.objects if o[0] in FLAT or o[0] == "gate"]
    ground, _ = s.ground()
    for n, spr, x, b in flat:
        ground.alpha_composite(spr, (x, b - spr.height))
    s.fences(ground)
    s.draw_rails(ground)
    ground = dark(s, ground)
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
            "people": [{"name": n, "sprite": "textures/" + p, "x": x, "y": H - y} for n, p, x, y in level.people],
            "exits": exits, "things": [{"name": n, "x": x, "y": H - y} for n, x, y in level.things],
            "foes": [{"name": n, "sprite": "textures/" + p, "x": x, "y": H - y} for n, p, x, y in level.foes]}
    d = os.path.join(ROOT, "assets", "maps")
    os.makedirs(os.path.join(d, name), exist_ok=True)
    ground.save(os.path.join(d, name, "ground.png"))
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
