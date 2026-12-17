"""The game's levels: Hearthvale's town and the rooms behind its doors, with the layout checks they must pass.

maps.py exports them for the game. The mock screens in scenes.py are art references; these are the playable maps.

Layout rules (Henry, 2026-12-13: "everything is jammed in one spot, you can't walk along the path"), checked by
layout_problems() for every level:
- people stand off the roads, at least a tile clear of any path, so a road is never blocked;
- every road tile is walkable, so walking along a road follows it;
- things that block walking keep a gap a hero fits through (one free cell), buildings three cells apart;
- every door, person and thing to look at can be reached from where the hero starts.
"""
import math, random
from PIL import Image, ImageDraw
import scenes
from scenes import Scene, char, route_vertices, BLOCKED, ENTRANCES
from scale_sheet import T
from palette import NAMED as P

TREES = {"oak_tree", "pine_tree", "bush", "wyrm_tree", "twisted_tree", "eyes_bush"}
CELL = 16
WANDER = 12  # how far a foe strays from its spot: the same as src/map/objects.rs
# where a door leads: building -> room
DOORS = {"cottage_blue": "home", "inn": "inn", "mayors_hall": "hall", "cottage_red": "pips_house",
         "smithy": "smithy", "elders_lodge": "lodge"}


def foot(n, s, x, b):
    """The ground an object blocks, in level pixels (y down): a building's lower half, a tree's trunk, a prop's base."""
    if n in scenes.IN_WATER and n not in FLAT:  # a boat on the water: the water blocks already
        return None
    if n in FLAT or n == "support":
        return None
    base = Scene.bases(n, s)
    x0, x1 = (base[0][0], base[0][1]) if base else (s.getchannel("A").getbbox()[0], s.getchannel("A").getbbox()[2] - 1)
    if n in {"oak_tree", "pine_tree"}:
        mid = (x0 + x1) // 2
        x0, x1, depth = mid - 5, mid + 5, 6
    elif n in FLAT or n == "support":  # a support frame is walked through, under its beam
        return None
    else:
        depth = FOOT_DEPTH.get(n, 8 if s.height <= 32 else s.height // 2)
        # as wide as the drawing is over those rows (a bed's legs are narrower than the bed)
        box = s.crop((0, s.height - depth, s.width, s.height)).getchannel("A").getbbox()
        if box:
            x0, x1 = box[0], box[2] - 1
    return x + x0, b - depth, x + x1 + 1, b


FLAT = {"bedroll", "shaft", "gate", "jetty", "wharf", "bridge", "lily_pads", "flowers", "rug", "furs", "trapdoor", "stairs", "mat", "window", "banner", "rat_hole", "floor_plate", "wall_face", "dome_view", "hatch", "vats_hatch", "glow_pipe", "glow_pipe_up", "glow_pipe_end", "row_mark", "drain", "dais", "straw_bed", "mushroom_ring", "mushroom_ring_east"}
ROAD_FIRES = {"fire_west", "fire_east", "fire_north"}  # they shut a road: nobody walks through them
scenes.WALKABLE |= FLAT | ROAD_FIRES | {"spire_base"}  # flat things lie on the floor: walked over, drawn into the ground
FOOT_DEPTH = {"fire_west": 56, "fire_east": 56, "fire_north": 56, "dome_out": 84, "spire_base": 100, "dome_wall": 4, "ladder": 4, "bed": 24, "bar": 14, "desk": 14, "fireplace": 12, "forge": 16, "dresser": 10, "bookshelf": 10,
              "weapon_rack": 6, "kegs": 12, "table": 14, "inn_table": 14}


class Level:
    """A playable map: a Scene for the ground and objects, plus people, exits and things to look at."""

    def __init__(self, scene, people, spawn, exits=(), things=(), foes=()):
        self.scene, self.people, self.spawn = scene, people, spawn
        self.foes = list(foes)      # (fight id, sprite, x, y): foes standing on the map; the story says which are left
        self.exits = list(exits)    # (x, y, to, door name) spots that lead to another map
        self.things = list(things)  # (name, x, y) spots to tap and look at

    def blocked_grid(self, feet=True):
        """The game's walking grid, worked out the way src/map does: True where nothing may walk. Without `feet`,
        only the ground's own blocks (water, walls): the game adds objects and people itself."""
        s = self.scene
        cols, rows = s.w // CELL, s.h // CELL
        grid = [[False] * cols for _ in range(rows)]

        def block(x0, y0, x1, y1):
            for cy in range(max(0, int(y0 // CELL)), min(rows, int(math.ceil(y1 / CELL)))):
                for cx in range(max(0, int(x0 // CELL)), min(cols, int(math.ceil(x1 / CELL)))):
                    grid[cy][cx] = True
        for n, spr, x, b in s.objects if feet else []:
            f = foot(n, spr, x, b)
            if f:
                block(*f)
        for _, _, x, y in self.people if feet else []:
            block(x - 5, y - 9, x + 5, y + 1)
        for cy in range(rows):
            for cx in range(cols):
                solid = BLOCKED | getattr(s, "solid", set())
                wet = sum(s.terrain(cx + i, cy + j) in solid for i in (0, 1) for j in (0, 1))
                if wet >= 2:
                    grid[cy][cx] = True
        for x0, y0, x1, y1 in getattr(s, "walls", []):
            block(x0, y0, x1, y1)
        # decks over water (the wharf) are walked on
        for x0, y0, x1, y1 in getattr(s, "decks", []):
            for cy in range(y0 // CELL, y1 // CELL):
                for cx in range(x0 // CELL, x1 // CELL):
                    grid[cy][cx] = False
        return grid


def reachable(grid, start):
    rows, cols = len(grid), len(grid[0])
    seen, todo = {start}, [start]
    while todo:
        cx, cy = todo.pop()
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            c = (cx + dx, cy + dy)
            if 0 <= c[0] < cols and 0 <= c[1] < rows and not grid[c[1]][c[0]] and c not in seen:
                seen.add(c)
                todo.append(c)
    return seen


def layout_problems(level):
    s, problems = level.scene, []
    grid = level.blocked_grid()
    rows, cols = len(grid), len(grid[0])
    free = lambda c: 0 <= c[0] < cols and 0 <= c[1] < rows and not grid[c[1]][c[0]]
    # the cells beside each road vertex (a vertex is the corner where four cells meet)
    lanes = []
    for r, w in s.routes:
        verts = route_vertices(r, w)
        ends = {r[0], r[-1]}
        lanes.append((verts, ends))
    lane_cells = {(x + i, y + j) for verts, _ in lanes for x, y in verts for i in (-1, 0) for j in (-1, 0)}
    # people and foes stand off the roads, a cell clear
    staged = getattr(level, "staged", set())  # people only there for a scene, on the trail on purpose
    for n, _, x, y in level.people + level.foes:
        if n in staged:
            continue
        cx, cy = x // CELL, (y - 4) // CELL
        near = {(cx + i, cy + j) for i in (-1, 0, 1) for j in (-1, 0, 1)}
        if near & lane_cells:
            problems.append(f"{n} stands on or next to a road at ({x}, {y})")
    # a road is walkable all along: at every vertex but its ends, at least two of the four cells round it are free
    fires = [foot(n, spr, x, b) for n, spr, x, b in s.objects if n in ROAD_FIRES]
    for verts, ends in lanes:
        for x, y in sorted(verts):
            if any(f[0] - CELL <= x * CELL <= f[2] + CELL and f[1] - CELL <= y * CELL <= f[3] + CELL for f in fires):
                continue   # shut on purpose
            if min(abs(x - ex) + abs(y - ey) for ex, ey in ends) <= 1 or not (0 < x < cols and 0 < y < rows):
                continue
            if sum(free((x + i, y + j)) for i in (-1, 0) for j in (-1, 0)) < 2:
                problems.append(f"the road is blocked at vertex ({x}, {y})")
    # room to walk between things
    feet = []
    for n, spr, x, b in s.objects:
        f = foot(n, spr, x, b)
        if f and n not in TREES:
            feet.append((n, f))
    feet += [(n, (x - 5, y - 9, x + 5, y + 1)) for n, _, x, y in level.people]
    # a foe wanders up to WANDER px round its spot (src/map/objects.rs): keep that much room round it
    W = WANDER
    feet += [(n, (x - 5 - W, y - 9 - W, x + 5 + W, y + 1 + W)) for n, _, x, y in level.foes]
    buildings = set(DOORS) | {"teepee_blue", "teepee_red"}
    # a beaten boss's remains stand in its place (never both at once); people sat round a table sit close
    replaces = getattr(level, "replaces", {})
    together = getattr(level, "together", set())
    for i, (n, a) in enumerate(feet):
        for m, c in feet[i + 1:]:
            if replaces.get(n) == m or replaces.get(m) == n or (n in together and m in together):
                continue
            gap = max(c[0] - a[2], a[0] - c[2], c[1] - a[3], a[1] - c[3])
            need = 48 if n in buildings and m in buildings else getattr(s, "min_gap", 16)
            if gap < need:
                problems.append(f"{n} at {a[:2]} and {m} at {c[:2]} are {gap} px apart, need {need}")
    # everything can be reached
    start = (int(level.spawn[0]) // CELL, int(level.spawn[1] - 4) // CELL)
    if not free(start):
        problems.append(f"the hero starts on a blocked cell {start}")
    seen = reachable(grid, start)
    near = lambda x, y: {((x + dx) // CELL, (y + dy) // CELL) for dx in (-16, 0, 16) for dy in (-16, 0, 16)}
    targets = [(f"door of {n}", x, y + 8) for x, y, n in s.entrances()] + \
              [(f"exit to {to}", x, y) for x, y, to, _ in level.exits] + \
              [(n, x, y) for n, _, x, y in level.people + level.foes] + [(n, x, y) for n, x, y in level.things]
    for what, x, y in targets:
        if what in together or what == "alarm_light":  # a group round a table: reaching some of it will do; a light on a wall
            continue
        if not near(x, y) & seen:
            problems.append(f"{what} at ({x}, {y}) can't be reached")
    if together and not any(near(x, y) & seen for n, _, x, y in level.people if n in together):
        problems.append(f"nobody round the table ({', '.join(sorted(together))}) can be reached")
    return problems


# ---------------------------------------------------------------------------------------------- Hearthvale

TOWN_COLS, TOWN_ROWS = 60, 36
STREET = 18  # the main street's top vertex row


def hearthvale(burnt=False):
    """The town: a street west to east, the square at the crossroads with the mine road, homes and shops north of
    the street, the pond, the training yard, the paddock and the elder's camp south of it. `burnt`: the same town the morning after the purge (Hearthvale Burning): the same
    layout, ground and sprites charred, the cottages ruins, no cow, no flowers, fire and smoke, Dad lying by what was
    home; only the hall is whole and only the roads and the hall have doors."""
    s = Scene("ash_grass" if burnt else "grass", path="ash_path" if burnt else "dirt",
              cols=TOWN_COLS, rows=TOWN_ROWS, w=TOWN_COLS * CELL, h=TOWN_ROWS * CELL)
    s.min_gap = 16
    st = STREET
    s.routes = [([(0, st), (TOWN_COLS, st)], 2),        # the street: west to the Millrun, east to the fields
                ([(33, 0), (33, st)], 2),               # north to the old mine, through the square
                ([(8, 15), (8, st)], 1),                # home
                ([(18, 15), (18, st)], 1),              # the inn
                ([(42, 15), (42, st)], 1),              # Pip's house
                ([(49, 15), (49, st)], 1),              # the smithy
                ([(12, st + 1), (12, 24)], 1),          # down to the jetty
                ([(21, st + 1), (21, 23)], 1),          # the training yard
                ([(30, st + 1), (30, 22)], 3),          # the paddock gate
                ([(46, st + 1), (46, 24), (49, 24), (49, 32), (46, 32), (46, 31)], 1),  # the elder's camp, round to her lodge's door
                ([(17, st + 1), (17, TOWN_ROWS)], 2)]   # south, between the pond and the training yard: the Wyrmwood
    s.plazas = [(28, 14, 39, st + 1), (28, 13, 29, 14), (19, 23, 25, 27)]  # the square; the training yard
    pond = lambda x, y: ((x - 8) / 7.5) ** 2 + ((y - 30) / 4.6) ** 2 <= 1
    plaza = lambda x, y: any(a[0] <= x <= a[2] and a[1] <= y <= a[3] for a in s.plazas)
    s.areas = [("ash_path" if burnt else "dirt", plaza), ("dark_water" if burnt else "water", pond)]
    hv = (lambda n: "hearthvale/mayors_hall.png" if n == "mayors_hall" else  # whole: a clue
          f"burning/{'ruin_cottage' if n == 'cottage_blue' else n.replace('cottage', 'ruin_cottage')}.png") if burnt else \
        (lambda n: f"hearthvale/{n}.png")
    # north of the street: home, the inn, the hall on the square, Pip's house, the smithy
    for n, x, b in [("cottage_blue", 96, 240), ("inn", 248, 240), ("mayors_hall", 418, 208),
                    ("cottage_red", 638, 240), ("smithy", 752, 240)]:
        s.put(n, hv(n), x, b)
    for n, x, b in [("flowers", 64, 256), ("barrel", 176, 236), ("flowers", 216, 256), ("bush", 340, 236),
                    ("market_stall", 368, 276), ("crate", 832, 236), ("barrel", 862, 236)]:
        if not (burnt and n == "flowers"):  # the flower beds are ash
            s.put(n, hv(n), x, b)
    # the square
    for n, x, b in [("well", 464, 272), ("quest_board", 584, 260), ("lamp_post", 512, 232), ("lamp_post", 560, 232),
                    ("signpost", 568, 340)]:
        s.put(n, hv(n), x, b)
    s.put("warning_sign", hv("warning_sign"), 304, 536)  # by the south exit (Henry 2026-12-17)
    # south of the street: the jetty, the training yard, the paddock and its four-eyed cow
    s.put("wharf", hv("wharf"), 177, 486)  # tools/art/wharf.py (burnt: build.py `burnt`)
    s.decks = [(176, 384, 208, 480)]  # walkable over the water
    s.put("training_dummy", hv("training_dummy"), 340, 416)
    s.put("crate", hv("crate"), 308, 400)
    s.fence = {(x, 22) for x in range(27, 35) if x not in (30, 31)} | {(27, y) for y in range(23, 29)} | \
              {(34, y) for y in range(23, 29)} | {(x, 28) for x in range(28, 34)}
    s.gates = {(30, 22), (31, 22)}
    s.put("gate", "burning/gate.png" if burnt else "fields/gate.png", 480, 368)
    if not burnt:  # (burnt: the paddock is empty, the cow and the hay gone)
        s.put("cow", hv("cow"), 488, 428)
        s.put("hay_bale", "fields/hay_bale.png", 516, 404)
    # the elder's camp
    for n, x, b in [("teepee_blue", 588, 440), ("fire_pit", 672, 420), ("elders_lodge", 704, 496),
                    ("teepee_red", 816, 448), ("drying_rack", 840, 392)]:
        s.put(n, hv(n), x, b)
    if burnt:
        return _burning(s, hv, pond, st)
    people = [("pip", char("pip", "west"), 392, 404),
              ("farmer", char("farmer", "south"), 576, 384),
              ("guard", char("guard", "west"), 928, 244),
              ("pip_gate", char("pip", "east"), 896, 244),
              ("guard_north", char("guard", "south"), 576, 68)]
    things = [("quest_board", 600, 268), ("well", 480, 280), ("training_dummy", 352, 424),
              ("signpost", 576, 348), ("cow", 504, 436), ("market_stall", 384, 284), ("fire_pit", 680, 428),
              ("warning_sign", 316, 544)]
    exits = [(x + ex, b - ey, DOORS[n], n) for n, spr, x, b in s.objects if n in DOORS for ex, ey in ENTRANCES[n]]
    # the roads out of town: east to the Fields (open once Pip is with you); the others are closed for now, and
    # walking to their ends says why
    exits += ROADS
    _woods(s, people, pond)
    return Level(s, people, spawn=(128, 260), exits=exits, things=things)


ROADS = [(4, STREET * CELL + 8, "river", "west"), (TOWN_COLS * CELL - 4, STREET * CELL + 8, "fields", "east_road"),
         (33 * CELL + 8, 4, "mine_road", "north"), (18 * CELL, TOWN_ROWS * CELL - 4, "wyrmwood", "south")]


def _burning(s, hv, pond, st):
    """Hearthvale Burning, from `hearthvale(burnt=True)`: Dad lies by the ruin of home; fire on the roofs and in the
    camp, smoke over the town, a purge drone high over the square. The hall is whole (a clue on purpose: Gorrin is a
    Curator) and is the only building with a door; the roads out of town are the same, but shut."""
    for n, x, b in [("flames", 104, 249), ("flames", 130, 249), ("flames", 262, 251), ("flames", 292, 247), ("flames", 650, 245),
                    ("flames", 766, 254), ("flames", 722, 517), ("fire_small", 574, 470), ("fire_small", 880, 480), ("charred_beams", 78, 268),
                    ("charred_beams", 640, 372), ("fire_small", 232, 300)]:
        s.put(n, hv(n), x, b)
    for x, b in ((108, 172), (268, 182), (654, 178), (772, 186), (728, 448)):
        s.put("smoke", hv("smoke"), x, b)
    for n, x, b in (("fire_east", TOWN_COLS * CELL - 68, STREET * CELL + 36), ("fire_west", -4, STREET * CELL + 36),
                    ("fire_north", 33 * CELL - 28, 66)):   # the three roads out, shut
        s.put(n, hv("road_fire"), x, b)
    s.put("purge_drone", hv("purge_drone"), 540, 150)
    people = [("bram_last", "burning/bram_lying.png", 70, 240), ("bram_still", "burning/bram_still.png", 70, 240)]
    things = [("ruin_home", 128, 252), ("ruin_pips_house", 670, 252), ("inn", 288, 252), ("smithy", 784, 252),
              ("hall_front", 414, 222), ("elders_lodge", 736, 508), ("quest_board", 600, 268), ("well", 480, 280),
              ("training_dummy", 352, 424), ("signpost", 576, 348), ("market_stall", 384, 284),
              ("warning_sign", 316, 544)]
    exits = [(x + ex, b - ey, DOORS[n], n) for n, spr, x, b in s.objects if n == "mayors_hall" for ex, ey in ENTRANCES[n]]
    # the roads end at the fires (Henry 2026-12-17: you could walk over them): the spot before each says why
    ends = {"west": (84, STREET * CELL + 8), "east_road": (TOWN_COLS * CELL - 84, STREET * CELL + 8), "north": (33 * CELL + 8, 86)}
    exits += [(*ends.get(door, (x, y)), to, door) for x, y, to, door in ROADS]
    _woods(s, people, pond, burnt=True)
    level = Level(s, people, spawn=(18 * CELL, TOWN_ROWS * CELL - 24), exits=exits, things=things)
    level.together = {"bram_last", "bram_still"}
    return level


def _woods(s, people, pond, clear=(3, 8, 57, 33), seed=7, kinds=("oak_tree", "oak_tree", "pine_tree", "bush"), burnt=False, tries=4000, pad=0):
    """Trees thicken towards the map's edge; the town and its roads stay clear. `clear` is the rectangle of tiles
    kept free of trees, besides the roads' own margins; `pond(x, y)` is true on tiles to keep clear too."""
    rng = random.Random(seed)
    sprites = {"oak_tree": "oak_tree.png", "pine_tree": "woods/pine_tree.png", "bush": "hearthvale/bush.png",
               "wyrm_tree": "wyrmwood/wyrm_tree.png", "twisted_tree": "wyrmwood/twisted_tree.png",
               "eyes_bush": "wyrmwood/eyes_bush.png"}
    sprites |= {n: f"surface/{n}.png" for n in ("alien_rock", "alien_rock_tall", "crystal_plant", "crystal_plant_small", "frost_fern")}
    if burnt:  # Hearthvale Burning: the same trees, charred
        sprites = {"oak_tree": "burning/oak_tree.png", "pine_tree": "burning/pine_tree.png", "bush": "burning/bush.png"}
    clear = [clear]
    road = {v for r, w in s.routes for v in route_vertices(r, w)}
    road |= {(x, y) for a in s.plazas for x in range(a[0], a[2] + 1) for y in range(a[1], a[3] + 1)}
    road |= s.fence | s.gates
    taken = [(x, b - (o.height if pad else min(o.height, 12)), x + o.width, b) for _, o, x, b in s.objects]
    taken += [(x - 12, y - 12, x + 12, y + 4) for _, _, x, y in people]
    low = [(x, b - o.height, x + o.width, b) for n, o, x, b in s.objects if o.height <= 24 or n.startswith("mushroom_ring")]
    for _ in range(tries):
        n = rng.choice(kinds)
        spr = T(sprites[n])
        x, b = rng.randrange(-8, s.w - spr.width + 8), rng.randrange(spr.height // 2, s.h + 12)
        tx, ty = (x + spr.width // 2) // CELL, b // CELL
        gap = max(clear[0][0] - tx, tx - clear[0][2], clear[0][1] - ty, ty - clear[0][3], 0)
        if rng.random() > min(gap / 5, 1) * 0.85 + 0.03:
            continue
        cells = {((x + dx) // 16 + i, (b + dy) // 16 + j) for dx in (0, spr.width) for dy in (-24, 0)
                 for i in (-1, 0, 1) for j in (0, 1)}
        if cells & road or any(pond(*c) for c in cells):
            continue
        box = (x - 4 - pad, b - (spr.height if pad else min(spr.height, 12)) - 4 - pad, x + spr.width + 4 + pad, b + 4 + pad)
        if any(box[0] < t[2] and t[0] < box[2] and box[1] < t[3] and t[1] < box[3] for t in taken):
            continue
        # nothing small is half hidden by a tree in front of it, as if it sat in the branches
        if any(x < t[2] and t[0] < x + spr.width and b - spr.height < t[3] and t[1] < b for t in low):
            continue
        s.put(n, sprites[n], x, b)
        if spr.height <= 24:
            low.append((x, b - spr.height, x + spr.width, b))
        taken.append((x, b - (spr.height if pad else min(spr.height, 12)), x + spr.width, b))


# ---------------------------------------------------------------------------------------------- the Fields

FIELDS_COLS, FIELDS_ROWS = 60, 36
ROAD = 18  # the road's top vertex row: the same row as the town's street, so the two meet


def crops_at(x, y):
    return 3 <= x <= 22 and 22 <= y <= 32


def pasture_at(x, y):
    return 36 <= x <= 50 and 22 <= y <= 30


def fields():
    """Hearthvale Fields: the road from town east to Boarback Woods; the barn, the vet's cottage and a meadow north
    of it; the crop field with its scarecrow and the fenced pasture with the herd south of it."""
    s = Scene("grass", cols=FIELDS_COLS, rows=FIELDS_ROWS, w=FIELDS_COLS * CELL, h=FIELDS_ROWS * CELL)
    s.min_gap = 16
    r = ROAD
    s.routes = [([(0, r), (FIELDS_COLS, r)], 2),   # the road: west to Hearthvale, east to Boarback Woods
                ([(16, 15), (16, r)], 2),           # the barn's doors
                ([(44, 15), (44, r)], 1),           # the vet's cottage
                ([(42, r + 1), (42, 22)], 3)]       # the pasture gate
    s.areas = [("crops", crops_at)]
    s.plazas = []
    s.put("barn", "fields/barn.png", 224, 240)
    s.put("vet_cottage", "fields/vet_cottage.png", 674, 240)
    for x, b in [(176, 236), (400, 236), (360, 168)]:
        s.put("hay_bale", "fields/hay_bale.png", x, b)
    s.put("signpost", "hearthvale/signpost.png", 56, 264)
    # the crop field: wheat among the crops (the scarecrow is a foe, put there by the story)
    for x, b in [(x, b) for b in (388, 424, 460, 496) for x in range(48, 300, 40) if not 140 < x < 240 or b > 480]:
        s.put("wheat", "fields/wheat.png", x, b)
    # the pasture and its herd
    s.fence = {(x, 22) for x in range(36, 51) if x not in (42, 43)} | {(36, y) for y in range(23, 31)} | \
              {(50, y) for y in range(23, 31)} | {(x, 30) for x in range(37, 50)}
    s.gates = {(42, 22), (43, 22)}
    s.put("gate", "fields/gate.png", 672, 368)
    for x, b in [(600, 420), (712, 444), (760, 404), (640, 470)]:
        s.put("cow", "hearthvale/cow.png", x, b)
    people = [("vet", "fields/characters/vet_south.png", 768, 236),
              ("whiskers", "fields/whiskers.png", 648, 244),
              ("sage_1", "fields/sage.png", 120, 150),
              ("sage_2", "fields/sage.png", 440, 120),
              ("sage_3", "fields/sage.png", 832, 452)]
    things = [("signpost", 64, 272), ("barn", 264, 236), ("cow", 616, 428), ("vet_cottage", 704, 244),
              ("hay_bale", 376, 172)]
    exits = [(4, r * CELL + 8, "hearthvale", "east_road"), (FIELDS_COLS * CELL - 4, r * CELL + 8, "woods", "woods")]
    crow, rat = "fields/crow.png", "fields/field_rat.png"
    foes = [("crows_road", crow, 480, 356), ("rats_meadow", rat, 488, 160), ("crows_crops", crow, 352, 432),
            ("pasture", rat, 880, 404), ("scarecrow", "fields/scarecrow.png", 192, 440)]
    keep = lambda x, y: crops_at(x, y) or pasture_at(x, y)
    _woods(s, people + foes, keep, clear=(3, 5, 57, 33), seed=11)
    return Level(s, people, spawn=(40, 300), exits=exits, things=things, foes=foes)


# ---------------------------------------------------------------------------------------------- Boarback Woods

WOODS_COLS, WOODS_ROWS = 60, 36
# the clearings the boars root about in (tiles, inclusive): kept free of trees, each touching the path
CLEARINGS = {"boars_west": (3, 21, 12, 28), "boars_camp": (27, 6, 33, 12), "boars_hollow": (37, 23, 47, 31),
             "boars_ridge": (51, 11, 57, 18), "den": (42, 2, 53, 8)}
CAMP = (17, 8, 25, 12)


def in_clearing(x, y):
    return any(a[0] <= x <= a[2] and a[1] <= y <= a[3] for a in list(CLEARINGS.values()) + [CAMP])


def woods():
    """Boarback Woods: a path from the Fields winding east to the Millrun; Rook's camp north of it; four clearings
    with a herd of boars each; a branch north-east to the Boar Chief's den. Trees everywhere else."""
    s = Scene("forest", cols=WOODS_COLS, rows=WOODS_ROWS, w=WOODS_COLS * CELL, h=WOODS_ROWS * CELL)
    s.min_gap = 16
    r = ROAD
    s.routes = [([(0, r), (15, r), (15, 14), (35, 14), (35, 20), (WOODS_COLS, 20)], 2),  # the path, west to east
                ([(21, 14), (21, 12)], 2),                                             # into the camp
                ([(35, 14), (47, 14), (47, 8)], 2)]                                    # the branch to the den
    s.plazas = [CAMP, CLEARINGS["den"]]
    camp = lambda x, y: CAMP[0] <= x <= CAMP[2] and CAMP[1] <= y <= CAMP[3]
    s.areas = [("dirt", camp)]
    hv = lambda n: f"hearthvale/{n}.png"
    s.put("teepee_red", hv("teepee_red"), 276, 172)
    s.put("fire_pit", hv("fire_pit"), 352, 194)
    s.put("drying_rack", hv("drying_rack"), 390, 168)
    wd = lambda n: f"woods/{n}.png"
    for n, x, b in [("log", 176, 440), ("mushrooms", 96, 456), ("stump", 200, 372), ("fern", 64, 380),
                    ("stump", 520, 120), ("fern", 456, 196), ("log", 640, 470), ("mushrooms", 712, 500),
                    ("fern", 600, 392), ("log", 560, 40), ("stump", 856, 96), ("log", 870, 140), ("fern", 664, 72),
                    ("mushrooms", 900, 260), ("fern", 812, 176),
                    ("log", 672, 132), ("log", 880, 40), ("stump", 900, 108)]:
        s.put(n, wd(n), x, b)
    s.put("den", wd("den"), 694, 84)
    s.put("straw_bed", wd("straw_bed"), 778, 80)
    # the Boar Chief, once beaten, stays lying in its den (the story says it lies down there): a person, so it can
    # be looked at, shown only after the fight
    people = [("rook", "woods/characters/rook_south.png", 362, 152), ("boar_chief_down", "woods/boar_lying.png", 808, 74)]
    things = [("teepee", 306, 176), ("drying_rack", 402, 172), ("fire_pit", 360, 200), ("den", 724, 92),
              ("log", 196, 444)]
    exits = [(4, r * CELL + 8, "fields", "woods"), (WOODS_COLS * CELL - 4, 20 * CELL + 8, "river", "river")]
    boar = "woods/boar.png"
    foes = [("boars_west", boar, 128, 392), ("boars_camp", boar, 480, 152), ("boars_hollow", boar, 672, 432),
            ("boars_ridge", boar, 864, 240), ("boar_chief", "woods/boar_chief.png", 808, 72)]
    _woods(s, people + foes, in_clearing, clear=(30, 18, 30, 18), seed=23)
    level = Level(s, people, spawn=(40, r * CELL + 8), exits=exits, things=things, foes=foes)
    level.replaces = {"boar_chief_down": "boar_chief"}
    return level


# ---------------------------------------------------------------------------------------------- the Millrun

RIVER_COLS, RIVER_ROWS = 60, 36
BRIDGE = 18  # the bridge's road row: the town's street row, since the road east of it runs on to the town's west gate
MILLRUN = (30, 32)  # the river's vertex columns, north to south across the whole map


def millrun_at(x, y):
    """Water (vertex coordinates): the Millrun, the shallows it spreads into south of the mill, and the pond on the
    far bank with its jetty."""
    return MILLRUN[0] <= x <= MILLRUN[1] or ((x - 22) / 7.5) ** 2 + ((y - 30.5) / 3.6) ** 2 <= 1 or \
        ((x - 46) / 6.5) ** 2 + ((y - 28.5) / 3.6) ** 2 <= 1


def river():
    """Millrun River: the path from Boarback Woods comes in on the west bank by the mill; the bridge (where Old
    Snapper sits) crosses to the east bank, where the road runs on east to Hearthvale's west gate, and a short
    path goes down to a jetty on the pond. Crabs and eels on the west bank, eels by the pond."""
    s = Scene("grass", cols=RIVER_COLS, rows=RIVER_ROWS, w=RIVER_COLS * CELL, h=RIVER_ROWS * CELL)
    s.min_gap = 16
    r = BRIDGE
    w0, w1 = MILLRUN
    s.routes = [([(0, 20), (10, 20), (10, r), (w0 - 2, r)], 2),   # the path from the woods to the bridge
                ([(w1 + 2, r), (RIVER_COLS, r)], 2),              # over the bridge, east to Hearthvale
                ([(w0 - 2, r - 2), (w0 - 2, r)], 1),              # the mill door
                ([(46, r + 1), (46, 23)], 1)]                     # down to the jetty
    s.plazas = []
    s.areas = [("water", millrun_at)]
    s.stream = (w0 * CELL + 6, w1 * CELL - 6)  # the channel's open water, where it flows once Snapper is gone
    # the mill: walls on the west bank, its wheel in the river (scenes.BASES); the bridge spans the river
    mill_x, mill_b = (w0 - 4) * CELL, (r - 2) * CELL + 5
    s.put("mill", "river/mill.png", mill_x, mill_b)
    bx = (w0 - 2) * CELL
    s.put("bridge", "river/bridge.png", bx, r * CELL + 25)
    s.decks = [(bx, r * CELL, bx + 96, (r + 1) * CELL)]  # one cell deep, so nobody slips past Old Snapper
    s.put("jetty", "river/jetty.png", 46 * CELL - 16, 23 * CELL + 30)  # its land end at the path, 4 px out
    s.put("rowboat", "river/rowboat.png", 768, 440)
    for x, b in ((488, 120), (490, 64), (488, 440), (296, 520), (704, 472), (496, 552), (376, 496)):
        s.put("lily_pads", "river/lily_pads.png", x, b)
    for x, b in ((440, 176), (432, 440), (560, 224), (560, 520), (232, 432), (640, 424), (824, 424), (264, 552)):
        s.put("reeds", "river/reeds.png", x, b)
    s.put("signpost", "hearthvale/signpost.png", 184, 272)
    for x, b in ((232, 168), (264, 200), (664, 232), (712, 264), (360, 88), (808, 120)):
        s.put("flowers", "hearthvale/flowers.png", x, b)
    things = [("signpost", 192, 280), ("wheel", 476, 276), ("bridge", 528, 296), ("rowboat", 760, 396),
              ("reeds", 440, 184)]
    exits = [(4, 20 * CELL + 8, "woods", "river"), (RIVER_COLS * CELL - 4, r * CELL + 8, "hearthvale", "west")]
    exits += [(mill_x + ex, mill_b - ey, "mill", "mill") for ex, ey in ENTRANCES["mill"]]
    crab, eel = "river/river_crab.png", "river/eel.png"
    foes = [("crabs_bank", crab, 392, 408), ("eels_reeds", eel, 408, 136), ("crabs_shallows", crab, 216, 392),
            ("eels_pond", eel, 600, 456), ("snapper", "river/old_snapper.png", 488, 298)]
    wet = lambda x, y: any(millrun_at(x + i, y + j) for i in (-1, 0, 1, 2) for j in (-1, 0, 1, 2))
    _woods(s, foes, wet, clear=(7, 9, 53, 32), seed=31)
    return Level(s, [], spawn=(40, 20 * CELL + 8), exits=exits, things=things, foes=foes)


# ---------------------------------------------------------------------------------------------- the Old Mine

ROAD_COLS, ROAD_ROWS = 40, 24
MINE_COLS, MINE_ROWS = 44, 30
DEEP_COLS, DEEP_ROWS = 36, 24


def lanterns(s, spots):
    for x, b in spots:
        s.put("lantern", "mine/lantern.png", x, b)


def mine_road():
    """The end of the north road: it comes up from Hearthvale's square (the south edge) to the tunnel at the foot of
    a rocky hill. Old Cobb waits by the mouth; slimes ooze about by the old cart."""
    s = Scene("grass", cols=ROAD_COLS, rows=ROAD_ROWS, w=ROAD_COLS * CELL, h=ROAD_ROWS * CELL)
    s.min_gap = 16
    s.solid = {"hill"}  # the hill is a cliff: nobody walks on it
    s.routes = [([(20, ROAD_ROWS), (20, 9)], 2)]
    s.plazas = []
    hill = lambda x, y: y <= 4 or (15 <= x <= 26 and y <= 7) or (x <= 6 and y <= 8) or (x >= 33 and y <= 7) or \
        (7 <= x <= 14 and y <= 5) or (27 <= x <= 32 and y <= 5)
    s.areas = [("hill", hill)]
    s.put("mine_entrance", "mine/mine_entrance.png", 296, 144)
    lanterns(s, [(270, 150), (372, 150)])
    s.put("mine_cart", "mine/mine_cart.png", 452, 236)
    s.put("ore_rock", "mine/ore_rock.png", 176, 168)
    for x, b in ((236, 190), (440, 168), (520, 300)):
        s.put("rubble", "mine/rubble.png", x, b)
    for x, b in ((120, 230), (560, 200), (96, 330), (480, 344), (248, 300)):
        s.put("rock", "objects/rock.png", x, b + 2)  # the sprite has 2 px clear under it
    s.put("signpost", "hearthvale/signpost.png", 288, 336)
    people = [("cobb", "mine/characters/cobb_south.png", 392, 196)]
    things = [("signpost", 296, 344), ("mine_cart", 468, 236), ("ore_rock", 192, 168)]
    exits = [(20 * CELL + 16, ROAD_ROWS * CELL - 4, "hearthvale", "north"), (296 + 32, 144, "mine", "mine_mouth")]
    foes = [("slimes_road", "mine/slime.png", 176, 276)]
    keep = lambda x, y: hill(x, y) and (13 <= x <= 28) or (13 <= x <= 28 and y <= 11)
    _woods(s, people + foes, keep, clear=(5, 7, 35, 22), seed=41, kinds=("pine_tree",))
    return Level(s, people, spawn=(336, ROAD_ROWS * CELL - 24), exits=exits, things=things, foes=foes)


def mine_floor_at(x, y):
    """The Old Mine's tunnels (vertex coordinates): in from the south to the great hall, the west gallery, the east
    gallery, and up the north passage to the old shaft."""
    return (20 <= x <= 24 and y >= 21) or (12 <= x <= 32 and 14 <= y <= 22) or \
        (6 <= x <= 12 and 16 <= y <= 20) or (3 <= x <= 10 and 7 <= y <= 20) or \
        (32 <= x <= 36 and 15 <= y <= 19) or (34 <= x <= 41 and 6 <= y <= 19) or \
        (20 <= x <= 24 and 6 <= y <= 14) or (16 <= x <= 28 and 2 <= y <= 7)


def mine():
    """The Old Mine: the tunnel in from the road, the great hall with its rails and cart, bats in the west gallery
    (where Cobb dropped his pick), slimes and the strange scrap in the east gallery, and the fallen-in shaft at the
    north end that leads down to the deep mine. Dark but for the lanterns."""
    s = Scene("rock", cols=MINE_COLS, rows=MINE_ROWS, w=MINE_COLS * CELL, h=MINE_ROWS * CELL)
    s.min_gap = 16
    s.routes, s.plazas = [], []
    s.areas = [("mine_floor", mine_floor_at)]
    s.rails = {(22, y) for y in range(5, MINE_ROWS)} | {(x, 17) for x in range(14, 22)}
    s.dark = True
    s.put("shaft", "mine/shaft.png", 336, 80)
    for x, b in ((300, 76), (380, 66), (404, 100), (282, 104)):
        s.put("rubble", "mine/rubble.png", x, b)
    s.put("mine_cart", "mine/mine_cart.png", 212, 292)
    for x, b in ((610, 128), (600, 200)):
        s.put("ore_rock", "mine/ore_rock.png", x, b)
    s.put("scrap", "mine/scrap.png", 552, 200)
    s.put("crate", "hearthvale/crate.png", 72, 150)
    s.put("barrel", "hearthvale/barrel.png", 132, 136)
    lanterns(s, [(366, 400), (232, 252), (456, 252), (104, 140), (560, 120), (272, 56), (424, 56)])
    s.put("lantern", "mine/lantern_notice.png", 322, 400)
    people = [("pick", "mine/pick.png", 100, 176), ("rockfall", "mine/rockfall.png", 350, 82)]   # until you have dug down
    things = [("notice", 328, 404), ("mine_cart", 228, 292), ("scrap", 560, 204), ("ore_rock", 626, 132),
              ("crate", 80, 154)]
    exits = [(22 * CELL, MINE_ROWS * CELL - 4, "mine_road", "mine_mouth"), (352, 64, "mine_deep", "shaft")]
    foes = [("bats_west", "mine/bat.png", 120, 264), ("slimes_east", "mine/slime.png", 616, 248)]
    level = Level(s, people, spawn=(352, MINE_ROWS * CELL - 24), exits=exits, things=things, foes=foes)
    level.staged = {"rockfall"}   # over the shaft on purpose
    return level


def deep_floor_at(x, y):
    return (3 <= x <= 10 and 2 <= y <= 8) or (10 <= x <= 26 and 4 <= y <= 8) or (21 <= x <= 25 and 8 <= y <= 13) or \
        (12 <= x <= 33 and 12 <= y <= 21)


def mine_deep():
    """The deep mine, at the foot of the shaft: an old miners' camp by the ladder (rest here), bats and a slime in
    the long tunnel east, and the great chamber where the rust golem clanks in front of a wall that isn't rock."""
    s = Scene("rock", cols=DEEP_COLS, rows=DEEP_ROWS, w=DEEP_COLS * CELL, h=DEEP_ROWS * CELL)
    s.min_gap = 16
    s.routes, s.plazas = [], []
    s.areas = [("mine_floor", deep_floor_at)]
    s.rails = {(x, 17) for x in range(14, 30)}
    s.dark = True
    s.put("ladder", "mine/ladder.png", 80, 56)
    s.put("bedroll", "mine/bedroll.png", 112, 124)
    s.put("crate", "hearthvale/crate.png", 60, 130)
    s.put("dome_wall", "mine/dome_wall.png", 432, 196)
    s.put("mine_cart", "mine/mine_cart.png", 236, 296)
    for x, b in ((400, 300), (356, 220), (508, 316)):
        s.put("rubble", "mine/rubble.png", x, b)
    lanterns(s, [(152, 100), (232, 72), (384, 72), (240, 216), (400, 216)])
    people = [("drone", "mine/drone_wreck.png", 448, 272)]  # the golem, beaten, kneels where it stood
    things = [("bedroll", 136, 112), ("dome_wall", 464, 200)]  # the ladder is the door up: no look spot on it
    exits = [(88, 60, "mine", "shaft")]
    foes = [("bats_deep", "mine/bat.png", 280, 104), ("golem", "mine/rust_golem.png", 448, 272)]
    level = Level(s, people, spawn=(88, 80), exits=exits, things=things, foes=foes)
    level.replaces = {"drone": "golem"}
    return level


# ---------------------------------------------------------------------------------------------- the Wyrmwood

WYRM_COLS, WYRM_ROWS = 60, 40
CIRCLE = (47, 15, 55, 26)  # the stone circle's clearing, in vertex coordinates (the trail's end)


def wyrm_bog_at(x, y):
    """Still violet bog (vertex coordinates): north-east of the first bend, south-west, and the big one in the
    south-east. Nothing walks in it."""
    return ((x - 32) / 6.5) ** 2 + ((y - 6) / 4) ** 2 <= 1 or ((x - 10) / 7) ** 2 + ((y - 34.5) / 4) ** 2 <= 1 or \
        ((x - 54) / 7) ** 2 + ((y - 33) / 5) ** 2 <= 1


def wyrm_rot_at(x, y):
    """Purple rot patches (walkable)."""
    return ((x - 1) / 5.5) ** 2 + ((y - 7) / 5.5) ** 2 <= 1 or ((x - 31) / 5) ** 2 + ((y - 19) / 2.6) ** 2 <= 1 or \
        ((x - 45) / 3.5) ** 2 + ((y - 6) / 3.5) ** 2 <= 1 or ((x - 23.5) / 3) ** 2 + ((y - 30.5) / 3) ** 2 <= 1


def wyrm_circle_at(x, y):
    return CIRCLE[0] <= x <= CIRCLE[2] and CIRCLE[1] <= y <= CIRCLE[3]


def wyrmwood():
    """The Wyrmwood: the trail in from Hearthvale (north edge) winds south and east through the forest, past bog and
    rot, to a ring of standing stones where the Thorn Warden waits. Beyond the circle the trail runs into a tangle of
    roots (thorns the Warden grew, shut until it falls; then the way on east to the Iron Door). Wisps and rot wolves haunt the trail; a thorn beast sits in a
    hollow; a mushroom ring is a place to rest."""
    s = Scene("wyrm_floor", path="trail", cols=WYRM_COLS, rows=WYRM_ROWS, w=WYRM_COLS * CELL, h=WYRM_ROWS * CELL)
    s.min_gap = 16
    s.routes = [([(8, 0), (8, 7), (22, 7), (22, 15), (12, 15), (12, 24), (30, 24), (30, 31), (44, 31), (44, 20),
                  (48, 20)], 2), ([(55, 20), (60, 20)], 2)]
    s.plazas = [CIRCLE]
    s.areas = [("rot", wyrm_rot_at), ("bog", wyrm_bog_at), ("trail", wyrm_circle_at)]
    wy = lambda n: f"wyrmwood/{n}.png"
    # the edge: a warning, glowing mushrooms
    s.put("signpost", wy("turn_back"), 180, 76)
    # the tree with the letter cut in it, at the trail's second bend
    s.put("carved_tree", wy("carved_tree"), 408, 176)
    # two rings of glowing mushrooms: places to rest (west on the trail, and east before the stone circle)
    s.put("mushroom_ring", wy("mushroom_ring"), 258, 476)
    s.put("mushroom_ring_east", wy("mushroom_ring"), 606, 388)
    for n, x, b in (("eyes_bush", 232, 150), ("eyes_bush", 464, 372), ("eyes_bush", 620, 560), ("roots", 108, 300),
                    ("thorns", 420, 432), ("thorns", 140, 420), ("glow_mushrooms", 200, 110),
                    ("glow_mushrooms", 560, 470), ("glow_mushrooms", 490, 262), ("roots", 590, 214)):
        s.put(n, wy(n), x, b)
    # the stone circle round the Warden, and the tangle of roots where the trail ends
    for x, b in ((770, 292), (816, 276), (862, 292), (770, 392), (816, 404), (862, 392)):
        s.put("standing_stone", wy("standing_stone"), x, b)
    # past the stones the trail runs on east between two knots of thorns the Warden grew (the way on, shut by them
    # until it falls; the Iron Door's area is through it)
    s.put("thorns", wy("thorns"), 900, 290)
    s.put("thorns", wy("thorns"), 900, 374)
    people = [("thorn_wall", wy("thorn_wall"), 936, 352)]   # across the trail until the Warden falls
    things = [("signpost", 176, 100), ("carved_tree", 396, 190), ("mushroom_ring", 292, 456), ("mushroom_ring_east", 640, 368),
              ("stone_circle", 790, 346), ("tangle", 900, 330)]
    exits = [(9 * CELL, 4, "hearthvale", "south"), (WYRM_COLS * CELL - 4, 20 * CELL, "irondoor", "tangle")]
    wisp, wolf, thorn = wy("wisp"), wy("rot_wolf"), wy("thorn_beast")
    foes = [("wisps_edge", wisp, 180, 200), ("wolves_trail", wolf, 270, 330), ("thorns_hollow", thorn, 570, 420),
            ("wolves_bog", wolf, 700, 590), ("warden", thorn, 816, 340)]
    wet = lambda x, y: any(wyrm_bog_at(x + i, y + j) or wyrm_rot_at(x + i, y + j) or wyrm_circle_at(x + i, y + j)
                           for i in (-1, 0, 1, 2) for j in (-1, 0, 1, 2))
    _woods(s, foes, wet, clear=(24, 12, 36, 26), seed=61, kinds=("wyrm_tree", "twisted_tree", "twisted_tree", "eyes_bush"))
    level = Level(s, people, spawn=(9 * CELL, 44), exits=exits, things=things, foes=foes)
    level.staged = {"thorn_wall"}   # across the trail on purpose
    return level


# ---------------------------------------------------------------------------------------------- the Iron Door

DOOR_COLS, DOOR_ROWS = 40, 28


def irondoor_hill_at(x, y):
    """The cliff the door is set in (vertex coordinates): the whole north edge, a step higher round the door."""
    return y <= 6 or (13 <= x <= 25 and y <= 7)


def irondoor():
    """The Iron Door: the trail from the Wyrmwood (west edge) comes into a night clearing and runs north to a grey
    door set in a cliff, its lights blinking teal. A bush at the clearing's east side is big enough to hide behind. At
    night only the door's lights and the glowing mushrooms along the trail light anything (the dark sheet, as in the
    mine); Curators come out of the door, and stand where the trail meets it, in a scene."""
    s = Scene("wyrm_floor", path="trail", cols=DOOR_COLS, rows=DOOR_ROWS, w=DOOR_COLS * CELL, h=DOOR_ROWS * CELL)
    s.min_gap = 16
    s.solid = {"hill"}
    s.routes = [([(0, 21), (20, 21), (20, 9)], 2)]
    s.plazas = []
    s.areas = [("hill", irondoor_hill_at)]
    s.dark = True
    s.put("iron_door", "irondoor/iron_door.png", 298, 144)
    s.put("hiding_bush", "irondoor/hiding_bush.png", 392, 250)
    s.put("scanner", "irondoor/scanner.png", 384, 148)   # the post by the door, with the plate a hand fits
    for x, b in ((128, 372), (258, 388), (452, 372), (456, 266)):
        s.put("glow_mushrooms", "wyrmwood/glow_mushrooms.png", x, b)
    s.put("standing_stone", "wyrmwood/standing_stone.png", 120, 230)
    s.put("thorns", "wyrmwood/thorns.png", 168, 270)
    s.put("roots", "wyrmwood/roots.png", 470, 300)
    # the door's lights (the sprite's teal ones), the mushrooms by the trail
    s.lights = [(328, 108), (328, 156), (236, 330), (366, 342), (466, 330), (136, 350), (462, 250), (392, 134)]
    people = [("curator", "irondoor/characters/curator_south.png", 328, 184),
              ("guard_1", "irondoor/characters/curator_guard_south-east.png", 296, 174),
              ("guard_2", "irondoor/characters/curator_guard_south-west.png", 360, 174)]
    # after the purge: the Curator left to lock up stands by the door (a foe), lies there once beaten; the door
    # stands open once his hand has been to the post's plate (an overlay of the door's middle, drawn open)
    people += [("straggler_down", "irondoor/straggler_down.png", 386, 176), ("door_open", "irondoor/iron_door_open.png", 330, 146)]
    foes = [("straggler", "irondoor/curator_foe.png", 364, 196)]
    things = [("iron_door", 328, 176), ("hiding_bush", 398, 246), ("scanner", 392, 164)]
    exits = [(4, 21 * CELL, "wyrmwood", "tangle"), (328, 158, "corridor", "grey_door")]
    wet = lambda x, y: irondoor_hill_at(x, y)
    _woods(s, people + foes, wet, clear=(0, 8, 28, 24), seed=71, kinds=("wyrm_tree", "twisted_tree", "twisted_tree", "eyes_bush"))
    level = Level(s, people, spawn=(36, 21 * CELL), exits=exits, things=things, foes=foes)
    level.staged = {n for n, *_ in people} | {"straggler"}
    # the Curators of the scene at the bush and the one left at the door never stand there together; what is left
    # of the one left at the door lies where he stood; the open door is drawn over the shut one
    level.together = {"curator", "guard_1", "guard_2", "straggler", "straggler_down"}
    level.replaces = {"door_open": "iron_door"}
    level.arrivals = {"grey_door": (346, 178)}   # (the spot below the door is where the Curators stand in the scene)
    return level


def corridor():
    """The Long Corridor: one white hall running east to a sealed door, nothing in it. Three paler squares in the
    floor are where a flash of the hero's birth comes back (the story shows each as a full-screen cut-in)."""
    cols, rows = 60, 13
    W = cols * CELL
    s = Scene("lab_top", cols=cols, rows=rows, w=W, h=rows * CELL)
    s.min_gap = 16
    s.routes, s.plazas = [], []
    s.areas = [("lab_floor", lambda x, y: 6 <= y <= 11)]
    s.walls = [(0, 0, W, 112)]   # the wall's face stands over the floor's first rows: nobody walks behind it
    for x in range(0, W, 16):
        if not W - 48 <= x < W - 16:
            s.put("wall_face", "objects/lab_face.png", x, 112)
    s.put("sealed_door", "corridor/sealed_door.png", W - 48, 112)
    for i, cx in enumerate((232, 472, 712), 1):
        s.put("floor_plate", "corridor/floor_plate.png", cx - 16, 152)
    things = [(f"plate_{i}", cx, 148) for i, cx in enumerate((232, 472, 712), 1)] + [("sealed_door", W - 52, 132)]
    # the sealed door opens on the dark once the three squares have been walked (the ring is beyond it): its open
    # drawing is laid over the shut one, shown by the story; the way through is the exit at the foot of the door
    people = [("sealed_door_open", "corridor/sealed_door_open.png", W - 32, 112)]
    level = Level(s, people, spawn=(40, 144), exits=[(4, 144, "irondoor", "grey_door"), (W - 28, 150, "ring", "ring_door")], things=things)
    level.staged = {"sealed_door_open"}
    level.replaces = {"sealed_door_open": "sealed_door"}
    level.arrivals = {"ring_door": (W - 52, 150)}
    return level


# ---------------------------------------------------------------------------------------------- the Observation Ring

RING_COLS, RING_ROWS = 56, 18
RING_WINDOW = (3, 53)   # the window's cells (x), and from row 12 down


def ring():
    """The Observation Ring: a long dark walkway, a wall of consoles and too-tidy planters on one side and on the
    other a window set in the floor, with the whole dome below. Drones patrol it; at the east end a hatch in the
    floor leads down. The ring's door is at the west end (the corridor's sealed door)."""
    cols, rows = RING_COLS, RING_ROWS
    W, H = cols * CELL, rows * CELL
    s = Scene("ring_top", cols=cols, rows=rows, w=W, h=H)
    s.min_gap = 16
    s.routes, s.plazas = [], []
    x0, x1 = RING_WINDOW
    s.areas = [("ring_floor", lambda x, y: y >= 6), ("ring_top", lambda x, y: x0 <= x <= x1 and y >= 12)]
    s.walls = [(0, 0, W, 112)]
    for x in range(0, W, 16):
        s.put("wall_face", "objects/ring_face.png", x, 112)
    # the window: the dome under glass (flat: drawn into the floor, blocked by the window's cells)
    s.put("dome_view", "ring/dome.png", x0 * CELL, H)
    # the wall: consoles and planters along it
    for x in (120, 380, 640):
        s.put("console", "ring/console.png", x, 134)
    for x in (56, 256, 520, 760):
        s.put("planter", "ring/planter.png", x, 134)
    for x in (190, 450):
        s.put("bench", "ring/bench.png", x, 184)
    s.put("viewer", "ring/viewer.png", 580, 186)
    s.put("hatch", "ring/hatch.png", W - 64, 168)
    things = [("console_1", 136, 152), ("console_2", 396, 152), ("console_3", 656, 152), ("window", 448, 188),
              ("viewer", 596, 180), ("planter", 72, 152), ("hatch", W - 48, 142)]
    # drones patrol the walkway (fights), and the sentry drops from the ceiling at the hatch when the alarm goes
    drone = "ring/security_drone.png"
    foes = [("drones_west", drone, 330, 172), ("drones_east", drone, 700, 172), ("sentry", drone, W - 110, 172)]
    people = [("sentry_down", "ring/sentry_down.png", W - 110, 172), ("hatch_open", "ring/hatch_open.png", W - 48, 168),
              ("alarm_light", "ring/alarm_light.png", W // 2, 87)]   # the light along the wall, red while the alarm is on
    # the hatch is the way down once it is open (to the Undercroft): its look spot sits above it, off the door
    level = Level(s, people, spawn=(40, 150), exits=[(4, 150, "corridor", "ring_door"), (W - 48, 162, "undercroft", "under_hatch")],
                  things=things, foes=foes)
    level.arrivals = {"under_hatch": (W - 84, 148)}
    level.staged = {"sentry_down", "hatch_open", "alarm_light"}
    level.replaces = {"sentry_down": "sentry", "hatch_open": "hatch"}
    level.together = {"sentry", "sentry_down"}
    return level


# ---------------------------------------------------------------------------------------------- the Undercroft

UNDER_COLS, UNDER_ROWS = 40, 24
UNDER_MOUTH = (416, 496)   # the north tunnel's walls (x), and its end (y)
UNDER_WALL = 144


def undercroft():
    """The Undercroft: the Discards' camp in a wide maintenance tunnel under the ring. Teepees made of sheet metal,
    a trader's stall, an oil-drum fire, hay and the four-eyed cows, lit by warm bulbs on poles and by nothing else.
    A side tunnel runs north to the hatch down to the Vats. The ladder up to the ring is at the west end."""
    cols, rows = UNDER_COLS, UNDER_ROWS
    W, H = cols * CELL, rows * CELL
    s = Scene("under_top", cols=cols, rows=rows, w=W, h=H)
    s.min_gap = 16
    s.routes, s.plazas = [], []
    m0, m1 = UNDER_MOUTH
    s.areas = [("under_floor", lambda x, y: y >= UNDER_WALL // CELL or (m0 // CELL <= x <= m1 // CELL and 2 <= y))]
    s.walls = [(0, 0, m0, UNDER_WALL), (m1, 0, W, UNDER_WALL), (m0, 0, m1, 32)]
    for x in range(0, W, 16):
        if not m0 <= x < m1:
            s.put("wall_face", "objects/under_face.png", x, UNDER_WALL)
    for x in (24, 168, 328, 520, 600):
        s.put("pipe_valve", "undercroft/pipe_valve.png", x, UNDER_WALL)
    s.put("ladder", "mine/ladder.png", 40, 166)
    # the camp: three teepees, the stall, the fire, hay, scrap, and the cows
    for n, x, b in [("scrap_teepee", 18, 256), ("scrap_teepee_blue", 18, 334), ("scrap_teepee", 96, 283),
                    ("shop_stall", 160, 236), ("oil_drum_fire", 304, 276), ("scrap_pile", 130, 352),
                    ("scrap_pile", 300, 356), ("hay_crate", 520, 260), ("hay_crate", 576, 340)]:
        s.put(n, f"undercroft/{n}.png", x, b)
    for x, b in ((104, 206), (262, 226), (462, 292), (344, 216), (400, 168), (606, 236), (200, 348)):
        s.put("lantern", "undercroft/work_lamp.png", x, b)
    s.put("lantern", "undercroft/work_lamp.png", 480, 66)   # in the tunnel, by the hatch
    for x, b in ((430, 346), (480, 322), (528, 352)):
        s.put("cow", "hearthvale/cow.png", x, b)
    s.put("vats_hatch", "undercroft/vats_hatch.png", 440, 64)
    s.lights = [(320, 262)]   # the oil drum's fire
    s.dark = True
    things = [("cow_1", 446, 334), ("cow_2", 496, 310), ("cow_3", 544, 340), ("teepee", 48, 262), ("fire", 320, 290),
              ("vats_hatch", 456, 80), ("hay", 536, 250)]
    uc = lambda n, d="south": f"undercroft/characters/{n}_{d}.png"
    people = [("elder", uc("discard_elder", "east"), 364, 284), ("trader", uc("discard_trader"), 226, 236),
              ("kid", uc("discard_kid", "east"), 396, 330), ("seven", uc("seven", "west"), 582, 244),
              ("seven_door", uc("seven", "south"), 426, 86), ("calf", "undercroft/calf.png", 466, 92),
              ("calf_home", "undercroft/calf.png", 372, 366), ("vats_hatch_open", "undercroft/vats_hatch_open.png", 456, 64)]
    foes = [("strays", "vats/failed_clone.png", 456, 132)]
    # the Vats' hatch is the way down once Seven has opened it; its look spot is south of it, off the door
    level = Level(s, people, spawn=(48, 190), exits=[(48, 170, "ring", "under_hatch"), (456, 57, "vats", "vats_ladder")],
                  things=things, foes=foes)
    level.arrivals = {"under_hatch": (48, 192), "vats_ladder": (446, 98)}
    level.staged = {"seven_door", "calf", "calf_home", "vats_hatch_open"}
    level.replaces = {"vats_hatch_open": "vats_hatch"}
    return level


# ---------------------------------------------------------------------------------------------- the Vats

VATS_WALL = 112
VATS_BLOCK = (240, 464, 240)   # the machine room between the two wings: its sides (x) and its foot (y)


def tank_lights(s, extra=()):
    """The Vats are dark but for the tanks: each one lights the floor round it."""
    s.dark, s.radius = True, 52
    s.lights = [(x + 16, b - 24) for n, _, x, b in s.objects if n.startswith("vat")] + list(extra)


def vats():
    """The Vats: rows of cloning tanks in a hall bent round a machine room. The ladder up to the Undercroft is at the
    west wing's end, the shutter to row nine at the east wing's; each wing has a coolant valve on its wall, and the
    coolant lines that hold the shutter down run along the floor from one to the other."""
    cols, rows = 44, 26
    W, H = cols * CELL, rows * CELL
    s = Scene("vat_top", cols=cols, rows=rows, w=W, h=H)
    s.min_gap = 14
    s.routes, s.plazas = [], []
    b0, b1, b2 = VATS_BLOCK
    s.areas = [("vat_floor", lambda x, y: y >= VATS_WALL // CELL and not (b0 // CELL < x < b1 // CELL and y < b2 // CELL))]
    s.walls = [(0, 0, W, VATS_WALL), (b0, 0, b1, b2)]
    for x in range(0, W, 16):
        in_block = b0 <= x < b1
        s.put("wall_face", "objects/vat_face.png", x, b2 if in_block else VATS_WALL)
        if not in_block:
            s.put("glow_pipe", "objects/glow_pipe.png", x, 152)
    s.put("ladder", "mine/ladder.png", 24, 134)
    vat = lambda n, x, b, name=None: s.put(name or "vat", f"vats/{n}.png", x, b)
    # (no spare Dad in the hall: the first one is in row nine, where you and Pip stop for him)
    for n, x in (("vat_farmer", 72), ("vat_farmer", 112), ("vat_smith", 152)):            # row one, the west wing
        vat(n, x, 128, "vat_farmer" if x == 112 else None)
    for n, x in (("vat_wenna", 256), ("vat", 296), ("vat_farmer", 376), ("vat_smith", 416)):   # the hall's back wall
        vat(n, x, 256)
    for n, x in (("vat_farmer", 48), ("vat_wenna", 88), ("vat", 128), ("vat_broken", 168)):   # standing free, west
        vat(n, x, 336, "vat_broken" if n == "vat_broken" else None)
    for n, x in (("vat_smith", 504), ("vat", 544), ("vat_farmer", 584), ("vat_wenna", 624)):   # and east
        vat(n, x, 336)
    for n, x in (("vat", 480), ("vat_smith", 520)):                                # row eight, by the shutter
        vat(n, x, 128)
    s.put("shutter", "vats/shutter.png", 576, VATS_WALL)
    s.put("valve_west", "vats/valve.png", 208, VATS_WALL)
    s.put("valve_east", "vats/valve.png", 664, VATS_WALL)
    for x in (208, 564, 664):   # up to each valve, and to the shutter between them
        s.put("glow_pipe_up", "objects/glow_pipe_up.png", x, 146)
    s.put("glow_pipe_end", "objects/glow_pipe_end.png", b0 - 16, 152)   # through the machine room and out again
    s.put("glow_pipe_end", "objects/glow_pipe_out.png", b1, 152)
    s.put("terminal", "vats/terminal.png", 336, 270)
    s.put("specimen_cart", "vats/specimen_cart.png", 236, 372)
    s.put("tube_bundle", "vats/tube_bundle.png", 440, 366)
    for n, x, b in ((1, 56, 172), (4, 240, 280), (3, 24, 356), (6, 480, 356), (8, 464, 172)):
        s.put("row_mark", f"vats/row_{n}.png", x, b)
    tank_lights(s, extra=[(32, 112), (592, 112), (216, 108), (672, 108), (352, 252)])
    things = [("vat_farmer", 128, 140), ("vat_broken", 184, 348), ("terminal", 352, 284), ("specimen_cart", 252, 384),
              ("valve_west", 216, 126), ("valve_east", 672, 126), ("shutter", 592, 144)]
    # what the story lays over the walls: the valves turned off, the shutter up
    people = [("seven_vats", "undercroft/characters/seven_south.png", 400, 300),
              ("valve_west_shut", "vats/valve_shut.png", 216, VATS_WALL + 2), ("valve_east_shut", "vats/valve_shut.png", 672, VATS_WALL + 2),
              ("shutter_up", "vats/shutter_up.png", 592, VATS_WALL + 2)]
    foes = [("vats_west", "vats/failed_clone.png", 200, 190), ("vats_east", "vats/clone_blob.png", 660, 190),
            ("vats_drones", "ring/security_drone.png", 340, 384)]
    level = Level(s, people, spawn=(32, 166), exits=[(32, 138, "undercroft", "vats_ladder"), (592, 120, "row_nine", "row_nine")],
                  things=things, foes=foes)
    level.arrivals = {"vats_ladder": (32, 166), "row_nine": (592, 148)}
    level.staged = {"valve_west_shut", "valve_east_shut", "shutter_up"}
    level.replaces = {"valve_west_shut": "valve_west", "valve_east_shut": "valve_east", "shutter_up": "shutter"}
    return level


def row_nine():
    """Row nine: the reset queue. One bright tank, then three more, Hilde in the third; a drain in the floor, and a
    lift at the east end. The way back to the hall is at the west end."""
    cols, rows = 36, 17
    W, H = cols * CELL, rows * CELL
    s = Scene("vat_top", cols=cols, rows=rows, w=W, h=H)
    s.min_gap = 14
    s.routes, s.plazas = [], []
    s.areas = [("vat_floor", lambda x, y: VATS_WALL // CELL <= y)]
    s.walls = [(0, 0, W, VATS_WALL)]
    for x in range(0, W, 16):
        s.put("wall_face", "objects/vat_face.png", x, VATS_WALL)
        s.put("glow_pipe", "objects/glow_pipe.png", x, 152)
    for n, x in (("vat_bright", 72), ("vat_pip", 120), ("vat_bram", 168), ("vat_hilde", 216)):
        s.put(n, f"vats/{n}.png", x, 128)
    for x in (336, 384, 432):
        s.put("vat", "vats/vat.png", x, 128)
    s.put("reset_terminal", "vats/terminal.png", 264, 134)
    s.put("lift", "vats/lift.png", 496, VATS_WALL)
    s.put("drain", "vats/drain.png", 344, 224)
    s.put("tube_bundle", "vats/tube_bundle.png", 460, 250)
    s.put("row_mark", "vats/row_9.png", 40, 172)
    tank_lights(s, extra=[(24, 150), (512, 112), (376, 190), (280, 112)])
    things = [("vat_bright", 88, 140), ("vat_pip", 136, 140), ("vat_bram", 184, 140), ("vat_hilde", 232, 140),
              ("reset_terminal", 280, 146), ("drain", 376, 236), ("lift", 512, 144)]
    people = [("seven_row", "undercroft/characters/seven_west.png", 306, 168),
              ("hilde_row", "hearthvale/characters/hilde_south.png", 262, 166),
              ("tank_drained", "vats/tank_drained.png", 232, 130), ("lift_open", "vats/lift_open.png", 512, VATS_WALL + 2)]
    foes = [("thirty_seven", "vats/mass_of_iterations.png", 376, 214)]
    level = Level(s, people, spawn=(40, 180), exits=[(4, 180, "vats", "row_nine"), (512, 120, "archive", "archive_lift")], things=things, foes=foes)
    level.arrivals = {"archive_lift": (512, 150)}
    level.staged = {"tank_drained", "lift_open"}
    level.replaces = {"tank_drained": "vat_hilde", "lift_open": "lift"}
    return level


# ---------------------------------------------------------------------------------------------- the Archive

def archive():
    """The Archive of Iterations: rows of log shelves in the dark, one per earlier Hearthvale, with three log readers
    along the way. The lift from the Vats is at the west end; the lift to the surface, Captain Vess before it and Dad's
    shelf are at the east end."""
    cols, rows = 44, 24
    W, H = cols * CELL, rows * CELL
    s = Scene("arch_top", cols=cols, rows=rows, w=W, h=H)
    s.min_gap = 14
    s.routes, s.plazas = [], []
    s.areas = [("arch_floor", lambda x, y: y >= 5)]
    s.walls = [(0, 0, W, 80)]
    for x in range(0, W, 16):
        s.put("wall_face", "objects/arch_face.png", x, 80)
    s.put("lift_down", "vats/lift_open.png", 16, 82)
    s.put("lift_up", "vats/lift.png", W - 48, 80)
    dead = (2, 11, 15)
    for i, x in enumerate(range(64, 590, 36)):           # along the wall, broken by light pillars
        if i in (4, 9, 13):
            s.put("light_pillar", "archive/light_pillar.png", x + 8, 90)
        else:
            s.put("log_shelf", f"archive/{'log_shelf_empty' if i in dead else 'log_shelf'}.png", x, 92)
    for i, x in enumerate((64, 100, 136, 172, 304, 340, 376, 500, 536)):
        s.put("log_shelf", f"archive/{'log_shelf_empty' if i == 5 else 'log_shelf'}.png", x, 180)
    for i, x in enumerate((64, 100, 136, 260, 296, 332, 368, 500, 536, 572)):
        s.put("log_shelf", f"archive/{'log_shelf_empty' if i in (2, 8) else 'log_shelf'}.png", x, 280)
    s.put("dad_shelf", "archive/dad_shelf.png", 612, 180)
    for n, x, b in (("log_1", 240, 180), ("log_2", 200, 290), ("log_3", 440, 210)):
        s.put(n, "archive/log_reader.png", x, b)
    s.put("log_4", "archive/cube_crate.png", 32, 344)
    s.put("log_5", "archive/cube_crate.png", 624, 344)
    s.put("archive_terminal", "archive/archive_terminal.png", 136, 344)
    s.dark, s.radius = True, 44
    s.lights = [(x + 16, b - 30) for n, _, x, b in s.objects if n == "log_shelf"]
    s.lights += [(x + 16, b - 12) for n, _, x, b in s.objects if n in ("log_1", "log_2", "log_3", "log_4", "log_5", "archive_terminal", "dad_shelf")]
    s.lights += [(x + 8, b - 20) for n, _, x, b in s.objects if n == "light_pillar"] + [(32, 70), (W - 32, 70), (W - 32, 120)]
    things = [("log_1", 256, 192), ("log_2", 216, 302), ("log_3", 456, 222), ("log_4", 48, 356), ("log_5", 640, 356),
              ("archive_terminal", 152, 356), ("dad_shelf", 628, 192), ("lift_up", W - 32, 118)]
    people = [("seven_arch", "undercroft/characters/seven_south.png", 60, 124), ("hilde_arch", "hearthvale/characters/hilde_south.png", 84, 116),
              ("vess_waits", "archive/characters/vess_south.png", 654, 126),
              ("seven_shelf", "undercroft/characters/seven_east.png", 588, 214), ("hilde_shelf", "hearthvale/characters/hilde_east.png", 600, 196),
              ("seven_vess", "undercroft/characters/seven_east.png", 588, 138), ("hilde_vess", "hearthvale/characters/hilde_east.png", 614, 136),
              ("lift_up_open", "vats/lift_open.png", W - 32, 82), ("dad_shelf_bare", "archive/dad_shelf_bare.png", 628, 182)]
    foes = [("sentries_west", "archive/archive_sentry.png", 330, 216), ("sentries_east", "archive/archive_sentry_big.png", 470, 326),
            ("vess", "archive/characters/vess_south.png", 654, 126)]
    level = Level(s, people, spawn=(32, 116), exits=[(32, 90, "row_nine", "archive_lift"), (W - 32, 90, "surface", "surface_lift")], things=things, foes=foes)
    level.arrivals = {"archive_lift": (32, 116), "surface_lift": (W - 32, 116)}
    level.staged = {"seven_shelf", "hilde_shelf", "seven_vess", "hilde_vess", "lift_up_open", "dad_shelf_bare"}
    level.together = {"log_shelf", "dad_shelf", "hilde_shelf", "seven_shelf"}   # shelves stand in rows; they gather at Dad's
    level.replaces = {"lift_up_open": "lift_up", "dad_shelf_bare": "dad_shelf", "vess_waits": "vess"}
    return level


# ---------------------------------------------------------------------------------------------- the Surface

def surface():
    """The Surface: frost under a violet sky. The hatch from the Archive is in the south-west, the dome of Hearthvale
    stands out of the frost beside it, and a trail runs north-east to the foot of the Spire. Off the trail, in the
    north-west, a pile of stones with handprints on it."""
    cols, rows = 58, 38
    W, H = cols * CELL, rows * CELL
    s = Scene("frost", path="frost_trail", cols=cols, rows=rows, w=W, h=H)
    s.min_gap = 16
    s.routes = [([(5, 31), (14, 31), (14, 21), (32, 21), (32, 13), (45, 13)], 2)]
    s.plazas = [(45, 9, 54, 14), (4, 30, 7, 33)]   # before the Spire; the hatch's foot
    s.areas = [("frost_trail", lambda x, y: 45 <= x <= 54 and 9 <= y <= 13 or 48 <= x <= 52 and 7 <= y <= 9),
               ("ice", lambda x, y: ((x - 44) / 6) ** 2 + ((y - 25) / 3.4) ** 2 <= 1 or ((x - 25) / 4.6) ** 2 + ((y - 11) / 3) ** 2 <= 1)]
    su = lambda n: f"surface/{n}.png"
    s.put("hull_hatch", su("hull_hatch"), 64, 488)
    s.put("dome_out", su("dome_out"), 272, 592)
    s.put("cairn", su("cairn"), 112, 176)
    s.put("spire_base", su("spire_base"), 744, 112)
    s.put("spire_door", su("spire_door"), 784, 114)
    for n, x, b in (("crystal_plant", 60, 170), ("frost_fern", 170, 190), ("alien_rock_tall", 690, 120), ("alien_rock_tall", 880, 130),
                    ("crystal_plant", 700, 250), ("crystal_plant", 350, 300), ("alien_rock", 112, 410)):
        s.put(n, su(n), x, b)
    things = [("dome_out", 400, 486), ("cairn", 128, 188), ("spire_door", 800, 140), ("hull_hatch", 116, 486)]
    people = [("hilde_frost", "hearthvale/characters/hilde_north.png", 148, 464), ("seven_frost", "undercroft/characters/seven_north.png", 182, 462),
              ("hilde_spire", "hearthvale/characters/hilde_north.png", 760, 152), ("seven_spire", "undercroft/characters/seven_north.png", 842, 152),
              ("spire_door_open", su("spire_door_open"), 800, 116)]
    foes = [("frost_pair", su("frost_thing"), 286, 420), ("frost_pack", su("frost_thing"), 570, 290), ("frost_big", su("frost_asleep"), 800, 206)]
    ice = lambda x, y: any(s.terrain(x + i, y + j) != "frost" for i in (-1, 0, 1, 2) for j in (-1, 0, 1, 2)) or (14 <= x <= 36 and y >= 30) or (4 <= x <= 12 and 8 <= y <= 13)
    _woods(s, people + foes, ice, clear=(28, 18, 30, 20), seed=14, tries=900, pad=14,
           kinds=("alien_rock", "alien_rock_tall", "crystal_plant", "crystal_plant_small", "crystal_plant_small", "frost_fern", "frost_fern"))
    level = Level(s, people, spawn=(88, 506), exits=[(88, 494, "archive", "surface_lift"), (800, 122, "spire", "spire_gate")], things=things, foes=foes)
    level.arrivals = {"surface_lift": (100, 512), "spire_gate": (800, 146)}
    level.staged = {"hilde_spire", "seven_spire", "spire_door_open"}
    level.replaces = {"spire_door_open": "spire_door"}
    level.together = {"spire_base", "spire_door", "spire_door_open"}
    return level


# ---------------------------------------------------------------------------------------------- the Spire

def spire():
    """The Spire: one long white hall, pillars with a light in them down both sides, the door at the south end and the
    Director at the north. On the way: today's schedule on a screen, and a glass case with a pair of old boots in it."""
    cols, rows = 30, 44
    W, H = cols * CELL, rows * CELL
    s = Scene("lab_top", cols=cols, rows=rows, w=W, h=H)
    s.min_gap = 14
    s.routes, s.plazas = [], []
    s.areas = [("lab_floor", lambda x, y: 6 <= y and 2 <= x <= cols - 2 and (y <= rows - 2 or 13 <= x <= 17))]
    s.walls = [(0, 0, W, 112), (0, 0, 2 * CELL, H), (W - 2 * CELL, 0, W, H),
               (0, H - 2 * CELL, 13 * CELL, H), (17 * CELL, H - 2 * CELL, W, H)]   # the front wall, and the way out
    for x in range(24, W - 24, 16):
        s.put("wall_face", "objects/lab_face.png", x, 112)
    s.put("dais", "spire/dais.png", W // 2 - 56, 164)   # the step the Director stands on, and sits down on
    for b in (220, 320, 420, 520, 620):
        for x in (96, W - 120):
            s.put("pillar", "spire/pillar.png", x, b)
    s.put("schedule", "spire/schedule.png", 160, 560)
    s.put("boots_case", "spire/boots_case.png", 288, 430)
    things = [("schedule", 176, 572), ("boots_case", 304, 442)]
    people = [("director_waits", "spire/director.png", W // 2, 150), ("director_sat", "spire/director_sat.png", W // 2, 150),
              ("hilde_hall", "hearthvale/characters/hilde_north.png", W // 2 - 40, 636), ("seven_hall", "undercroft/characters/seven_north.png", W // 2 + 40, 636),
              ("hilde_end", "hearthvale/characters/hilde_north.png", W // 2 - 48, 214), ("seven_end", "undercroft/characters/seven_north.png", W // 2 + 48, 214)]
    guard = "irondoor/characters/curator_guard_south.png"
    foes = [("spire_guards_west", guard, 190, 480), ("spire_guards_east", guard, 300, 330), ("director", "spire/director.png", W // 2, 150)]
    level = Level(s, people, spawn=(W // 2, H - 40), exits=[(W // 2, H - 6, "surface", "spire_gate")], things=things, foes=foes)
    level.arrivals = {"spire_gate": (W // 2, H - 28)}
    level.replaces = {"director_waits": "director", "director_sat": "director"}
    level.staged = {"director_sat"}
    level.together = {"director_waits", "director_sat", "director"}
    return level


# ---------------------------------------------------------------------------------------------- rooms

WALL_TOP, WALL_FACE = 8, 40  # the back wall: a dark top edge, then its face
BACK = WALL_TOP + WALL_FACE  # 48: where the floor starts
FLOORS = {  # base, seam, highlight
    "planks": ("timber", "oak", "straw"), "flagstone": ("stone", "slate", "ash"), "earth": ("straw", "timber", "sand"),
    "cellar": ("slate", "shadow", "stone")}
WALLS = {  # face, shade, light, top
    "logs": ("timber", "oak", "straw", "bark"), "plaster": ("bone", "ash", "bone", "bark"),
    "stone": ("stone", "slate", "ash", "shadow"), "hide": ("sand", "straw", "bone", "oak"),
    "cellar": ("slate", "shadow", "stone", "ink")}


class Room(Scene):
    """A room behind a door: a back wall, side walls, a floor and a gap in the front wall to leave by."""

    def __init__(self, cols, rows, floor, wall, door=True):
        super().__init__("floor", cols=cols, rows=rows, w=cols * CELL, h=rows * CELL)
        self.floor, self.wall, self.min_gap = floor, wall, 16
        mid = cols * CELL // 2
        self.door = (mid - 16, mid + 16) if door else None
        W, H = self.w, self.h
        self.walls = [(0, 0, W, BACK), (0, 0, CELL, H), (W - CELL, 0, W, H)]
        if self.door:
            self.walls += [(0, H - CELL, self.door[0], H), (self.door[1], H - CELL, W, H)]
        else:
            self.walls += [(0, H - CELL, W, H)]

    def ground(self):
        W, H = self.w, self.h
        im = Image.new("RGBA", (W, H), P["ink"] + (255,))
        d = ImageDraw.Draw(im)
        base, seam, hi = (P[c] for c in FLOORS[self.floor])
        d.rectangle((0, BACK, W - 1, H - 1), fill=base)
        rng = random.Random(self.cols * 31 + self.rows)
        if self.floor == "planks":  # boards 6 px tall, seams staggered
            for y in range(BACK, H, 6):
                d.line((0, y, W, y), fill=seam)
                d.line((0, y + 1, W, y + 1), fill=hi) if rng.random() < 0.0 else None
                x = rng.randrange(0, 48)
                while x < W:
                    d.line((x, y, x, y + 5), fill=seam)
                    x += rng.randrange(40, 72)
        elif self.floor in ("flagstone", "cellar"):  # slabs 16 x 12, offset each row
            for i, y in enumerate(range(BACK, H, 12)):
                d.line((0, y, W, y), fill=seam)
                for x in range((i % 2) * 8, W, 16):
                    d.line((x, y, x, y + 11), fill=seam)
                    if rng.random() < 0.35:
                        d.point((x + 2, y + 2), fill=hi)
        else:  # beaten earth: a few regular specks
            for y in range(BACK + 3, H, 7):
                for x in range((y * 5) % 11, W, 13):
                    d.point((x, y), fill=hi if (x + y) % 3 else seam)
        # the back wall
        face, shade, light, top = (P[c] for c in WALLS[self.wall])
        d.rectangle((0, WALL_TOP, W - 1, BACK - 1), fill=face)
        if self.wall == "logs":
            for y in range(WALL_TOP, BACK, 8):
                d.line((0, y, W, y), fill=light)
                d.line((0, y + 6, W, y + 7), fill=shade)
        elif self.wall == "plaster":
            d.rectangle((0, BACK - 6, W, BACK - 1), fill=P["timber"])
            d.line((0, BACK - 6, W, BACK - 6), fill=P["straw"])
            for x in range(40, W - 16, 64):
                d.rectangle((x, WALL_TOP, x + 5, BACK - 1), fill=P["timber"])
                d.line((x, WALL_TOP, x, BACK - 1), fill=P["straw"])
        elif self.wall in ("stone", "cellar"):
            for i, y in enumerate(range(WALL_TOP, BACK, 8)):
                d.line((0, y, W, y), fill=shade)
                for x in range((i % 2) * 12, W, 24):
                    d.line((x, y, x, y + 7), fill=shade)
                    d.point((x + 1, y + 1), fill=light)
        else:  # hide stretched on poles
            for x in range(24, W, 32):
                d.rectangle((x, WALL_TOP, x + 2, BACK - 1), fill=P["oak"])
            for y in range(WALL_TOP + 6, BACK, 10):
                d.line((0, y, W, y), fill=shade)
        d.rectangle((0, 0, W - 1, WALL_TOP - 1), fill=top)
        d.line((0, BACK, W, BACK), fill=P["shadow"])  # the wall's foot shadow on the floor
        d.line((0, BACK + 1, W, BACK + 1), fill=seam)
        # side and front walls: the tops of walls, seen from above
        for x0, y0, x1, y1 in self.walls[1:]:
            d.rectangle((x0, max(y0, 0), x1 - 1, y1 - 1), fill=top)
        d.line((CELL - 1, WALL_TOP, CELL - 1, H - CELL), fill=shade)
        d.line((W - CELL, WALL_TOP, W - CELL, H - CELL), fill=shade)
        if self.door:
            self.doorway(d, base, hi)
        return im, []

    def doorway(self, d, base, hi):
        """The way out (Henry, 2026-12-14: the old white block and red bar "look very ugly"): a wooden frame
        through the wall, a stone sill, the path and grass outside in daylight, daylight spilling in over the
        floor, and a woven mat."""
        W, H = self.w, self.h
        x0, x1 = self.door
        top = H - CELL
        # outside: the path out, with grass either side
        d.rectangle((x0, top, x1 - 1, H - 1), fill=P["grass"])
        d.rectangle((x0 + 7, top, x1 - 8, H - 1), fill=P["sand"])
        for y in range(top + 2, H, 3):
            d.point((x0 + 9 + (y * 7) % 13, y), fill=P["straw"])
            d.point((x0 + 2 + (y * 3) % 4, y), fill=P["leaf"])
            d.point((x1 - 3 - (y * 5) % 4, y), fill=P["leaf"])
        # the frame: posts at the sides, dark where they meet the wall
        for x in (x0, x1 - 3):
            d.rectangle((x, top - 2, x + 2, H - 1), fill=P["timber"])
            d.line((x + 1, top - 2, x + 1, H - 1), fill=P["straw"])
        d.line((x0 - 1, top - 2, x0 - 1, H - 1), fill=P["bark"])
        d.line((x1, top - 2, x1, H - 1), fill=P["bark"])
        # the sill
        d.rectangle((x0 + 3, top, x1 - 4, top + 1), fill=P["stone"])
        d.line((x0 + 3, top, x1 - 4, top), fill=P["ash"])
        # daylight on the floor just inside, fading out in a dither
        for y in range(top - 12, top):
            k = (top - y) / 12
            for x in range(x0 + 1 + int(k * 3), x1 - 1 - int(k * 3)):
                if (x + y) % 2 == 0 and ((x // 2 + y) % 2 == 0 or k < 0.5) and k < 0.95:
                    d.point((x, y), fill=hi)
        # a woven mat, fringed at the ends
        mx0, mx1, my0, my1 = x0 + 5, x1 - 6, top - 8, top - 3
        d.rectangle((mx0, my0, mx1, my1), fill=P["brick"])
        d.rectangle((mx0, my0, mx1, my1), outline=P["wine"])
        for x in range(mx0 + 2, mx1 - 1, 4):
            d.line((x, my0 + 2, x, my1 - 2), fill=P["flame"])
        d.line((mx0 + 2, (my0 + my1) // 2, mx1 - 2, (my0 + my1) // 2), fill=P["amber"])
        for x in range(mx0 + 1, mx1, 2):
            d.point((x, my0 - 1), fill=P["sand"])
            d.point((x, my1 + 1), fill=P["sand"])

    def place(self, name, sprite, cx, bottom):
        im = T(sprite)
        self.put(name, sprite, cx - im.width // 2, bottom)


def room_exit(room, to, door):
    """The front-wall gap: walking into it leads back out."""
    return (room.w // 2, room.h - 8, to, door)


ROOM_ART = "interiors"


def furniture(room, items):
    for n, cx, b in items:
        sprite = n if "/" in n else f"{ROOM_ART}/{n}.png"
        room.place(n.split("/")[-1].removesuffix(".png"), sprite, cx, b)


def home():
    r = Room(14, 10, "planks", "logs")
    furniture(r, [("window", 56, 40), ("window", 168, 40), ("fireplace", 112, 62), ("dresser", 188, 60),
                  ("bed", 38, 88), ("bed", 38, 140), ("chest", 84, 140), ("table", 152, 112), ("rug", 132, 136)])
    people = [("bram", char("bram", "west"), 186, 112)]
    return Level(r, people, spawn=(64, 100), exits=[room_exit(r, "hearthvale", "cottage_blue")],
                 things=[("bed", 38, 96), ("fireplace", 112, 66), ("chest", 84, 144)])


def inn():
    r = Room(18, 11, "planks", "plaster")
    furniture(r, [("window", 168, 40), ("window", 248, 40), ("kegs", 48, 64), ("fireplace", 208, 62),
                  ("bar", 64, 104), ("inn_table", 176, 120), ("inn_table", 240, 148), ("trapdoor", 256, 100)])
    # the Harvest Feast (from the mended spit to the duel): the laid table, the spit before the fire, and the people
    # the feast's lines name, sat where they sat last year (Story::present shows them only then)
    people = [("hilde", char("hilde", "south"), 120, 96),
              ("feast_table", "interiors/feast_table.png", 94, 146), ("spit_roast", "interiors/spit_roast.png", 216, 88),
              ("gorrin_feast", char("gorrin", "south"), 66, 130), ("farmer_feast", char("farmer", "south"), 100, 130),
              ("smith_feast", "interiors/characters/smith_east.png", 42, 148),
              ("bram_feast", char("bram", "west"), 135, 147)]
    level = Level(r, people, spawn=(144, 150), exits=[room_exit(r, "hearthvale", "inn"), (256, 92, "cellar", "cellar_ladder")],
                  things=[("fireplace", 208, 66)])
    level.together = {"feast_table", "gorrin_feast", "farmer_feast", "smith_feast", "bram_feast"}  # sat round it
    return level


def cellar():
    r = Room(16, 10, "cellar", "stone", door=False)
    furniture(r, [("stairs", 40, 66), ("hearthvale/barrel.png", 96, 64), ("hearthvale/barrel.png", 124, 64),
                  ("sacks", 180, 66), ("rat_hole", 224, 46), ("hearthvale/crate.png", 152, 110),
                  ("hearthvale/barrel.png", 48, 134), ("hearthvale/crate.png", 210, 140)])
    return Level(r, [], spawn=(40, 80), exits=[(40, 60, "inn", "cellar_ladder")], things=[("rat_hole", 224, 52)])


def hall():
    r = Room(16, 11, "flagstone", "stone")
    furniture(r, [("bookshelf", 40, 60), ("bookshelf", 216, 60), ("banner", 128, 40), ("window", 80, 40),
                  ("window", 176, 40), ("desk", 128, 92), ("rug", 128, 140)])
    people = [("gorrin", char("gorrin", "west"), 180, 92)]
    return Level(r, people, spawn=(128, 150), exits=[room_exit(r, "hearthvale", "mayors_hall")],
                 things=[("bookshelf", 40, 64), ("desk", 128, 96)])


def pips_house():
    r = Room(12, 9, "planks", "plaster")
    furniture(r, [("window", 72, 40), ("bed", 36, 88), ("table", 120, 112), ("chest", 156, 76), ("dresser", 112, 60)])
    return Level(r, [], spawn=(96, 120), exits=[room_exit(r, "hearthvale", "cottage_red")],
                 things=[("chest", 156, 80), ("bed", 36, 96)])


def smithy():
    r = Room(14, 9, "flagstone", "stone")
    furniture(r, [("forge", 52, 66), ("weapon_rack", 160, 56), ("anvil", 100, 104),
                  ("hearthvale/barrel.png", 196, 70), ("hearthvale/crate.png", 192, 124)])
    people = [("smith", "interiors/characters/smith_south.png", 140, 96)]
    return Level(r, people, spawn=(112, 128), exits=[room_exit(r, "hearthvale", "smithy")],
                 things=[("forge", 52, 70), ("weapon_rack", 160, 64), ("anvil", 100, 108)])


def lodge():
    r = Room(12, 10, "earth", "hide")
    furniture(r, [("herb_rack", 44, 64), ("furs", 52, 120), ("cauldron", 124, 88), ("chest", 160, 64)])
    people = [("wenna", char("wenna", "south"), 112, 118)]
    return Level(r, people, spawn=(96, 140), exits=[room_exit(r, "hearthvale", "elders_lodge")],
                 things=[("cauldron", 124, 92), ("herb_rack", 44, 68)])


class MillRoom(Room):
    """Inside the mill: Room, plus pencil marks up the back wall by the door to Oswin's corner, a T by each."""

    def ground(self):
        im, problems = super().ground()
        d = ImageDraw.Draw(im)
        for i, up in enumerate((10, 15, 19, 23, 26)):  # a child growing up, mark by mark, then no more
            y = BACK - 2 - up
            d.line((150, y, 154, y), fill=P["bark"])
            if i % 2 == 0:
                d.point((157, y - 1), fill=P["bark"])
                d.line((156, y - 2, 158, y - 2), fill=P["bark"])
        return im, problems


def mill():
    r = MillRoom(14, 10, "flagstone", "stone")
    furniture(r, [("window", 56, 40), ("river/millstone.png", 88, 80), ("sacks_flat", 38, 76),
                  ("bed", 184, 100), ("table", 48, 132), ("hearthvale/barrel.png", 196, 136)])
    people = [("oswin", "river/characters/oswin_south.png", 136, 92)]
    return Level(r, people, spawn=(112, 136), exits=[room_exit(r, "river", "mill")],
                 things=[("millstone", 88, 84), ("marks", 154, 52), ("bed", 184, 108), ("sacks", 36, 80)])


LEVELS = {"hearthvale": hearthvale, "burning": lambda: hearthvale(burnt=True), "fields": fields, "woods": woods, "river": river, "mine_road": mine_road,
          "mine": mine, "mine_deep": mine_deep, "wyrmwood": wyrmwood, "irondoor": irondoor, "corridor": corridor, "ring": ring, "undercroft": undercroft, "vats": vats, "row_nine": row_nine, "archive": archive, "surface": surface, "spire": spire, "home": home, "inn": inn, "cellar": cellar, "hall": hall,
          "pips_house": pips_house, "smithy": smithy, "lodge": lodge, "mill": mill}
