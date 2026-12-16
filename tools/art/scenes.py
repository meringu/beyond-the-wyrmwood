"""Mock area screens (480x270, saved at 2x) from the built sprites, with checks that fail the run.

python3 tools/art/scenes.py [area ...]      -> docs/images/<area>-mock.png

The ground is painted on a vertex grid (Wang corners): terrain(x, y) names the terrain at vertex (x, y) and tile
(x, y) reads its four corners. Two terrains may only meet where a tileset joins them; anything else is reported.

Paths are routes, not painted areas: each route is a list of vertices joined by straight runs, 1 or 2 vertices wide.
Every route end must be on the map edge, at an entrance (a door, a gate, a bridge or jetty end) or on another route,
so a path never stops in the grass or runs into the side of a building.
"""
import os, random, sys
from PIL import Image
from ground import pick
from scale_sheet import T, wang, VW, VH
from sheets import OUT, scale
from palette import NAMED

COLS, ROWS = VW // 16, -(-VH // 16)  # tiles on screen; vertices run 0..COLS, 0..ROWS
PAIRS = {  # tileset: (terrain at "upper" corners, terrain at "lower" corners)
    "grass_path": ("grass", "dirt"), "water_grass": ("grass", "water"), "grass_crops": ("grass", "crops"),
    "forest_path": ("forest", "dirt"), "sand_water": ("water", "sand"), "mine_wall": ("mine_floor", "rock"),
    "grass_hill": ("grass", "hill"), "wyrm_hill": ("wyrm_floor", "hill"), "burnt_path": ("ash_grass", "ash_path"), "burnt_water": ("ash_grass", "dark_water"),
    "wyrm_trail": ("wyrm_floor", "trail"), "wyrm_bog": ("bog", "wyrm_floor"), "wyrm_rot": ("wyrm_floor", "rot"),
    "lab_wall": ("lab_floor", "lab_top"), "ring_wall": ("ring_floor", "ring_top"),
    "under_wall": ("under_floor", "under_top"), "vat_wall": ("vat_floor", "vat_top"),
    "arch_wall": ("arch_floor", "arch_top"), "surface_trail": ("frost_trail", "frost"), "surface_ice": ("ice", "frost"),
}
BLOCKED = {"water", "rock", "bog", "dark_water", "lab_top", "ring_top", "under_top", "vat_top", "arch_top", "ice"}  # nothing stands here but IN_WATER things
# Entrances in sprite pixels from the sprite's left and bottom edge (bottom = 0, up is positive).
ENTRANCES = {"barn": [(40, 0)], "gate": [(16, 0), (16, 16)], "bridge": [(6, 17), (90, 17)],
             "jetty": [(16, 26)], "wharf": [(15, 104)], "mill": [(37, 5)], "cottage_blue": [(32, 0)], "cottage_red": [(34, 0)], "inn": [(40, 0)],
             "mayors_hall": [(40, 0)], "vet_cottage": [(30, 0)], "smithy": [(32, 0)], "elders_lodge": [(32, 0)],
             "mine_entrance": [(32, 0)], "iron_door": [(30, 0)], "hull_hatch": [(20, 0)]}
WALKABLE = {"bridge", "jetty", "gate", "support", "wall_face", "glow_pipe"}            # may sit on paths and water
IN_WATER = {"bridge", "jetty", "wharf", "lily_pads", "rowboat", "eel", "wisp", "bat", "purge_drone", "smoke", "flames", "dome_view"}  # bats and wisps fly
AFLOAT = {"lily_pads", "rowboat"}  # on the water all round
# Where a sprite meets the ground, if not along its whole bottom row: (x0, x1, rows up from the bottom, "land" or
# "water"). The mill's walls stand 5 px up on the bank and its wheel's bottom rows hang in the river.
BASES = {"mill": [(16, 57, 5, "land"), (58, 71, 0, "water")]}
WATERLINE = 3  # rows of a wet base hidden under the water, with a foam line on top

def route_vertices(route, width):
    pts = set()
    for (x0, y0), (x1, y1) in zip(route, route[1:]):
        for x in range(min(x0, x1), max(x0, x1) + 1):
            for y in range(min(y0, y1), max(y0, y1) + 1):
                for k in range(width):
                    pts.add((x, y + k) if y0 == y1 else (x + k, y))
    if len(route) == 1:
        pts.add(route[0])
    return pts

