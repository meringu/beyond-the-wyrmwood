"""The title screen's backdrop: Hearthvale at night, the Wyrmwood dark on the hills behind, a big moon and a faint
ring across the sky (something is up there). Drawn from the game's own sprites and tiles, all in the palette.

python3 tools/art/title.py   -> assets/textures/ui/title.png (640 x 320, centred on screen; the sides are cut on
narrow screens) and docs/images/title-backdrop.png (2x)

The title text and buttons sit over the middle (src/title.rs); the town keeps to the bottom fifth and the sides.
"""
import math, os, random
from PIL import Image, ImageDraw
from scale_sheet import T
from palette import NAMED as P
from scenes import Scene
from sheets import ROOT

W, H = 640, 320
OUT = os.path.join(ROOT, "assets", "textures", "ui", "title.png")
DOC = os.path.join(ROOT, "docs", "images", "title-backdrop.png")
GROUND_Y = 236  # where the land starts


def sky(im):
    d = ImageDraw.Draw(im)
    # a gradient from ink at the top to a purple glow at the horizon, ordered-dithered between palette colours
    stops = [(0, "ink"), (70, "night"), (175, "dusk"), (222, "wyrm")]
    bayer = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]
    for y in range(GROUND_Y):
        k = max(i for i, (y0, _) in enumerate(stops) if y >= y0)
        if k + 1 < len(stops):
            (y0, a), (y1, b) = stops[k], stops[k + 1]
            f = (y - y0) / (y1 - y0)
        else:
            a = b = stops[k][1]
            f = 0
        for x in range(W):
            d.point((x, y), fill=P[b if bayer[y % 4][x % 4] < f * 16 else a])
    rng = random.Random(7)
    # stars, thinning towards the horizon
    for _ in range(170):
        x, y = rng.randrange(W), int(rng.random() ** 1.6 * 170)
        d.point((x, y), fill=P[rng.choice(["ash", "stone", "stone", "bone", "mist"])])
    for _ in range(9):
        x, y = rng.randrange(W), rng.randrange(8, 120)
        for dx, dy in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]:
            d.point((x + dx, y + dy), fill=P["mist" if (dx, dy) == (0, 0) else "ice"])
    # the ring: a faint arc high over everything, a light every so often
    cx, cy, rx, ry = 300, 330, 470, 250
    for i in range(1400):
        a = math.pi + i / 1400 * math.pi
        x, y = round(cx + rx * math.cos(a)), round(cy + ry * math.sin(a))
        if 0 <= x < W and 0 <= y < GROUND_Y - 20:
            d.point((x, y), fill=P["dusk"] if y > 60 else P["night"] if y < 40 else P["dusk"])
            if i % 61 == 0:
                d.point((x, y), fill=P["glow"])
    # the moon, top right, with a few craters
    mx, my, r = 540, 112, 18
    d.ellipse((mx - r - 3, my - r - 3, mx + r + 3, my + r + 3), outline=P["dusk"])
    d.ellipse((mx - r, my - r, mx + r, my + r), fill=P["mist"])
    d.chord((mx - r, my - r, mx + r, my + r), 20, 200, fill=P["bone"])
    for (x, y, s) in [(-7, -4, 4), (6, 5, 3), (-2, 10, 2), (9, -9, 2)]:
        d.ellipse((mx + x - s, my + y - s, mx + x + s, my + y + s), fill=P["ice"])


def silhouette(spr, colour):
    out = Image.new("RGBA", spr.size)
    px = spr.load()
    o = out.load()
    for y in range(spr.height):
        for x in range(spr.width):
            if px[x, y][3] > 0:
                o[x, y] = P[colour] + (255,)
    return out


