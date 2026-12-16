"""The Observation Ring's own pictures, drawn in code from sprites and maps that already exist (no PixelLab).

python3 tools/art/ring.py     -> assets/textures/ring/{dome,flash_dome,hatch,hatch_open,sentry_down}.png,
                                 assets/textures/corridor/sealed_door_open.png

Does not touch any other texture (build.py's `ring` area would ask PixelLab for sprites: don't run it for this).
- dome: the strip of the dome seen through the ring's floor window: burnt Hearthvale's own map, a third of its size, with
  the valley running on from it (`land`), a step darker, with glints across the glass.
- flash_dome: the whole dome from above (480x270), the cut-in behind the window's talk.
- hatch / hatch_open: the maintenance hatch at the east end, shut (flat, drawn into the floor) and open (warm light).
- sentry_down: the security drone on its side where it fell.
- sealed_door_open: the corridor's end door with its leaves slid apart on the dark, laid over the shut one.
"""
import json, math, os, random
from PIL import Image, ImageDraw
from palette import NAMED as P
from recolour import nearest
from scale_sheet import T
from sheets import ROOT
from scenes import Scene, route_vertices, step_down

OUT = os.path.join(ROOT, "assets", "textures")
MAPS = os.path.join(ROOT, "assets", "maps")


def px(n):
    return P[n] + (255,)


def save(im, dst):
    path = os.path.join(OUT, dst)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    im.save(path)


# The dome's floor, in tiles: burnt Hearthvale's own map in the middle, and the land running on from it every way. The
# Millrun is west and the Fields east, as the signposts say; the mine's hill is north and the Wyrmwood south.
LAND = (168, 92)
TOWN = (54, 28)      # the town map's top-left tile
STREET = 18          # its street's top vertex row, and the columns its other roads leave by
NORTH_ROAD, SOUTH_ROAD = 33, 17


def noise(seed, cell):
    """Smooth noise over the land (one value a tile), from 0 to 1."""
    rng = random.Random(seed)
    w, h = LAND[0] // cell + 2, LAND[1] // cell + 2
    im = Image.new("L", (w, h))
    im.putdata([rng.randrange(256) for _ in range(w * h)])
    big = im.resize((w * cell, h * cell), Image.BICUBIC)
    return lambda x, y: big.getpixel((min(int(x), w * cell - 1), min(int(y), h * cell - 1))) / 255


def ease(v):
    v = min(max(v, 0), 1)
    return v * v * (3 - 2 * v)