class Scene:
    def __init__(self, base, path="dirt", cols=COLS, rows=ROWS, w=VW, h=VH):
        self.cols, self.rows, self.w, self.h = cols, rows, w, h
        self.base, self.path, self.areas, self.routes, self.objects, self.fence = base, path, [], [], [], set()
        self.gates = set()  # fence cells left open, joined to the fence on either side
        self.rails = set()  # tile cells; a rail joins its neighbours and the map edge, a dead end gets a buffer

    def terrain(self, x, y):
        for name, test in reversed(self.areas):
            if test(x, y):
                return name
        for r, w in self.routes:
            if (x, y) in route_vertices(r, w):
                return self.path
        return self.base

    def ground(self):
        sets = {n: (wang(n), *PAIRS[n]) for n in PAIRS}
        strip = lambda n: [T(f"tiles/{n}_variants.png").crop((i * 16, 0, i * 16 + 16, 16)) for i in range(6)]
        plain = {n: strip(n) for n in ("grass", "dirt", "water", "crops", "forest", "sand", "mine_floor", "rock",
                                       "wyrm_floor", "trail", "bog", "rot", "hill", "ash_grass", "ash_path", "dark_water",
                                       "lab_floor", "lab_top", "ring_floor", "ring_top",
                                       "under_floor", "under_top", "vat_floor", "vat_top",
                                       "arch_floor", "arch_top", "frost", "frost_trail", "ice")}
        BLUE = {NAMED[n] for n in ("night", "dusk", "sky", "ice", "mist")}
        wet, up, _ = next(v for v in sets.values() if {v[1], v[2]} == {"grass", "water"})
        if up == "water":
            wet = {tuple(not c for c in k): t for k, t in wet.items()}
        im, problems = Image.new("RGBA", (self.cols * 16, self.rows * 16)), []
        tv = {(x, y): self.terrain(x, y) for x in range(self.cols + 1) for y in range(self.rows + 1)}
        for y in range(self.rows):
            for x in range(self.cols):
                cs = [tv[(x, y)], tv[(x + 1, y)], tv[(x, y + 1)], tv[(x + 1, y + 1)]]
                kinds = set(cs)
                if len(kinds) == 1:
                    tile = pick(plain[cs[0]], x, y)
                else:
                    match = [(tiles, up) for tiles, up, low in sets.values() if kinds == {up, low}]
                    if not match:
                        problems.append(f"no transition for {'/'.join(sorted(kinds))} at tile ({x}, {y})")
                        tile = plain[cs[0]][0]
                    else:
                        tiles, up = match[0]
                        tile = tiles[tuple(c == up for c in cs)]
                if "dark_water" in kinds:  # black inside its banks: these are the town's own water tiles in the ash's colour,
                    was = wet[tuple(c != "dark_water" for c in cs)] if len(kinds) == 2 else None  # (so they say where it is)
                    tile = tile.copy()
                    for i in range(256):
                        at = (i % 16, i // 16)
                        if tile.getpixel(at)[:3] == NAMED["shadow"] and (was is None or was.getpixel(at)[:3] in BLUE):
                            tile.putpixel(at, NAMED["ink"] + (255,))
                im.alpha_composite(tile, (x * 16, y * 16))
        return im.crop((0, 0, self.w, self.h)), problems

    def put(self, name, sprite, x, bottom):
        im = T(sprite) if isinstance(sprite, str) else sprite
        if isinstance(sprite, str):
            im.path = sprite  # maps.py writes it for the game
        self.objects.append((name, im, x, bottom))

    def entrances(self):
        return [(x + ex, b - ey, n) for n, s, x, b in self.objects for ex, ey in ENTRANCES.get(n, [])]

    def check(self, ground):
        problems = []
        wet_colours = {NAMED[n] for n in ("night", "dusk", "sky", "ice", "mist", "bone")}
        if self.base == "ash_grass":  # the burnt town's water (build.py BURN): ink, shadow, wine glints
            wet_colours = {NAMED[n] for n in ("ink", "shadow", "wine", "brick")}
        is_wet = lambda px, py: 0 <= px < self.w and 0 <= py < self.h and ground.getpixel((px, py))[:3] in wet_colours
        ents = self.entrances()
        pixel_terrain = lambda px, py: self.terrain((px + 8) // 16, (py + 8) // 16)
        for r, w in self.routes:
            others = set().union(*[route_vertices(o, ow) for o, ow in self.routes if o is not r])
            for end, seg in ((r[0], r[:2]), (r[-1], r[-2:])):
                ex, ey = end
                if len(seg) == 2 and seg[0][1] == seg[1][1]:  # ends on a left-right run
                    cx, cy = ex * 16, (ey + (w - 1) / 2) * 16
                else:
                    cx, cy = (ex + (w - 1) / 2) * 16, ey * 16
                at_edge = ex <= 0 or ey <= 0 or ex >= self.cols or ey >= self.rows - 1
                on_route = end in others or any(a[0] <= ex <= a[2] and a[1] <= ey <= a[3]
                                                for a in getattr(self, "plazas", []))
                at_door = any(abs(cx - dx) <= 12 and abs(cy - dy) <= 12 for dx, dy, _ in ents)
                if not (at_edge or on_route or at_door):
                    problems.append(f"path ends at vertex {end} with nowhere to go (no edge, door or other path)")
        for n, s, x, b in self.objects:
            for x0, x1, up, need in self.bases(n, s):
                gy = b - up
                for px in range(x + x0, x + x1 + 1, 3):
                    t = pixel_terrain(px, gy - 7)  # a base may sit up to 6 px onto a road edge
                    if need == "water":  # every column of the waterline row is on drawn water, not the bank
                        if not all(is_wet(q, gy - WATERLINE) for q in range(px, min(px + 3, x + x1 + 1))):
                            problems.append(f"{n}'s wet part is on the bank or {t} at ({px}, {gy})")
                            break
                        continue
                    if t in BLOCKED and n not in IN_WATER:
                        problems.append(f"{n} stands in {t} at ({px}, {gy})")
                        break
                    near_door = any(abs(px - dx) <= 20 and abs(gy - dy) <= 4 for dx, dy, dn in ents if dn == n)
                    in_plaza = any(a[0] * 16 <= px <= a[2] * 16 and a[1] * 16 <= gy <= a[3] * 16
                                   for a in getattr(self, "plazas", []))
                    if t == self.path and n not in WALKABLE | IN_WATER and not near_door and s.height > 24 \
                            and not in_plaza:
                        problems.append(f"{n} blocks the path at ({px}, {gy})")
                        break
        # a jetty, wharf or bridge reaches out over water: its far end (bottom row) has water under it
        for n, s, x, b in self.objects:
            if n in {"jetty", "wharf", "bridge"}:
                box = s.getchannel("A").getbbox()
                if box and not any(is_wet(px, b - 2) for px in range(x + box[0], x + box[2])):
                    problems.append(f"{n} at ({x}, {b}) doesn't reach the water")
        # things that float (lily pads, a boat) are on the water all round, not half on the bank
        for n, s, x, b in self.objects:
            if n in AFLOAT:
                box = s.getchannel("A").getbbox()
                corners = [(x + box[0] + 1, b - s.height + box[1] + 1), (x + box[2] - 2, b - s.height + box[1] + 1),
                           (x + box[0] + 1, b - s.height + box[3] - 2), (x + box[2] - 2, b - s.height + box[3] - 2)]
                if not all(is_wet(*c) for c in corners):
                    problems.append(f"{n} at ({x}, {b}) isn't all on the water")
        boxes = [(n, x, b - min(s.height, 12), x + s.width, b) for n, s, x, b in self.objects
                 if n not in IN_WATER | WALKABLE]
        for i, p in enumerate(boxes):
            for q in boxes[i + 1:]:
                if p[1] < q[3] and q[1] < p[3] and p[2] < q[4] and q[2] < p[4]:
                    problems.append(f"{p[0]} at {p[1]} and {q[0]} at {q[1]} overlap at the base")
        for cx, cy in sorted(self.rails):
            corners = {self.terrain(cx + i, cy + j) for i in (0, 1) for j in (0, 1)}
            if corners & BLOCKED:
                problems.append(f"rail at tile ({cx}, {cy}) runs onto {'/'.join(sorted(corners & BLOCKED))}")
        return problems

    def draw_rails(self, im):
        sheet = T("mine/rails.png")
        def joins(c):
            return c in self.rails or not (0 <= c[0] < self.cols and 0 <= c[1] < self.rows)  # runs on off the map
        for cx, cy in self.rails:
            i = sum(b for b, (dx, dy) in zip((1, 2, 4, 8), ((0, -1), (1, 0), (0, 1), (-1, 0)))
                    if joins((cx + dx, cy + dy)))
            im.alpha_composite(sheet.crop((i % 4 * 16, i // 4 * 16, i % 4 * 16 + 16, i // 4 * 16 + 16)),
                               (cx * 16, cy * 16))

    @staticmethod
    def bases(n, s):
        if n in BASES:
            return BASES[n]
        a = s.getchannel("A")
        cols = [i for i in range(s.width) if any(a.getpixel((i, s.height - 1 - k)) for k in range(2))]
        return [(cols[0], cols[-1], 0, "land")] if cols else []

    def fences(self, im, gates=()):
        """Fence cells (tile coords) drawn from the auto-join sheet; gate cells join but aren't drawn."""
        sheet = T("burning/fence.png" if self.base == "ash_grass" else "fields/fence.png")
        joins = self.fence | set(gates) | self.gates
        for cx, cy in sorted(self.fence, key=lambda c: c[1]):
            i = sum(b for b, (dx, dy) in zip((1, 2, 4, 8), ((0, -1), (1, 0), (0, 1), (-1, 0)))
                    if (cx + dx, cy + dy) in joins)
            im.alpha_composite(sheet.crop((i % 4 * 16, i // 4 * 16, i % 4 * 16 + 16, i // 4 * 16 + 16)),
                               (cx * 16, cy * 16))

    def render(self, people=(), gates=()):
        im, problems = self.ground()
        problems += self.check(im)
        flat = [o for o in self.objects if o[0] in WALKABLE - {"gate"} or o[0] == "lily_pads"]
        for n, s, x, b in flat:
            im.alpha_composite(s, (x, b - s.height))
        self.fences(im, gates)
        self.draw_rails(im)
        stand = [o for o in self.objects if o not in flat] + \
                [(n, T(p), x - T(p).width // 2, y) for n, p, x, y in people]
        ground = im.copy()
        for n, s, x, b in sorted(stand, key=lambda o: o[3]):
            im.alpha_composite(s, (x, b - s.height))
            for x0, x1, up, need in self.bases(n, s) if n in BASES else []:
                if need == "water":  # the bottom rows go under: the water shows through, foam on top
                    y0 = b - up - WATERLINE
                    im.paste(ground.crop((x + x0, y0, x + x1 + 1, b - up)), (x + x0, y0))
                    foam = [NAMED["bone"] + (255,), NAMED["ice"] + (255,)]
                    for px in range(x + x0 - 1, x + x1 + 2):
                        im.putpixel((px, y0), foam[px % 2])
        return im, problems

def char(n, d="south"):
    return f"hearthvale/characters/{n}_{d}.png"

def fields():
    s = Scene("grass")
    s.routes = [([(0, 8), (30, 8)], 2),             # the road from Hearthvale, east to the woods
                ([(14, 8), (14, 6)], 2),            # up to the barn door
                ([(23, 9), (23, 12)], 1)]           # down to the pasture gate
    s.areas = [("crops", lambda x, y: 2 <= x <= 11 and 11 <= y <= 17)]
    s.put("barn", "fields/barn.png", 192, 96)
    s.put("hay_bale", "fields/hay_bale.png", 280, 96)
    s.put("hay_bale", "fields/hay_bale.png", 160, 92)
    s.put("pine_tree", "woods/pine_tree.png", 40, 80)
    s.put("oak_tree", "oak_tree.png", 400, 90)
    s.put("scarecrow", "fields/scarecrow.png", 96, 232)
    for x, y in ((40, 210), (150, 262)):
        s.put("wheat", "fields/wheat.png", x, y)
    s.put("gate", "fields/gate.png", 352, 192)
    s.fence = {(x, 11) for x in range(19, 29) if x not in (22, 23)} | {(19, y) for y in range(12, 17)} | \
              {(28, y) for y in range(12, 17)}
    s.put("cow", "hearthvale/cow.png", 320, 240)
    s.put("cow", "hearthvale/cow.png", 400, 226)
    s.put("crow", "fields/crow.png", 150, 210)
    s.put("field_rat", "fields/field_rat.png", 60, 236)
    s.put("signpost", "hearthvale/signpost.png", 300, 120)
    return s.render(people=[("hero", char("hero", "east"), 120, 150), ("pip", char("pip", "east"), 96, 150),
                            ("farmer", char("farmer"), 372, 230)], gates={(22, 11), (23, 11)})

def woods():
    s = Scene("forest")
    s.routes = [([(0, 9), (11, 9), (11, 4), (30, 4)], 2),   # west from the fields, north-east to the river
                ([(20, 5), (20, 17)], 2)]                    # south to the boar chief's hollow (off screen)
    trees = [(0, 64), (34, 70), (64, 56), (100, 60), (130, 40), (226, 40), (270, 48), (320, 36), (380, 44),
             (440, 50), (0, 220), (20, 270), (70, 250), (110, 274), (380, 200), (430, 230), (400, 274),
             (450, 160), (250, 120), (124, 124), (230, 274), (60, 130)]
    for i, (x, b) in enumerate(trees):
        s.put("pine_tree" if i % 3 else "oak_tree", "woods/pine_tree.png" if i % 3 else "oak_tree.png", x, b)
    for n, x, b in (("stump", 186, 214), ("log", 270, 210), ("mushrooms", 150, 220), ("fern", 300, 160),
                    ("fern", 200, 180), ("mushrooms", 350, 120), ("bush", 120, 200), ("rock", 360, 250)):
        s.put(n, f"woods/{n}.png" if n in ("stump", "log", "mushrooms", "fern") else
              "objects/rock.png" if n == "rock" else f"hearthvale/{n}.png", x, b)
    s.put("boar", "woods/boar.png", 220, 140)
    s.put("boar", "woods/boar.png", 136, 238)
    s.put("boar_chief", "woods/boar_chief.png", 350, 272)
    return s.render(people=[("hero", char("hero", "east"), 60, 160), ("pip", char("pip", "east"), 36, 160)])

def river():
    s = Scene("grass")
    s.routes = [([(0, 8), (13, 8)], 2), ([(19, 8), (30, 8)], 2),   # the road, either side of the bridge
                ([(13, 6), (13, 8)], 1),                           # mill door to the road
                ([(5, 9), (5, 12)], 1)]                            # road to the jetty
    river = lambda x, y: 15 <= x <= 17 or (y >= 14 and x <= 17)
    s.areas = [("water", river), ("sand", lambda x, y: 6 <= x <= 9 and 16 <= y <= 17)]
    s.put("mill", "river/mill.png", 176, 101)       # walls on the bank, wheel in the river
    s.put("bridge", "river/bridge.png", 208, 153)
    s.put("jetty", "river/jetty.png", 64, 230)
    s.put("rowboat", "river/rowboat.png", 30, 248)
    for x, b in ((280, 232), (306, 196), (290, 128), (194, 120)):
        s.put("reeds", "river/reeds.png", x, b)
    for x, b in ((232, 210), (250, 90), (40, 270)):
        s.put("lily_pads", "river/lily_pads.png", x, b)
    s.put("river_crab", "river/river_crab.png", 112, 270)
    s.put("eel", "river/eel.png", 222, 262)
    s.put("oak_tree", "oak_tree.png", 360, 120)
    s.put("pine_tree", "woods/pine_tree.png", 420, 110)
    s.put("pine_tree", "woods/pine_tree.png", 30, 80)
    s.put("rock", "objects/rock.png", 330, 220)
    return s.render(people=[("hero", char("hero", "west"), 340, 150), ("pip", char("pip", "west"), 364, 150)])

def darken(im, lights, radius=56, unlit=lambda x, y: False):
    """Night in the palette: every pixel steps down its ramp, one step beyond `radius` of a light, two beyond
    twice that (dithered over a few pixels at each edge), so a lit place stays in the palette. Pixels where
    unlit(x, y) is true always take two steps (the tops of walls)."""
    from palette import RAMPS
    down = {}
    for ramp in RAMPS.values():
        cols = [NAMED[n] for n, _ in ramp]
        for i, c in enumerate(cols):
            down[c] = [cols[max(0, i - k)] for k in range(3)]
    out = im.copy()
    for y in range(im.height):
        for x in range(im.width):
            p = im.getpixel((x, y))
            d = min(((x - lx) ** 2 + (y - ly) ** 2) ** 0.5 for lx, ly in lights) if lights else 1e9
            d += 3 if (x + y) % 2 else -3  # dither the edges of the light
            k = 2 if unlit(x, y) else 0 if d < radius else 1 if d < 2 * radius else 2
            if k and p[:3] in down:
                out.putpixel((x, y), down[p[:3]][k] + (255,))
    return out

def mine_outside():
    s = Scene("grass")
    s.routes = [([(15, 17), (15, 9)], 2)]            # the north road from Hearthvale, up to the tunnel
    s.areas = [("hill", lambda x, y: y <= 6 or (11 <= x <= 20 and y <= 7) or (x <= 4 and y <= 9))]
    s.put("mine_entrance", "mine/mine_entrance.png", 216, 144)
    for x, b in ((196, 150), (284, 150)):
        s.put("lantern", "mine/lantern.png", x, b)
    s.put("mine_cart", "mine/mine_cart.png", 300, 200)
    s.put("rubble", "mine/rubble.png", 180, 186)
    s.put("ore_rock", "mine/ore_rock.png", 120, 150)
    for x, b in ((150, 80), (330, 70), (200, 110), (90, 210), (380, 240), (60, 40)):
        s.put("rock", "objects/rock.png", x, b)
    for x, b in ((20, 70), (60, 100), (400, 80), (440, 120), (30, 250), (420, 200), (110, 50), (340, 40),
                 (240, 40), (280, 90), (180, 70)):
        s.put("pine_tree", "woods/pine_tree.png", x, b)
    s.put("signpost", "hearthvale/signpost.png", 216, 230)
    return s.render(people=[("hero", char("hero", "north"), 232, 220), ("pip", char("pip", "north"), 262, 236)])

def mine():
    s = Scene("rock")
    floor = lambda x, y: (3 <= x <= 26 and 3 <= y <= 10) or (13 <= x <= 17 and y >= 10) or \
        (x >= 26 and 5 <= y <= 8) or (5 <= x <= 8 and y <= 3)
    s.areas = [("mine_floor", floor)]
    s.rails = {(15, y) for y in range(6, ROWS)} | {(x, 6) for x in range(7, 15)}  # in from the south, west to a buffer
    s.put("cart", "mine/mine_cart.png", 120, 112)
    for x, b in ((80, 100), (60, 150)):
        s.put("ore_rock", "mine/ore_rock.png", x, b)
    s.put("support", "mine/support.png", 224, 232)
    for x, b in ((212, 214), (264, 214), (100, 80), (380, 80), (300, 160)):
        s.put("lantern", "mine/lantern.png", x, b)
    for n, x, b in (("rubble", 330, 120), ("rubble", 180, 160), ("scrap", 350, 166), ("crate", 404, 110),
                    ("barrel", 420, 110)):
        s.put(n, f"mine/{n}.png" if n in ("rubble", "scrap") else f"hearthvale/{n}.png", x, b)
    s.put("rust_golem", "mine/rust_golem.png", 376, 160)
    s.put("slime", "mine/slime.png", 290, 120)
    s.put("bat", "mine/bat.png", 180, 90)
    s.put("bat", "mine/bat.png", 250, 76)
    im, problems = s.render(people=[("hero", char("hero", "north"), 240, 200), ("pip", char("pip", "north"), 262, 214)])
    lights = [(x + 10, b - 20) for n, sp, x, b in s.objects if n == "lantern"] + [(355, 158)]
    return darken(im, lights, unlit=lambda x, y: s.terrain((x + 8) // 16, (y + 8) // 16) == "rock"), problems

def wyrmwood():
    s = Scene("wyrm_floor", path="trail")
    s.routes = [([(0, 11), (9, 11), (9, 7), (21, 7), (21, 3), (30, 3)], 1)]   # in from Boarback Woods, on east
    s.areas = [("bog", lambda x, y: x >= 21 and y >= 10), ("rot", lambda x, y: x <= 6 and y <= 7),
               ("rot", lambda x, y: 11 <= x <= 13 and 14 <= y)]
    for i, (x, b) in enumerate([(0, 60), (40, 40), (150, 50), (190, 70), (260, 40), (90, 240), (40, 270),
                                (180, 274), (430, 110), (250, 90), (440, 36), (120, 100), (380, 36)]):
        n = ("twisted_tree", "wyrm_tree")[i % 2]
        s.put(n, f"wyrmwood/{n}.png", x, b)
    for x, b in ((216, 182), (264, 182), (200, 214), (280, 214), (240, 236)):   # the stone circle
        s.put("standing_stone", "wyrmwood/standing_stone.png", x, b)
    for n, x, b in (("eyes_bush", 70, 210), ("eyes_bush", 410, 150), ("roots", 120, 160), ("thorns", 330, 150),
                    ("thorns", 160, 220), ("glow_mushrooms", 300, 210), ("glow_mushrooms", 30, 170),
                    ("glow_mushrooms", 236, 140)):
        s.put(n, f"wyrmwood/{n}.png", x, b)
    s.put("wisp", "wyrmwood/wisp.png", 380, 220)
    s.put("wisp", "wyrmwood/wisp.png", 430, 250)
    s.put("rot_wolf", "wyrmwood/rot_wolf.png", 360, 150)
    s.put("thorn_beast", "wyrmwood/thorn_beast.png", 50, 120)
    return s.render(people=[("hero", char("hero", "east"), 100, 186), ("pip", char("pip", "east"), 76, 186)])

def irondoor():
    """Night: the Wyrmwood trail ends at a door in the cliff. Curators come out; you watch from the bush."""
    s = Scene("grass")
    s.routes = [([(15, 17), (15, 12), (14, 12), (14, 9)], 1)]   # the trail in from the Wyrmwood, up to the door
    s.areas = [("hill", lambda x, y: y <= 6 or (10 <= x <= 19 and y <= 7) or (x >= 26 and y <= 8))]
    s.put("iron_door", "irondoor/iron_door.png", 196, 144)
    for i, (x, b) in enumerate([(0, 150), (40, 190), (10, 262), (80, 274), (400, 170), (440, 210), (380, 274),
                                (330, 140), (110, 140), (440, 150)]):
        n = ("wyrm_tree", "twisted_tree")[i % 2]
        s.put(n, f"wyrmwood/{n}.png", x, b)
    s.put("hiding_bush", "irondoor/hiding_bush.png", 270, 214)
    s.put("thorns", "wyrmwood/thorns.png", 150, 230)
    s.put("roots", "wyrmwood/roots.png", 300, 250)
    s.put("standing_stone", "wyrmwood/standing_stone.png", 120, 200)
    cur = lambda n, d: f"irondoor/characters/{n}_{d}.png"
    people = [("curator", cur("curator", "south"), 222, 168), ("curator_guard", cur("curator_guard", "south-east"), 200, 178),
              ("curator_guard", cur("curator_guard", "south-west"), 252, 180),
              ("hero", char("hero", "north-west"), 290, 204), ("pip", char("pip", "north-west"), 306, 206)]
    im, problems = s.render(people=people)
    lights = [(214, 105), (230, 140), (206, 150), (258, 152)]   # the door's lights and the guards' rods
    return darken(im, lights, radius=22), problems

def wall_faces(s, face, x0, x1, bottom, skip=()):
    """Wall fronts along a north wall: 16 px columns standing on the floor below the wall top."""
    for x in range(x0, x1, 16):
        if not any(a <= x < b for a, b in skip):
            s.put("wall_face", f"objects/{face}.png", x, bottom)

def corridor():
    """The Long Corridor: one white hall running east to a sealed door. Nothing else in it."""
    s = Scene("lab_top")
    s.areas = [("lab_floor", lambda x, y: x <= 26 and 6 <= y <= 11)]
    wall_faces(s, "lab_face", 0, 416, 128)
    s.put("sealed_door", "corridor/sealed_door.png", 384, 128)
    return s.render(people=[("hero", char("hero", "east"), 140, 160), ("pip", char("pip", "east"), 116, 164)])

def step_down(im, k=1):
    """Every pixel k steps down its ramp (darker), staying in the palette."""
    from palette import RAMPS
    down = {}
    for ramp in RAMPS.values():
        cols = [NAMED[n] for n, _ in ramp]
        for i, c in enumerate(cols):
            down[c] = cols[max(0, i - k)]
    out = im.copy()
    out.putdata([down.get(p[:3], p[:3]) + (p[3],) for p in im.getdata()])
    return out

def dome_view(w, h):
    """The dome from far above: earlier areas at a quarter size, one step darker, glass glints across."""
    from recolour import nearest
    tiles = [[woods, burning, fields], [wyrmwood, mine_outside, river]]
    world = Image.new("RGBA", (360, 136))
    for r, row in enumerate(tiles):
        for c, f in enumerate(row):
            world.alpha_composite(f()[0].convert("RGBA").reduce(4), (c * 120, r * 68))
    left = (360 - w) // 2
    world = world.crop((left, 34, left + w, 34 + h))
    world.putdata([nearest(p[:3]) + (255,) for p in world.getdata()])
    world = step_down(world)
    for x0 in (30, 44, 200, 212, 330):   # diagonal glints on the glass
        for i in range(h):
            if 0 <= x0 + i // 2 < w and (i // 3) % 4 != 3:
                world.putpixel((x0 + i // 2, i), NAMED["dusk"] + (255,))
    return world

def ring():
    """Observation Ring: a dark walkway along a long floor window; the dome, and everything you knew, below."""
    s = Scene("ring_top")
    s.areas = [("ring_floor", lambda x, y: 6 <= y), ("ring_top", lambda x, y: 3 <= x <= 27 and y >= 12)]
    wall_faces(s, "ring_face", 0, 480, 128)
    for x in (60, 196, 332):
        s.put("console", "ring/console.png", x, 136)
    for x in (24, 156, 292, 420):
        s.put("planter", "ring/planter.png", x, 136)
    for x in (100, 260):
        s.put("bench", "ring/bench.png", x, 170)
    s.put("viewer", "ring/viewer.png", 372, 176)
    s.put("security_drone", "ring/security_drone.png", 440, 152)
    im, problems = s.render(people=[("hero", char("hero", "south"), 200, 174), ("pip", char("pip", "south"), 224, 174)])
    view = dome_view(26 * 16 - 4 * 16 - 4, VH - 194)
    im.alpha_composite(view, (4 * 16 + 2, 194))
    return im, problems

def uchar(n, d="south"):
    return f"undercroft/characters/{n}_{d}.png"

def undercroft():
    """The Undercroft: the Discards' camp in a wide maintenance tunnel, a side tunnel north, warm bulbs."""
    s = Scene("under_top")
    s.areas = [("under_floor", lambda x, y: 6 <= y or (13 <= x <= 16 and y <= 6))]
    wall_faces(s, "under_face", 0, 480, 128, skip=[(208, 256)])
    for x in (16, 136, 296, 400):
        s.put("pipe_valve", "undercroft/pipe_valve.png", x, 128)
    for n, x, b in [("scrap_teepee", 20, 200), ("scrap_teepee_blue", 70, 236), ("scrap_teepee", 24, 262),
                    ("shop_stall", 156, 176), ("oil_drum_fire", 236, 214), ("scrap_pile", 120, 250),
                    ("scrap_pile", 300, 150), ("hay_crate", 352, 196), ("hay_crate", 440, 250)]:
        s.put(n, f"undercroft/{n}.png", x, b)
    for x, b in ((104, 168), (264, 160), (420, 168), (150, 262)):
        s.put("work_lamp", "undercroft/work_lamp.png", x, b)
    for x, b in ((380, 230), (420, 210), (330, 258)):
        s.put("cow", "hearthvale/cow.png", x, b)
    people = [("hero", char("hero", "east"), 232, 250), ("pip", char("pip", "east"), 208, 254),
              ("seven", uchar("seven", "west"), 262, 248), ("discard_trader", uchar("discard_trader"), 172, 186),
              ("discard_elder", uchar("discard_elder", "east"), 216, 206), ("discard_kid", uchar("discard_kid", "west"), 316, 220)]
    im, problems = s.render(people=people)
    lights = [(x + 8, b - 28) for n, sp, x, b in s.objects if n == "work_lamp"] + [(252, 196)]
    return darken(im, lights, radius=60), problems

def vats_room():
    """The Vats: rows of cloning tanks along the wall, glow conduits on the floor, Hilde's tank by the terminal."""
    s = Scene("vat_top")
    s.areas = [("vat_floor", lambda x, y: 6 <= y)]
    wall_faces(s, "vat_face", 0, 480, 128)
    for i, (n, x) in enumerate([("vat_hero", 16), ("vat_bram", 56), ("vat", 96), ("vat_farmer", 136), ("vat_broken", 176),
                                ("vat_hero", 296), ("vat_bram", 336), ("vat_farmer", 376), ("vat_hero", 416)]):
        s.put(n, f"vats/{n}.png", x, 140)
    s.put("vat_hilde", "vats/vat_hilde.png", 232, 156)
    s.put("terminal", "vats/terminal.png", 196, 168)
    for x in range(0, 480, 16):
        s.put("glow_pipe", "objects/glow_pipe.png", x, 176)
    for x, b in ((272, 168), (450, 170)):
        s.put("tube_bundle", "vats/tube_bundle.png", x, b)
    s.put("specimen_cart", "vats/specimen_cart.png", 120, 220)
    for n, x, b in [("failed_clone", 330, 230), ("clone_blob", 380, 250), ("failed_clone", 60, 262)]:
        s.put(n, f"vats/{n}.png", x, b)
    people = [("hero", char("hero", "north"), 236, 224), ("pip", char("pip", "north"), 212, 232),
              ("seven", uchar("seven", "north"), 262, 232)]
    im, problems = s.render(people=people)
    lights = [(x + 16, b - 24) for n, sp, x, b in s.objects if n.startswith("vat")]
    lights += [(x, 200) for x in range(32, 480, 96)]  # the conduits light the floor
    return darken(im, lights, radius=48), problems

def archive():
    """Archive of Iterations: rows of log shelves (one per earlier Hearthvale), light pillars, a reader."""
    s = Scene("arch_top")
    s.areas = [("arch_floor", lambda x, y: 3 <= y)]
    wall_faces(s, "arch_face", 0, 480, 80)
    rows = [(92, range(4, 460, 36), (4, 9), (2, 11)),       # against the wall
            (176, [20, 56, 92, 128, 316, 352, 388, 424], (), (5,))]   # a free-standing row, gap in the middle
    for b, xs, pillars, dead in rows:
        for i, x in enumerate(xs):
            if i in pillars:                     # light pillars break the wall row into aisles
                s.put("light_pillar", "archive/light_pillar.png", x + 8, b - 4)
                continue
            n = "log_shelf_empty" if i in dead else "log_shelf"
            s.put(n, f"archive/{n}.png", x, b)
    s.put("log_reader", "archive/log_reader.png", 228, 196)
    s.put("archive_terminal", "archive/archive_terminal.png", 40, 236)
    s.put("cube_crate", "archive/cube_crate.png", 400, 232)
    s.put("cube_crate", "archive/cube_crate.png", 160, 262)
    s.put("archive_sentry", "archive/archive_sentry.png", 360, 252)
    s.put("archive_sentry_big", "archive/archive_sentry_big.png", 420, 266)
    people = [("hero", char("hero", "north"), 236, 236), ("pip", char("pip", "north"), 212, 242),
              ("seven", uchar("seven", "north"), 262, 242), ("hilde", char("hilde", "north"), 286, 248)]
    im, problems = s.render(people=people)
    lights = [(x + 16, b - 30) for n, sp, x, b in s.objects if n == "log_shelf"]
    lights += [(x + 8, b - 20) for n, sp, x, b in s.objects if n == "light_pillar"]
    lights += [(244, 176), (56, 220), (416, 216), (176, 246)]   # the reader, the terminal's screen, the cube crates
    return darken(im, lights, radius=44), problems

def surface():
    """The Surface: out of the hatch onto pale frozen ground, a trail east toward the Spire, an ice sheet."""
    s = Scene("frost", path="frost_trail")
    s.routes = [([(3, 8), (3, 10), (17, 10), (17, 6), (30, 6)], 1)]
    s.areas = [("ice", lambda x, y: x >= 20 and y >= 11), ("ice", lambda x, y: 8 <= x <= 13 and 13 <= y)]
    s.put("hull_hatch", "surface/hull_hatch.png", 28, 128)
    for n, x, b in [("alien_rock_tall", 120, 90), ("alien_rock_tall", 400, 60), ("alien_rock", 200, 80),
                    ("alien_rock", 64, 252), ("alien_rock", 330, 140), ("crystal_plant", 240, 130),
                    ("crystal_plant", 20, 268), ("crystal_plant", 440, 140), ("frost_fern", 12, 236),
                    ("frost_fern", 300, 70), ("frost_fern", 250, 250)]:
        s.put(n, f"surface/{n}.png", x, b)
    for x, b in ((90, 140), (236, 214), (360, 100), (230, 40), (40, 200), (470, 110)):
        s.put("crystal_plant_small", "surface/crystal_plant_small.png", x, b)
    s.put("frost_thing", "surface/frost_thing.png", 360, 170)
    s.put("frost_thing_big", "surface/frost_thing_big.png", 276, 196)
    people = [("hero", char("hero", "east"), 120, 170), ("pip", char("pip", "east"), 96, 172),
              ("seven", uchar("seven", "east"), 72, 168), ("hilde", char("hilde", "east"), 144, 172)]
    return s.render(people=people)

def burning():
    """Hearthvale's street at night, on fire: area 1's layout in ember and ink."""
    s = Scene("ash_grass", path="ash_path")
    s.routes = [([(0, 9), (30, 9)], 2), ([(18, 0), (18, 9)], 2), ([(5, 10), (5, 12)], 1), ([(26, 10), (26, 16)], 1)]
    s.areas = [("dark_water", lambda x, y: y >= 14 and x <= 10)]
    for n, x, b in [("ruin_cottage", 0, 142), ("barrel", 66, 142), ("inn", 86, 142), ("lamp_post", 168, 142),
                    ("mayors_hall", 186, 142), ("quest_board", 312, 140), ("ruin_cottage", 348, 142),
                    ("smithy", 414, 142), ("well", 232, 214), ("market_stall", 136, 214), ("charred_beams", 104, 210),
                    ("teepee_red", 336, 262), ("teepee_blue", 250, 236), ("fire_pit", 340, 222),
                    ("drying_rack", 300, 262), ("bush", 184, 236), ("elders_lodge", 384, 262)]:
        s.put(n, f"burning/{n}.png", x, b)
    for x, b in ((100, 98), (132, 70), (360, 100), (420, 92), (22, 110), (284, 222), (360, 236), (200, 100)):
        s.put("fire", "burning/fire.png", x, b)
    for x, b in ((80, 60), (430, 52), (150, 40), (240, 30), (16, 70)):
        s.put("smoke", "burning/smoke.png", x, b)
    for x, b in ((62, 200), (180, 196), (400, 160)):
        s.put("fire_small", "burning/fire_small.png", x, b)
    s.put("purge_drone", "burning/purge_drone.png", 280, 120)
    s.put("purge_drone", "burning/purge_drone.png", 40, 240)
    s.put("jetty", "burning/jetty.png", 64, 230)  # the mock is smaller than the town: a jetty, not the town's wharf
    people = [("hero", char("hero", "west"), 236, 172), ("pip", char("pip", "west"), 256, 178),
              ("bram", char("bram", "east"), 210, 172),
              ("curator_guard", "irondoor/characters/curator_guard_west.png", 452, 180)]
    im, problems = s.render(people=people)
    lights = [(x + 16, b - 14) for n, sp, x, b in s.objects if n.startswith("fire")]
    return darken(im, lights, radius=44), problems

HEARTHVALE_PROPS = [("cottage_blue", 0, 142), ("barrel", 66, 142), ("inn", 86, 142), ("lamp_post", 168, 142),
    ("mayors_hall", 186, 142), ("lamp_post", 268, 142), ("quest_board", 312, 140),
    ("cottage_red", 348, 142), ("smithy", 414, 142), ("well", 232, 214), ("market_stall", 136, 214),
    ("crate", 114, 214), ("signpost", 104, 192), ("flowers", 40, 200), ("bush", 184, 236),
    ("teepee_red", 336, 262), ("teepee_blue", 250, 236), ("fire_pit", 340, 222),
    ("drying_rack", 300, 262), ("training_dummy", 176, 262), ("cow", 196, 258), ("elders_lodge", 384, 262)]
HEARTHVALE_PEOPLE = [("hero", "south", 300, 168), ("pip", "west", 322, 168), ("bram", "south", 140, 172),
    ("hilde", "east", 100, 168), ("wenna", "south", 380, 214), ("gorrin", "south", 226, 168),
    ("guard", "south", 200, 172), ("farmer", "east", 40, 172)]

def hearthvale(ox=0, oy=0, cols=COLS, rows=ROWS):
    """The mock screen, or (with an offset in tiles and a bigger size) the game's town map built round it."""
    w, h = (VW, VH) if (cols, rows) == (COLS, ROWS) else (cols * 16, rows * 16)
    s = Scene("grass", cols=cols, rows=rows, w=w, h=h)
    east = cols if ox else 30
    s.routes = [([(0, 9 + oy), (east, 9 + oy)], 2),          # the main street, west to Millrun, east to the fields
                ([(18 + ox, 0), (18 + ox, 9 + oy)], 2),      # north to the old mine
                ([(5 + ox, 10 + oy), (5 + ox, 12 + oy)], 1),  # down to the pond's jetty
                ([(26 + ox, 10 + oy), (26 + ox, 16 + oy)], 1)]  # to the elder's lodge door
    s.areas = [("water", lambda x, y: y >= 14 + oy and x <= 10 + ox)]
    px, py = ox * 16, oy * 16
    for n, x, b in HEARTHVALE_PROPS:
        s.put(n, f"hearthvale/{n}.png", x + px, b + py)
    s.put("jetty", "river/jetty.png", 64 + px, 230 + py)
    s.put("oak_tree", "oak_tree.png", 456 + px, 200 + py)
    people = [(n, char(n, d), x + px, y + py) for n, d, x, y in HEARTHVALE_PEOPLE]
    return s, people

def hearthvale_mock():
    s, people = hearthvale()
    return s.render(people=people)

# The game's town: the mock in the middle of a bigger clearing, ringed by trees.
TOWN = dict(ox=9, oy=7, cols=48, rows=30)

def hearthvale_town():
    s, people = hearthvale(**TOWN)
    ox, oy = TOWN["ox"], TOWN["oy"]
    pond = lambda x, y: ((x - ox - 2) / 9.5) ** 2 + ((y - oy - 19) / 5.5) ** 2 <= 1 and y >= oy + 14
    s.areas = [("water", pond)]
    rng = random.Random(7)
    sprites = {"oak_tree": "oak_tree.png", "pine_tree": "woods/pine_tree.png", "bush": "hearthvale/bush.png"}
    inner = (ox * 16, oy * 16 + 24, (ox + 30) * 16, (oy + 17) * 16)  # the mock's screen, left as it is
    on_path = {v for r, w in s.routes for v in route_vertices(r, w)}
    for _ in range(3000):
        n = rng.choice(["oak_tree", "oak_tree", "pine_tree", "bush"])
        spr = T(sprites[n])
        x, b = rng.randrange(-8, s.w - spr.width + 8), rng.randrange(spr.height // 2, s.h + 12)
        cx = x + spr.width // 2
        # trees thicken towards the map's edge: none inside the town, a wood at the rim
        gap = max(inner[0] - cx, cx - inner[2], inner[1] - b, b - inner[3] - 24, 0)
        if rng.random() > min(gap / 96, 1) * 0.8:
            continue
        cells = {((x + dx) // 16 + i, (b + dy) // 16 + j) for dx in (0, spr.width) for dy in (-24, 0)
                 for i in (-1, 0, 1) for j in (0, 1)}
        if cells & on_path or any(pond(*c) for c in cells):
            continue
        top = b - min(spr.height, 12)  # the same base boxes check() compares
        if any(x < X + o.width and X < x + spr.width and top < B and B - min(o.height, 12) < b
               for _, o, X, B in s.objects):
            continue
        s.put(n, sprites[n], x, b)
    return s, people

if __name__ == "__main__":
    bad = 0
    for name in sys.argv[1:] or ("hearthvale_mock", "fields", "woods", "river", "mine_outside", "mine", "wyrmwood", "irondoor", "burning", "corridor", "ring", "undercroft", "vats_room", "archive", "surface"):
        im, problems = globals()[name]()
        scale(im, 2).save(os.path.join(OUT, f"{name.removesuffix('_mock').replace('_', '-')}-mock.png"))
        for p in problems:
            print(f"{name}: {p}")
        bad += len(problems)
        print(f"{name}: {'ok' if not problems else f'{len(problems)} problems'}")
    sys.exit(1 if bad else 0)