def trees_front(im):
    rng = random.Random(9)
    trees = ["wyrmwood/wyrm_tree.png", "wyrmwood/twisted_tree.png", "woods/pine_tree.png"]
    x = -24
    while x < W:
        spr = silhouette(T(rng.choice(trees)), "pine")
        y = GROUND_Y + 8 + rng.randrange(-3, 3)
        im.alpha_composite(spr, (x, y - spr.height))
        x += spr.width - 10 + rng.randrange(0, 12)
    d = ImageDraw.Draw(im)
    for x, y in [(96, 226), (452, 228), (590, 224)]:
        d.point((x, y), fill=P["gold"])
        d.point((x + 3, y), fill=P["gold"])


def hills(im):
    d = ImageDraw.Draw(im)
    for x in range(W):
        top = 200 + 9 * math.sin(x / 61) + 5 * math.sin(x / 23 + 1)
        d.line((x, round(top), x, GROUND_Y), fill=P["bruise"])
    # the Wyrmwood along the ridge: dark tree shapes, a few glowing eyes
    rng = random.Random(4)
    trees = ["wyrmwood/wyrm_tree.png", "wyrmwood/twisted_tree.png", "woods/pine_tree.png"]
    for row, (colour, base) in enumerate([("night", 214)]):
        x = -10 - row * 14
        while x < W:
            spr = silhouette(T(rng.choice(trees)), colour)
            y = base + rng.randrange(-3, 3) + round(6 * math.sin(x / 61))
            im.alpha_composite(spr, (x, y - spr.height))
            x += spr.width - 10 + rng.randrange(0, 12)


