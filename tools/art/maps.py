"""Game maps from the mock scenes: the same layout and checks, written where the game reads them.

python3 tools/art/maps.py    -> assets/maps/<area>/ground.png, assets/maps/<area>.json, docs/images/<area>-map.png

The JSON is in the game's coordinates: pixels from the map's bottom-left corner, y up. Objects stand with their
bottom-left corner at (x, y); `foot` is the part of the ground they block ([x0, y0, x1, y1]), `doors` the spots in
front of a door. `blocked` lists the 16 px cells nothing walks on (water), bottom row first, one string per row.
"""
import json, os, sys
from scenes import Scene, BLOCKED, ENTRANCES, hearthvale_town
from sheets import ROOT, OUT, scale

TREES = {"oak_tree", "pine_tree"}

def foot(n, s, x, b):
    """The ground an object stands on, in mock pixels (y down): a building's lower half, a tree's trunk, a prop's base."""
    x0, x1, _, _ = Scene.bases(n, s)[0]
    if n in TREES:
        mid = (x0 + x1) // 2
        x0, x1, depth = mid - 5, mid + 5, 6
    else:
        depth = 8 if s.height <= 32 else s.height // 2
    return x + x0, b - depth, x + x1 + 1, b

def export(name, build):
    s, people = build()
    im, problems = s.render(people=[p for p in people if p[0] != "hero"])
    for p in problems:
        print(f"{name}: {p}")
    if problems:
        sys.exit(1)
    ground, _ = s.ground()
    H = s.h
    up = lambda r: [r[0], H - r[3], r[2], H - r[1]]  # mock rect (y down) -> game rect (y up)
    objects = []
    for n, spr, x, b in s.objects:
        o = {"name": n, "sprite": "textures/" + spr.path, "x": x, "y": H - b}
        if n not in {"jetty", "flowers"}:
            o["foot"] = up(foot(n, spr, x, b))
        doors = [[x + ex, H - (b - ey)] for ex, ey in ENTRANCES.get(n, [])]
        if doors:
            o["doors"] = doors
        objects.append(o)
    blocked = []
    for y in reversed(range(s.rows)):  # bottom row first
        row = ""
        for x in range(s.cols):
            wet = sum(s.terrain(x + i, y + j) in BLOCKED for i in (0, 1) for j in (0, 1))
            row += "#" if wet >= 2 else "."
        blocked.append(row)
    hero = next(p for p in people if p[0] == "hero")
    data = {"width": s.w, "height": H, "ground": f"maps/{name}/ground.png", "spawn": [hero[2], H - hero[3] + 10],
            "blocked": blocked, "objects": objects,
            "people": [{"name": n, "sprite": "textures/" + p, "x": x, "y": H - y} for n, p, x, y in people if n != "hero"]}
    d = os.path.join(ROOT, "assets", "maps")
    os.makedirs(os.path.join(d, name), exist_ok=True)
    ground.save(os.path.join(d, name, "ground.png"))
    with open(os.path.join(d, f"{name}.json"), "w") as f:
        json.dump(data, f, separators=(",", ":"))
    scale(im, 2).save(os.path.join(OUT, f"{name}-map.png"))
    print(f"{name}: {s.w}x{H}, {len(objects)} objects, {len(data['people'])} people")

if __name__ == "__main__":
    export("hearthvale", hearthvale_town)