def land():
    """The whole valley as one picture at full size. Each kind of ground is drawn over all of it, and they are mixed by
    how far a spot is from the town (ash), how far south (the Wyrmwood), so nothing has an edge (Henry 2026-12-16:
    the maps stitched side by side looked rough)."""
    cols, rows = LAND
    tx, ty = TOWN
    rough, fine = noise(5, 9), noise(8, 4)
    street = ty + STREET

    def wobble(y):   # it runs straight where the road crosses
        y = street + math.copysign(max(abs(y - street) - 7, 0), y - street)
        return round(2.2 * math.sin(y / 7) + 1.3 * math.sin(y / 3.1))
    river = lambda x, y: 27 + wobble(y) <= x <= 31 + wobble(y) and not street - 1 <= y <= street + 3
    fields = [(123, 34, 133, 42), (137, 33, 149, 42), (124, 52, 136, 60), (141, 53, 152, 61)]
    crops = lambda x, y: any(a <= x <= c and b <= y <= d for a, b, c, d in fields)
    roads = [([(0, street), (cols, street)], 3), ([(tx + NORTH_ROAD, 0), (tx + NORTH_ROAD, street)], 2),
             ([(tx + SOUTH_ROAD, street), (tx + SOUTH_ROAD, rows)], 2)]

    def ground(base, path, areas=()):
        s = Scene(base, path=path, cols=cols, rows=rows, w=cols * 16, h=rows * 16)
        s.routes, s.areas = roads, list(areas)
        im, problems = s.ground()
        assert not problems, problems[:3]
        return im.convert("RGB")
    green = ground("grass", "dirt", [("water", river), ("crops", crops)])
    ash = ground("ash_grass", "ash_path")
    wyrm = ground("wyrm_floor", "trail", [("bog", lambda x, y: y > 66 and rough(x, y) > 0.68 and abs(x - tx - SOUTH_ROAD) > 4)])

    def burnt(x, y):
        """1 in and round the town, falling away to 0 over about fifteen tiles, further in some places than others."""
        dx, dy = max(tx - x, x - tx - 60, 0), max(ty - y, y - ty - 36, 0)
        return 1 - ease((math.hypot(dx, dy) - 1 + 9 * (rough(x, y) - 0.5) + 4 * (fine(x, y) - 0.5)) / 13)

    def wild(x, y):
        return ease((y - 68 + 12 * (rough(x, y) - 0.5) + 4 * (fine(x, y) - 0.5)) / 9)

    def mask(f):
        im = Image.new("L", (cols * 2, rows * 2))
        im.putdata([round(255 * f(x / 2, y / 2)) for y in range(rows * 2) for x in range(cols * 2)])
        return im.resize((cols * 16, rows * 16), Image.BICUBIC)
    im = Image.composite(wyrm, green, mask(wild))
    im = Image.composite(ash, im, mask(burnt)).convert("RGBA")
    # the Millrun goes on under the road, and the road goes over on its bridge (the tiles leave a gap there)
    x0 = (26 + wobble(street)) * 16
    bank = im.crop((x0, (street + 5) * 16, x0 + 96, (street + 6) * 16))
    for y in range(street - 3, street + 5):
        im.paste(bank, (x0, y * 16))
    im.alpha_composite(T("river/bridge.png"), (x0, street * 16 - 14))
    # the town itself, its ground and everything standing on it
    town = Image.open(os.path.join(MAPS, "burning", "ground.png")).convert("RGBA")
    data = json.load(open(os.path.join(MAPS, "burning.json")))
    things = []
    edge = Image.new("L", town.size, 255)   # its ground fades into the land's own ash over its last tile
    d = ImageDraw.Draw(edge)
    for i in range(16):
        d.rectangle((i, i, town.width - 1 - i, town.height - 1 - i), outline=i * 16)
    im.paste(town, (tx * 16, ty * 16), edge)
    for o in data["objects"]:
        spr = Image.open(os.path.join(ROOT, "assets", o["sprite"])).convert("RGBA")
        things.append((ty * 16 + town.height - o["y"], tx * 16 + o["x"], spr))
    # trees over all the rest: thick to the north and in the Wyrmwood, thin by the river and the Fields, and charred
    # where the ash is
    rng = random.Random(21)
    kinds = {"green": ["hearthvale/bush.png", "woods/pine_tree.png", "oak_tree.png", "oak_tree.png"],
             "burnt": ["burning/oak_tree.png", "burning/pine_tree.png", "burning/oak_tree.png", "burning/bush.png"],
             "wyrm": ["wyrmwood/wyrm_tree.png", "wyrmwood/twisted_tree.png", "wyrmwood/wyrm_tree.png"]}
    s = Scene("grass", cols=cols, rows=rows)
    road = {v for r, w in roads for v in route_vertices(r, w)}
    taken = set()
    for _ in range(26000):
        x, y = rng.uniform(0, cols), rng.uniform(1, rows)
        cx, cy = int(x), int(y)
        if tx - 1 <= x <= tx + 61 and ty - 1 <= y <= ty + 37:
            continue
        near = [(cx + i, cy + j) for i in (-1, 0, 1, 2) for j in (-2, -1, 0, 1)]
        if any(c in road or river(*c) or crops(*c) for c in near) or any((cx + i, cy + j) in taken for i in (0, 1) for j in (0,)):
            continue
        w, b = wild(x, y), burnt(x, y)
        thick = 0.10 + 0.5 * ease((34 - y) / 26) + 0.5 * w + 0.22 * ease((rough(x, y) - 0.5) * 4)
        if rng.random() > thick:
            continue
        kind = "burnt" if rng.random() < ease((b - 0.25) * 2) else "wyrm" if rng.random() < w else "green"
        spr = T(rng.choice(kinds[kind]))
        taken |= {(cx, cy), (cx + 1, cy)}
        things.append((round(y * 16), round(x * 16) - spr.width // 2, spr))
    layer = Image.new("RGBA", im.size)
    for b, x, spr in sorted(things, key=lambda t: t[0]):
        layer.paste(spr, (x, b - spr.height), spr)
    im.alpha_composite(layer)
    return im


def seen(im, k):
    """`im` a kth of its size, in the palette and a step darker: it is a long way down, through glass."""
    im = im.resize((im.width // k, im.height // k), Image.BOX)
    im.putdata([nearest(p[:3]) + (255,) for p in im.getdata()])
    return step_down(im)


def glints(im, xs, step=2):
    w, h = im.size
    for x0 in xs:
        for i in range(h):
            x = x0 + i // step
            if 0 <= x < w and (i // 3) % 4 != 3:
                im.putpixel((x, i), px("dusk"))


def dome(valley):
    """800x96: the strip of the valley under the ring's walkway (the window is cells 3..52 of the ring, 6 rows tall),
    the burnt street along the middle of it."""
    w = seen(valley, 3)
    x, y = (TOWN[0] + 30) * 16 // 3, (TOWN[1] + 15) * 16 // 3
    im = w.crop((x - 400, y - 48, x + 400, y + 48))
    glints(im, (60, 150, 330, 470, 610, 720))
    save(im, "ring/dome.png")


def flash_dome(valley):
    """The whole dome from above, a bowl of land in the dark, its glass catching light; one pale grid across it."""
    im = Image.new("RGBA", (480, 270), px("ink"))
    d = ImageDraw.Draw(im)
    for y in range(0, 270, 3):   # the dark round it, a faint dither of night
        for x in range((y // 3) % 2 * 2, 480, 4):
            d.point((x, y), fill=px("night"))
    w = seen(valley, 6)
    cx, cy = 240, 135
    # the bowl: an ellipse cut from the valley, its rim in steel and its glass in pale glints
    mask = Image.new("L", (480, 270), 0)
    ImageDraw.Draw(mask).ellipse((cx - 214, cy - 112, cx + 214, cy + 112), fill=255)
    layer = Image.new("RGBA", (480, 270), px("ink"))
    x, y = (TOWN[0] + 30) * 16 // 6, (TOWN[1] + 18) * 16 // 6
    layer.paste(w, (cx - x, cy - y))
    im.paste(layer, (0, 0), mask)
    d = ImageDraw.Draw(im)
    d.ellipse((cx - 214, cy - 112, cx + 214, cy + 112), outline=px("slate"), width=2)
    d.ellipse((cx - 218, cy - 116, cx + 218, cy + 116), outline=px("shadow"), width=1)
    d.arc((cx - 200, cy - 100, cx + 200, cy + 100), 200, 250, fill=px("mist"), width=2)   # the glass catching the light
    d.arc((cx - 200, cy - 100, cx + 200, cy + 100), 262, 280, fill=px("ice"), width=1)
    d.arc((cx - 200, cy - 100, cx + 200, cy + 100), 20, 40, fill=px("dusk"), width=2)
    for x in range(cx - 190, cx + 190, 38):   # the faint grid the sky shows at dusk, seen from outside
        for y in range(cy - 100 + abs(x - cx) // 14, cy + 100 - abs(x - cx) // 14, 2):
            d.point((x, y), fill=px("dusk"))
    # window frame: dark mullions at the edges, as if looked at through the floor
    d.rectangle((0, 0, 479, 5), fill=px("shadow"))
    d.rectangle((0, 264, 479, 269), fill=px("shadow"))
    d.rectangle((0, 0, 5, 269), fill=px("shadow"))
    d.rectangle((474, 0, 479, 269), fill=px("shadow"))
    d.line((6, 6, 473, 6), fill=px("glow"))
    save(im, "ring/flash_dome.png")


def hatch():
    """A square hatch in the floor, a yellow safety ring round it: shut (32x16, flat), and open on warm light."""
    for name, opened in (("hatch", False), ("hatch_open", True)):
        im = Image.new("RGBA", (32, 16))
        d = ImageDraw.Draw(im)
        d.rectangle((0, 0, 31, 15), fill=px("slate"), outline=px("ink"))
        for x in range(1, 31):   # yellow ring, dashed
            if x % 4 < 2:
                d.point((x, 1), fill=px("gold"))
                d.point((x, 14), fill=px("gold"))
        for y in range(2, 14):
            if y % 4 < 2:
                d.point((1, y), fill=px("gold"))
                d.point((30, y), fill=px("gold"))
        if opened:
            d.rectangle((5, 3, 26, 12), fill=px("ink"))
            for x in range(5, 27):   # warm light climbing the opening's far wall
                d.point((x, 3), fill=px("amber") if x % 2 else px("flame"))
                d.point((x, 4), fill=px("oak"))
            d.rectangle((10, 6, 21, 11), fill=px("brick"))
            d.line((10, 6, 21, 6), fill=px("gold"))
        else:
            d.rectangle((5, 3, 26, 12), fill=px("stone"), outline=px("shadow"))
            d.line((15, 3, 15, 12), fill=px("shadow"))
            d.rectangle((13, 6, 18, 9), fill=px("ash"), outline=px("shadow"))
        save(im, f"ring/{name}.png")


def sentry_down():
    foe = T("ring/security_drone.png")
    box = foe.getchannel("A").getbbox()
    lying = foe.crop(box).rotate(90, expand=True)
    sheet = Image.new("RGBA", foe.size)
    sheet.alpha_composite(lying, ((foe.width - lying.width) // 2, foe.height - lying.height))
    # a dead lens: the eye gone dull
    px_ = sheet.load()
    for y in range(sheet.height):
        for x in range(sheet.width):
            r, g, b, a = px_[x, y]
            if a and r > 150 and g < 110 and b < 90:
                px_[x, y] = px("slate")
    save(sheet, "ring/sentry_down.png")


def sealed_door_open():
    """The corridor's end door (32x48) with the two leaves slid apart: a dark way in, the teal light along each edge."""
    door = T("corridor/sealed_door.png")
    d = ImageDraw.Draw(door)
    for x in range(12, 20):
        for y in range(11, 48):
            k = (y - 11) / 36
            d.point((x, y), fill=px("ink") if k < 0.8 else px("shadow"))
    for y in range(11, 48):
        d.point((11, y), fill=px("stone"))
        d.point((20, y), fill=px("stone"))
        d.point((12, y), fill=px("vat") if y % 3 else px("glow"))
        d.point((19, y), fill=px("vat") if y % 3 else px("glow"))
    for x in range(12, 20):   # teal on the sill
        d.point((x, 46), fill=px("glow") if x % 2 else px("vat"))
        d.point((x, 47), fill=px("vat"))
    save(door, "corridor/sealed_door_open.png")


if __name__ == "__main__":
    valley = land()
    dome(valley)
    flash_dome(valley)
    hatch()
    sentry_down()
    sealed_door_open()
    print("drawn")