def town():
    """The land and the town in daylight colours; darkened afterwards."""
    cols, rows = W // 16, -(-(H - GROUND_Y) // 16)
    s = Scene("grass", cols=cols, rows=rows, w=W, h=rows * 16)
    # the road out of town, up towards the woods
    s.areas = [("dirt", lambda x, y: abs(x - (20 + (rows - y) * 1.5)) <= 1.2)]
    ground, _ = s.ground()
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    layer.alpha_composite(ground, (0, GROUND_Y))
    lights = []
    things = [
        ("hearthvale/cottage_red.png", -14, 300), ("hearthvale/barrel.png", 46, 300), ("oak_tree", 70, 292),
        ("hearthvale/inn.png", 92, 316), ("hearthvale/lamp_post.png", 178, 312),
        ("hearthvale/fire_pit.png", 300, 318),
        ("hearthvale/lamp_post.png", 438, 312), ("hearthvale/cottage_blue.png", 456, 304),
        ("hearthvale/teepee_red.png", 532, 300), ("hearthvale/well.png", 588, 312),
        ("woods/pine_tree.png", 612, 290),
    ]
    for name, x, base in things:
        spr = T(name if name.endswith(".png") else name + ".png")
        layer.alpha_composite(spr, (x, base - spr.height))
        if "lamp_post" in name:
            lights.append((x + 8, base - 26))
        if "fire_pit" in name:
            lights.append((x + spr.width // 2, base - 6))
    # windows glow in the houses
    lights += [(18, 282), (126, 296), (488, 286)]
    return night(layer, lights, radius=20), lights


def night(im, lights, radius):
    """Night in the palette: each pixel steps down its ramp, one step inside a light's pool, two around it,
    three beyond, dithered at the edges (like scenes.darken, a step darker)."""
    from palette import RAMPS
    down = {}
    for ramp in RAMPS.values():
        cols = [P[n] for n, _ in ramp]
        for i, c in enumerate(cols):
            down[c] = [cols[max(0, i - k)] for k in range(4)]
    out = im.copy()
    for y in range(im.height):
        for x in range(im.width):
            p = im.getpixel((x, y))
            if p[3] == 0:
                continue
            d = min(((x - lx) ** 2 + ((y - ly) * 1.6) ** 2) ** 0.5 for lx, ly in lights)
            d += 3 if (x + y) % 2 else -3
            k = 1 if d < radius else 2 if d < 2 * radius else 3
            if p[:3] in down:
                out.putpixel((x, y), down[p[:3]][k] + (255,))
    return out


def main():
    im = Image.new("RGBA", (W, H), P["ink"] + (255,))
    sky(im)
    hills(im)
    land, lights = town()
    behind = im.copy()
    im.alpha_composite(land)
    # the near tree line stands in front of the land's top edge
    im.paste(behind.crop((0, 0, W, GROUND_Y)), (0, 0))
    trees_front(im)
    im = im.convert("RGB").convert("RGBA")
    im.save(OUT)
    im.resize((W * 2, H * 2), Image.NEAREST).save(DOC)
    print(OUT, lights)


if __name__ == "__main__":
    main()


# ---- the logo -------------------------------------------------------------------------------------------------
# The game's own pixel font, made bold and drawn large here in whole pixels, so the name reads as a logo rather
# than as a sentence blown up: src/title.rs shows assets/textures/ui/logo.png.

LOGO = os.path.join(ROOT, "assets", "textures", "ui", "logo.png")


def text_mask(text, scale, bold):
    import json
    font = Image.open(os.path.join(ROOT, "assets", "textures", "ui", "font.png")).split()[3]
    m = json.load(open(os.path.join(ROOT, "assets", "textures", "ui", "font.json")))
    cw, ch = m["cell"]
    xs, width = [], 0
    for c in text:
        i = ord(c) - m["first"]
        xs.append((width, i))
        width += m["widths"][i] + 1
    mask = Image.new("L", (width, ch), 0)
    for x, i in xs:
        g = font.crop(((i % m["columns"]) * cw, (i // m["columns"]) * ch, (i % m["columns"]) * cw + cw, (i // m["columns"]) * ch + ch))
        mask.paste(255, (x, 0), g)
    mask = mask.crop(mask.getbbox())
    mask = mask.resize((mask.width * scale, mask.height * scale), Image.NEAREST)
    # bold by a pixel after scaling, so the gaps inside W and M stay open
    out = Image.new("L", (mask.width + bold, mask.height), 0)
    for b in range(bold + 1):
        out.paste(255, (b, 0), mask)
    return out


def grow(mask, r):
    out = mask.copy()
    for dx in range(-r, r + 1):
        for dy in range(-r, r + 1):
            if (dx, dy) != (0, 0):
                out.paste(255, (dx, dy), mask)
    return out


def word(text, scale, fills, outline, shadow):
    m = text_mask(text, scale, 1)
    pad = 2
    w, h = m.width + 2 * pad, m.height + 2 * pad + 3
    out = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    m = Image.new("L", (w, h), 0).copy() if False else m
    placed = Image.new("L", (w, h), 0)
    placed.paste(m, (pad, pad))
    edge = grow(placed, 1)
    drop = Image.new("L", (w, h), 0)
    drop.paste(edge, (0, 3), edge)
    out.paste(P[shadow] + (255,), (0, 0), drop)
    out.paste(P[outline] + (255,), (0, 0), edge)
    # the letters in bands, light at the top
    top, bottom = pad, pad + m.height
    for y in range(top, bottom):
        f = (y - top) / max(1, bottom - top)
        colour = fills[min(len(fills) - 1, int(f * len(fills)))]
        row = Image.new("L", (w, h), 0)
        row.paste(placed.crop((0, y, w, y + 1)), (0, y))
        out.paste(P[colour] + (255,), (0, 0), row)
    return out


def logo():
    small = word("BEYOND THE", 2, ["bone", "bone", "ash"], "ink", "ink")
    big = word("WYRMWOOD", 4, ["gold", "gold", "amber", "flame"], "wine", "ink")
    w = max(small.width, big.width)
    w += w % 2  # even, so it centres on a whole pixel
    out = Image.new("RGBA", (w, small.height + big.height - 2), (0, 0, 0, 0))
    out.alpha_composite(small, ((w - small.width) // 2, 0))
    out.alpha_composite(big, ((w - big.width) // 2, small.height - 2))
    out.save(LOGO)
    return out


if __name__ == "__main__":
    lg = logo()
    print(LOGO, lg.size)
    lg.resize((lg.width * 4, lg.height * 4), Image.NEAREST).save("/tmp/logo4.png")
