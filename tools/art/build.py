"""Build every game texture in assets/textures/ from the sources in art/.

- art/2022: Henry's house and elf, cleaned up here (palette, grid size, hair shading, a stone footing).
- art/pixellab: sprites drawn by PixelLab (requests in art/pixellab/requests), snapped to the palette.
- art/pixellab/tilesets: Wang tilesets (16 px), snapped along the palette's ramps.
- art/2012: bow and coin icons, still the best we have.

Run: python3 tools/art/build.py <area> (e.g. mine): rebuilds that area only. With no area it does nothing.
"""
import base64, io, json, os, shutil
from PIL import Image, ImageDraw
from ground import plain_first
from palette import NAMED, RAMPS
from recolour import recolour, ramp_snap
from sheets import ROOT

ART = os.path.join(ROOT, "art")
OUT = os.path.join(ROOT, "assets", "textures")

HERO = {"ffff00": "gold", "fefe00": "gold", "ffebb6": "skin", "aa5500": "timber", "413000": "bark",
        "412000": "bark", "000000": "ink", "202020": "shadow", "141414": "ink", "4bb0ff": "sky",
        "cbcbcb": "ash", "828282": "stone", "929292": "stone", "ffffff": "bone"}
HOUSE = {"000093": "dusk", "000040": "night", "3e3eff": "sky", "00006a": "night", "6a6aff": "ice",
         "3737ff": "sky", "000000": "ink"}

def px(name):
    return NAMED[name] + (255,)

def swap(im, pairs):
    """Swap palette colours, e.g. one step lighter along a ramp."""
    table = {NAMED[a] + (255,): NAMED[b] + (255,) for a, b in pairs.items()}
    out = im.copy()
    out.putdata([table.get(p, p) for p in im.getdata()])
    return out

def strip_ground(im, cut=34, extend=2):
    """Remove the ground patch PixelLab drew under the tree: drop everything from row `cut` down, repeat
    the trunk's last row `extend` times, and close it with an ink row. The canvas keeps its size, with the
    tree moved down to stand on the bottom edge."""
    w, h = im.size
    body = im.crop((0, 0, w, cut))
    last = im.crop((0, cut - 1, w, cut))
    out = Image.new("RGBA", (w, h))
    top = h - cut - extend - 1
    out.alpha_composite(body, (0, top))
    for i in range(extend):
        out.alpha_composite(last, (0, top + cut + i))
    ink = NAMED["ink"] + (255,)
    for x in range(w):
        if last.getpixel((x, 0))[3]:
            out.putpixel((x, h - 1), ink)
    return out

def save(im, dst):
    if dst.endswith("_variants.png"):
        im = plain_first(im)
    path = os.path.join(OUT, dst)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    im.save(path)

def shade_hair(frame):
    """Gold pixels on the lower or right edge of the hair become amber (light from the top left)."""
    gold, amber = px("gold"), px("amber")
    out = frame.copy()
    w, h = frame.size
    for y in range(h):
        for x in range(w):
            if frame.getpixel((x, y)) != gold:
                continue
            below = frame.getpixel((x, y + 1)) if y + 1 < h else None
            right = frame.getpixel((x + 1, y)) if x + 1 < w else None
            if below != gold or right != gold:
                out.putpixel((x, y), amber)
    return out

def elf():
    """14x25 frames (4 columns: steps; 4 rows: down, left, right, up) -> 16x32 frames. No ground shadow: it read
    as a floating black line under the feet (Henry, 2026-12-14), and drawn-in ground is cut everywhere else."""
    src = recolour(Image.open(os.path.join(ART, "2022", "player.png")), HERO)
    sheet = Image.new("RGBA", (64, 128))
    for row in range(4):
        for col in range(4):
            f = shade_hair(src.crop((col * 14, row * 25, col * 14 + 14, row * 25 + 25)))
            ox, oy = col * 16 + 1, row * 32 + 3
            sheet.alpha_composite(f, (ox, oy))
    save(sheet, "player.png")

def house():
    """76x55 -> 80x64 (grid multiple), with a two-row stone footing and a step at the door."""
    src = recolour(Image.open(os.path.join(ART, "2022", "house.png")), HOUSE)
    im = Image.new("RGBA", (80, 64))
    im.alpha_composite(src, (2, 6))
    for x in range(3, 77):
        im.putpixel((x, 61), px("stone") if x % 6 else px("slate"))
        im.putpixel((x, 62), px("slate"))
    for x in range(41, 55):  # door step, under the door
        im.putpixel((x, 61), px("ash"))
        im.putpixel((x, 62), px("stone"))
    save(im, "house.png")

def pixellab_sprites():
    jobs = {"teepee.png": "teepee.png", "double_teepee.png": "double_teepee.png",
            "oak_tree.png": "oak_tree.png", "rock.png": "objects/rock.png",
            "mine_entrance.png": "objects/mine_entrance.png", "eyeball.png": "enemies/eyeball.png",
            "sword.png": "items/sword.png", "potion_red.png": "items/potion_red.png",
            "potion_blue.png": "items/potion_blue.png"}
    for src, dst in jobs.items():
        im = recolour(Image.open(os.path.join(ART, "pixellab", src)))
        if src == "oak_tree.png":
            im = strip_ground(im)
        save(im, dst)
    for src, dst in {"Bow.png": "items/bow.png", "Coins_Gold.png": "items/coins.png"}.items():
        save(recolour(Image.open(os.path.join(ART, "2012", src))), dst)

# name: (ramp bases, shade step, {corner: (plain-tile variants strip, seed)}).
# PixelLab's corner labels come out swapped: "upper" corners are the terrain of lower_description.
TILESETS = {
    "grass_path": ({"leaf": "leaf", "wood": "straw"}, 0.12, {"upper": ("grass", 1), "lower": ("dirt", 2)}),
    "water_grass": ({"leaf": "leaf", "sky": "sky", "wood": "timber"}, 0.07, {"lower": ("water", 3)}),
    "grass_crops": ({"leaf": "leaf", "wood": "oak"}, 0.12, {"lower": ("crops", 4)}),
    "forest_path": ({"leaf": "moss", "wood": "straw"}, 0.12, {"upper": ("forest", 5)}),
    "sand_water": ({"sky": "sky", "wood": "sand"}, 0.07, {"lower": ("sand", 6)}),
    # A list instead of ramp bases: snap each colour to the nearest of only these (keeps muted purples purple).
    "mine_wall": (["ink", "shadow", "slate", "stone", "ash", "bark", "oak"], 0, {"upper": ("mine_floor", 7), "lower": ("rock", 8)}),
    "wyrm_trail": (["pine", "shadow", "slate", "bruise", "wyrm", "oak"], 0, {"upper": ("wyrm_floor", 9), "lower": ("trail", 10)}),
    "wyrm_bog": (["pine", "moss", "ink", "shadow", "night", "bruise"], 0, {"upper": ("bog", 11)}),  # labels the other way round here
    "grass_hill": ({"leaf": "leaf", "ink": "stone", "force": {"wood": "ink", "sky": "ink"}}, 0.07, {"lower": ("hill", 13)}),
    "wyrm_rot": (["pine", "moss", "shadow", "bruise", "wyrm", "orchid"], 0, {"lower": ("rot", 12)}),
    "surface_trail": (["bone", "ash", "stone", "slate", "orchid"], 0, {"lower": ("frost", 14), "upper": ("frost_trail", 15)}),
    "surface_ice": (["bone", "ash", "stone", "orchid", "mist", "ice", "sky"], 0, {"upper": ("ice", 16)}),
}

def subset_snap(im, names):
    from recolour import oklab
    pal = [(oklab(NAMED[n]), NAMED[n]) for n in names]
    cache, out = {}, im.copy()
    def near(c):
        if c not in cache:
            l = oklab(c)
            cache[c] = min(pal, key=lambda p: sum((a - b) ** 2 for a, b in zip(p[0], l)))[1]
        return cache[c]
    out.putdata([near(p[:3]) + (255,) if p[3] >= 128 else (0, 0, 0, 0) for p in im.getdata()])
    return out

def tilesets():
    """Each tileset becomes a 4x4 sheet plus a JSON of each tile's position and corners.

    Terrains ("upper" / "lower" corners): grass_path grass/dirt, water_grass grass/water, grass_crops
    grass/crops, forest_path forest floor/dirt, sand_water water/sand.
    """
    for name, (bases, step, plain) in TILESETS.items():
        data = json.load(open(os.path.join(ART, "pixellab", "tilesets", name + ".json")))["tileset"]["tiles"]
        tiles = [Image.open(io.BytesIO(base64.b64decode(t["image"]["base64"]))) for t in data]
        if isinstance(bases, list):
            snapped = subset_snap(_strip(tiles), bases)
        else:
            bases = dict(bases)
            snapped = ramp_snap(_strip(tiles), bases, step, force=bases.pop("force", None))
        sheet, meta = Image.new("RGBA", (64, 64)), []
        for i, t in enumerate(data):
            r, c = divmod(i, 4)
            sheet.alpha_composite(snapped.crop((i * 16, 0, i * 16 + 16, 16)), (c * 16, r * 16))
            meta.append({"x": c * 16, "y": r * 16, "corners": t["corners"]})
        save(sheet, f"tiles/{name}.png")
        json.dump(meta, open(os.path.join(OUT, "tiles", name + ".json"), "w"), indent=1)
        for corner, (kind, seed) in plain.items():
            save_variants(sheet, meta, corner, f"tiles/{kind}_variants.png", seed)
        if name == "grass_path":  # plain grass for today's map: the all-grass tile, 2x2
            # PixelLab made grass the "upper" terrain of this set (dirt is "lower").
            lower = next(m for m in meta if set(m["corners"].values()) == {"upper"})
            g = sheet.crop((lower["x"], lower["y"], lower["x"] + 16, lower["y"] + 16))
            grass = Image.new("RGBA", (32, 32))
            for x in (0, 16):
                for y in (0, 16):
                    grass.alpha_composite(g, (x, y))
            save(grass, "tiles/grass.png")

def variants(tile, n=6, seed=1):
    """Variants of a plain terrain tile: the same base colour with its small details (connected clusters of
    non-base pixels) scattered to new places, 1 px clear of the edges so tiles still meet cleanly. Variant 0
    is the original; the counts run from sparse to the original's density."""
    import random
    from collections import Counter
    w, h = tile.size
    base = Counter(tile.getdata()).most_common(1)[0][0]
    seen, clusters = set(), []
    for y in range(h):
        for x in range(w):
            if (x, y) in seen or tile.getpixel((x, y)) == base:
                continue
            stack, pts = [(x, y)], []
            seen.add((x, y))
            while stack:
                cx, cy = stack.pop()
                pts.append((cx, cy, tile.getpixel((cx, cy))))
                for dx in (-1, 0, 1):
                    for dy in (-1, 0, 1):
                        q = (cx + dx, cy + dy)
                        if 0 <= q[0] < w and 0 <= q[1] < h and q not in seen and tile.getpixel(q) != base:
                            seen.add(q)
                            stack.append(q)
            x0, y0 = min(p[0] for p in pts), min(p[1] for p in pts)
            clusters.append([(px - x0, py - y0, c) for px, py, c in pts])
    rng = random.Random(seed)
    out = [tile]
    for i in range(1, n):
        im = Image.new("RGBA", (w, h), base)
        count = max(0, round(len(clusters) * i / (n - 1)) - (1 if i < n - 1 else 0))
        for cl in rng.sample(clusters, min(count, len(clusters))) if clusters else []:
            cw, ch = max(p[0] for p in cl) + 1, max(p[1] for p in cl) + 1
            if cw > w - 2 or ch > h - 2:
                continue
            ox, oy = rng.randint(1, w - 1 - cw), rng.randint(1, h - 1 - ch)
            for px, py, c in cl:
                im.putpixel((ox + px, oy + py), c)
        out.append(im)
    return out

def pebbles(tile, seed, n=5):
    """Scatter n pebbles (a light pixel over a dark one, a few doubled) on a flat tile, 1 px clear of the edges."""
    import random
    from collections import Counter
    base = Counter(tile.getdata()).most_common(1)[0][0][:3]
    ramp = next(r for r in RAMPS.values() if base in [NAMED[k] for k, _ in r])
    names = [k for k, _ in ramp]
    i = [NAMED[k] for k in names].index(base)
    light, dark = NAMED[names[min(i + 1, len(names) - 1)]] + (255,), NAMED[names[max(i - 1, 0)]] + (255,)
    rng, out = random.Random(seed), tile.copy()
    for _ in range(n):
        x, y = rng.randint(1, 13), rng.randint(1, 13)
        w = rng.choice((1, 1, 2))
        for dx in range(w):
            out.putpixel((x + dx, y), light)
            out.putpixel((x + dx, y + 1), dark)
    return out

def ice_marks(tile, i):
    t = tile.copy()
    if i % 3 == 1:    # a short glint
        for d in range(3):
            t.putpixel((4 + d, 9 - d), NAMED["bone"] + (255,))
    elif i % 3 == 2:  # a hairline crack
        for x, y in ((3, 5), (4, 6), (5, 6), (6, 7), (7, 7), (8, 8), (8, 9), (9, 10)):
            t.putpixel((x + i % 2 * 3, y), NAMED["ice"] + (255,))
    return t

def save_variants(sheet, meta, corner, dst, seed):
    m = next(m for m in meta if set(m["corners"].values()) == {corner})
    tile = sheet.crop((m["x"], m["y"], m["x"] + 16, m["y"] + 16))
    if dst.endswith("hill_variants.png"):  # flat after snapping: give it a little texture
        tile = pebbles(tile, seed)
    vs = variants(tile, seed=seed)
    if dst.endswith("/ice_variants.png"):  # flat after snapping: a glint or a crack on some tiles
        vs = [ice_marks(v, i) for i, v in enumerate(vs)]
    strip = Image.new("RGBA", (16 * len(vs), 16))
    for i, v in enumerate(vs):
        strip.alpha_composite(v, (16 * i, 0))
    save(strip, dst)

def _strip(tiles):
    """All tiles side by side, so one tileset snaps with one shared mapping."""
    out = Image.new("RGBA", (16 * len(tiles), 16))
    for i, t in enumerate(tiles):
        out.alpha_composite(t.convert("RGBA"), (i * 16, 0))
    return out

def strip_edge_greens(im, bottom=5, side=3):
    """Remove bits of grass PixelLab drew around a building: leaf-ramp pixels near the bottom or sides."""
    greens = {NAMED[n] for n in ("pine", "moss", "leaf", "grass", "spring")}
    out = im.copy()
    w, h = im.size
    for y in range(h):
        for x in range(w):
            p = out.getpixel((x, y))
            if p[3] and p[:3] in greens and (y >= h - bottom or x < side or x >= w - side):
                out.putpixel((x, y), (0, 0, 0, 0))
    return out

def keep(im, boxes):
    """Erase everything outside the boxes, then any leaf-ramp pixels left in their bottom 6 rows (grass
    tufts at the foot of a wall)."""
    out = Image.new("RGBA", im.size)
    for b in boxes:
        out.paste(im.crop(b), b[:2])
    greens = {NAMED[n] for n in ("pine", "moss", "leaf", "grass", "spring")}
    for x0, y0, x1, y1 in boxes:
        for y in range(max(y0, y1 - 6), y1):
            for x in range(x0, x1):
                if out.getpixel((x, y))[:3] in greens:
                    out.putpixel((x, y), (0, 0, 0, 0))
    return drop_specks(out)

def drop_specks(im, size=12):
    """Erase opaque islands smaller than `size` pixels (bits of a ground outline left after a cut)."""
    a, seen, out = im.getchannel("A"), set(), im.copy()
    w, h = im.size
    for y in range(h):
        for x in range(w):
            if (x, y) in seen or not a.getpixel((x, y)):
                continue
            stack, pts = [(x, y)], []
            seen.add((x, y))
            while stack:
                p = stack.pop()
                pts.append(p)
                for q in ((p[0] + 1, p[1]), (p[0] - 1, p[1]), (p[0], p[1] + 1), (p[0], p[1] - 1)):
                    if 0 <= q[0] < w and 0 <= q[1] < h and q not in seen and a.getpixel(q):
                        seen.add(q)
                        stack.append(q)
            if len(pts) < size:
                for p in pts:
                    out.putpixel(p, (0, 0, 0, 0))
    return out

def fit(im):
    """Trim to the drawing, then pad onto the smallest canvas whose sides are multiples of 16, with at least
    1 px clear on the left and right, standing on the bottom edge (centred)."""
    box = im.getchannel("A").getbbox()
    im = im.crop(box)
    w = -(-(im.width + 2) // 16) * 16
    h = -(-im.height // 16) * 16
    out = Image.new("RGBA", (w, h))
    out.alpha_composite(im, ((w - im.width) // 2, h - im.height))
    return out

def no_tech(im, rel, to=None):
    """Act 1 art keeps the tech ramp for what the Curators made (qc.py --tech): other teal becomes sky blue, or `to`."""
    from qc import ACT1, TECH_ALLOWED
    if not rel.startswith(ACT1) or rel.startswith(TECH_ALLOWED):
        return im
    pairs = {NAMED["vat"]: NAMED[to or "sky"], NAMED["glow"]: NAMED[to or "mist"]}
    out = im.copy()
    for y in range(im.height):
        for x in range(im.width):
            p = im.getpixel((x, y))
            if p[3] and p[:3] in pairs:
                out.putpixel((x, y), pairs[p[:3]] + (p[3],))
    return out

def area(name):
    """Every sprite of an area batch (art/pixellab/<name>, and its characters) -> assets/textures/<name>."""
    folder = os.path.join(ART, "pixellab", name)
    full = json.load(open(os.path.join(folder, "spec.json")))
    spec = full["items"]
    # a batch drawn in several seeds names the one to use: {"pick": {"bed": "bed_a", ...}}
    picks = full.get("pick", {k: k for k in spec})
    for out_name, item in picks.items():
        args = spec[item]
        path = os.path.join(folder, item + ".png")
        if not os.path.exists(path):
            continue
        im = recolour(Image.open(path))
        opts = args[3] if len(args) > 3 else {}
        if "keep" in opts:  # [[x0, y0, x1, y1], ...] in raw pixels, ends exclusive: the rest is drawn-in ground
            im = keep(im, opts["keep"])
        if "shadow" in opts:  # rows from the drawing's bottom: drop the grey drop shadow drawn there
            greys = {NAMED[n] for n in ("shadow", "slate", "stone")}
            bottom = im.getchannel("A").getbbox()[3]
            for y in range(bottom - opts["shadow"], bottom):
                for x in range(im.width):
                    if im.getpixel((x, y))[:3] in greys:
                        im.putpixel((x, y), (0, 0, 0, 0))
        if "drop" in opts:  # colours to cut out (a grass tuft drawn on a cellar wall)
            gone = {NAMED[c] for c in opts["drop"]}
            for y in range(im.height):
                for x in range(im.width):
                    if im.getpixel((x, y))[:3] in gone:
                        im.putpixel((x, y), (0, 0, 0, 0))
            im = drop_specks(im, 4)
        if "erase" in opts:
            for x0, y0, x1, y1 in opts["erase"]:
                im.paste((0, 0, 0, 0), (x0, y0, x1, y1))
        im = im.crop(im.getchannel("A").getbbox())
        if opts.get("style", "").endswith("_style") and not opts.get("no_strip"):  # no_strip: a green door
            im = strip_edge_greens(im, bottom=8, side=0)
        if "trim" in opts:  # [left, bottom, green rows]: drawn-in ground and clutter to cut away
            left, bottom, greens = opts["trim"]
            im = strip_edge_greens(im, bottom=greens, side=0)
            im = im.crop((0, 0, im.width, im.height - bottom))
            for y in range(im.height):
                for x in range(left):
                    im.putpixel((x, y), (0, 0, 0, 0))
            im = im.crop(im.getchannel("A").getbbox())
        im = fit(im)
        save(no_tech(im, f"{name}/{out_name}", opts.get("teal")), f"{name}/{out_name}.png")
    chars = os.path.join(folder, "characters")
    if os.path.isdir(chars):
        for f in sorted(f for f in os.listdir(chars) if f.endswith(".png")):
            save(no_tech(recolour(Image.open(os.path.join(chars, f))), f"{name}/characters/{f}"), f"{name}/characters/{f}")

def fences():
    """A 4x4 auto-join fence sheet, front view, in the gate's colours. Tile index = N*1 + E*2 + S*4 + W*8 for
    the neighbours that are fence too, so a run always ends on a post and corners and T-joins connect."""
    ol, fill, hi = (NAMED[n] + (255,) for n in ("bark", "timber", "straw"))
    sheet = Image.new("RGBA", (64, 64))
    def box(im, x0, y0, x1, y1):  # outlined bar, inclusive bounds
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                edge = x in (x0, x1) or y in (y0, y1)
                im.putpixel((x, y), ol if edge else hi if (y == y0 + 1 or x == x0 + 1) else fill)
    for i in range(16):
        n, e, s, w = (bool(i & b) for b in (1, 2, 4, 8))
        t = Image.new("RGBA", (16, 16))
        for y0 in (5, 10):  # two rails
            if w:
                box(t, 0, y0, 8, y0 + 3)
            if e:
                box(t, 7, y0, 15, y0 + 3)
        if n:
            box(t, 6, 0, 9, 8)
        if s:
            box(t, 6, 7, 9, 15)
        box(t, 6, 3 if not n else 0, 9, 15)  # post
        sheet.alpha_composite(t, (i % 4 * 16, i // 4 * 16))
    save(sheet, "fields/fence.png")

def outlined(im, x0, y0, x1, y1, fill="timber", hi="straw", ol="bark"):
    """An outlined bar, inclusive bounds, lit from the top left."""
    ol, fill, hi = (NAMED[n] + (255,) for n in (ol, fill, hi))
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            edge = x in (x0, x1) or y in (y0, y1)
            im.putpixel((x, y), ol if edge else hi if (y == y0 + 1 or x == x0 + 1) else fill)

def support():
    """A mine support frame, 32x32: two posts and a crossbeam, braced at the corners."""
    im = Image.new("RGBA", (32, 32))
    for x0 in (3, 24):
        outlined(im, x0, 5, x0 + 4, 31)
    outlined(im, 1, 2, 30, 7)
    for i in range(4):  # braces
        im.putpixel((8 + i, 8 + i), px("bark"))
        im.putpixel((23 - i, 8 + i), px("bark"))
    save(im, "mine/support.png")

def lantern():
    """A mine lantern, 16x32: a post with an arm, and an amber lantern hanging from it."""
    im = Image.new("RGBA", (16, 32))
    outlined(im, 2, 3, 5, 31)            # post
    outlined(im, 2, 3, 12, 6)            # arm
    im.putpixel((10, 7), px("ink"))      # hook
    for y in range(8, 17):               # lantern: iron cap and base, glass glowing amber to gold
        for x in range(7, 14):
            edge = x in (7, 13) or y in (8, 16)
            im.putpixel((x, y), px("ink") if edge else px("slate") if y in (9, 15) else
                        px("gold") if (x == 10 and 11 <= y <= 13) else px("amber"))
    save(im, "mine/lantern.png")

def shaft():
    """The way down into the deep mine, 32x32, seen from above (drawn flat into the ground): a square timber collar
    round a black hole, a ladder's two rails and its rungs going down into the dark."""
    im = Image.new("RGBA", (32, 32))
    d = ImageDraw.Draw(im)
    d.rectangle((2, 2, 29, 29), fill=px("bark"))
    d.rectangle((3, 3, 28, 28), fill=px("timber"))
    d.line((3, 3, 28, 3), fill=px("straw"))
    d.line((3, 3, 3, 28), fill=px("straw"))
    for x in (10, 21):  # plank joints in the collar
        d.line((x, 3, x, 5), fill=px("oak"))
        d.line((x, 26, x, 28), fill=px("oak"))
    d.rectangle((6, 6, 25, 25), fill=px("ink"))
    d.line((6, 6, 25, 6), fill=px("shadow"))
    # the ladder: rails and rungs, lit at the top and lost in the dark below
    for x in (11, 20):
        d.line((x, 4, x, 14), fill=px("straw"))
        d.line((x, 15, x, 20), fill=px("oak"))
    for y, c in ((7, "straw"), (10, "straw"), (13, "timber"), (16, "oak"), (19, "bark")):
        d.line((12, y, 19, y), fill=px(c))
    save(im, "mine/shaft.png")

def ladder():
    """The foot of the shaft, from the deep mine, 16x32: a ladder up the rock wall into a dark hole in the roof."""
    im = Image.new("RGBA", (16, 32))
    d = ImageDraw.Draw(im)
    d.rectangle((1, 1, 14, 7), fill=px("ink"))
    d.line((1, 8, 14, 8), fill=px("bark"))
    for x in (3, 12):
        d.line((x - 1, 2, x - 1, 31), fill=px("bark"))
        d.line((x, 2, x, 31), fill=px("timber"))
    for y in range(5, 31, 4):
        d.line((4, y, 11, y), fill=px("straw") if y > 8 else px("oak"))
        d.line((4, y + 1, 11, y + 1), fill=px("oak"))
    save(im, "mine/ladder.png")

def bedroll():
    """An old miner's bedroll, 32x16, seen from above (drawn flat into the ground): a red blanket over a straw
    mattress, a rolled sack for a pillow."""
    im = Image.new("RGBA", (32, 16))
    d = ImageDraw.Draw(im)
    d.rectangle((1, 2, 30, 13), fill=px("straw"), outline=px("bark"))
    d.rectangle((9, 2, 30, 13), fill=px("brick"), outline=px("bark"))
    d.line((10, 3, 29, 3), fill=px("flame"))
    for x in (15, 21, 27):
        d.line((x, 4, x, 12), fill=px("wine"))
    d.rectangle((2, 4, 7, 11), fill=px("sand"), outline=px("oak"))
    d.line((3, 7, 6, 7), fill=px("straw"))
    save(im, "mine/bedroll.png")

def dome_wall():
    """Where the deep mine's rock stops, 64x48: a huge smooth grey door in the rock, panel seams, one thin teal line
    across it (Curator-made: art direction §1), standing open a crack. Rock overlaps its edges, so it reads as dug
    out."""
    im = Image.new("RGBA", (64, 48))
    d = ImageDraw.Draw(im)
    d.rectangle((4, 2, 59, 47), fill=px("stone"))
    for x in range(4, 60):  # lighter in the middle, the way a curved surface takes the light
        if 18 <= x <= 44:
            d.line((x, 2, x, 47), fill=px("ash"))
    for x in (17, 31, 45):  # panel seams
        d.line((x, 2, x, 47), fill=px("slate"))
        d.line((x + 1, 2, x + 1, 47), fill=px("bone") if 18 <= x <= 44 else px("ash"))
    d.line((4, 24, 59, 24), fill=px("slate"))
    for x in range(4, 60):
        d.point((x, 30), fill=px("vat") if x % 9 else px("glow"))
    for x in (10, 38, 52):  # rivets
        d.point((x, 9), fill=px("slate"))
        d.point((x, 39), fill=px("slate"))
    # it is a door, standing open a crack at its right-hand seam (Henry 2026-12-15: it read as a door, so the words
    # call it one): dark inside, and through the crack a sliver of more grey, curving away up
    d.rectangle((45, 3, 48, 46), fill=px("ink"))
    for y in range(4, 46):
        x = 46 + (1 if y < 14 or y > 36 else 0)
        if y % 3:
            d.point((x, y), fill=px("slate") if y % 4 else px("stone"))
    d.line((49, 3, 49, 46), fill=px("bone"))  # the door's edge, catching the light
    # rock round the dug-out edges, uneven
    import random
    rng = random.Random(4)
    for y in range(0, 48):
        for side in (0, 1):
            w = 4 + rng.randrange(0, 4) + (2 if y < 4 else 0)
            xs = range(0, w) if side == 0 else range(64 - w, 64)
            for x in xs:
                im.putpixel((x, y), px("slate") if (x + y) % 5 else px("shadow"))
            edge = w if side == 0 else 63 - w
            im.putpixel((edge, y), px("ink"))
    for x in range(64):
        if rng.random() < 0.5:
            im.putpixel((x, 0), px("slate"))
            im.putpixel((x, 1), px("ink"))
    for x in range(64):  # a pixel clear at the top and sides (qc.py: nothing touches the canvas edge)
        im.putpixel((x, 0), (0, 0, 0, 0))
    for y in range(48):
        im.putpixel((0, y), (0, 0, 0, 0))
        im.putpixel((63, y), (0, 0, 0, 0))
    save(im, "mine/dome_wall.png")

def golem_rust():
    """The rust golem's moss turned to rust (Henry 2026-12-15: it read as a mossy rock, not something made): the
    leaf ramp mapped onto the wood and ember ramps."""
    im = Image.open(os.path.join(OUT, "mine", "rust_golem.png")).convert("RGBA")
    rust = {"pine": "bark", "moss": "oak", "leaf": "timber", "grass": "flame", "spring": "amber"}
    save(swap(im, rust), "mine/rust_golem.png")

def drone_wreck():
    """The rust golem once beaten, where it stood: the rust has flaked off its chest, and what shows is plainly a
    machine (Henry 2026-12-15: nobody could tell it was one). A smooth grey chest with panel seams, a hatch hanging
    open on two cogs, a piston and wires, the plate with its number, the eye dark, flakes of rust at its feet."""
    im = Image.open(os.path.join(OUT, "mine", "rust_golem.png")).convert("RGBA")
    teal = {NAMED["vat"], NAMED["glow"]}
    for y in range(im.height):
        for x in range(im.width):
            p = im.getpixel((x, y))
            if p[3] and p[:3] in teal:
                im.putpixel((x, y), px("shadow"))
    box = im.getchannel("A").getbbox()
    cx = (box[0] + box[2]) // 2
    top = box[1] + (box[3] - box[1]) * 9 // 20  # under the (dark) eye, so the head still reads as its head
    d = ImageDraw.Draw(im)
    # the bare chest: grey metal, lighter down the middle, seams
    x0, x1, y0, y1 = cx - 9, cx + 9, top, top + 14
    d.rectangle((x0, y0, x1, y1), fill=px("stone"), outline=px("ink"))
    d.rectangle((x0 + 4, y0 + 1, x1 - 4, y1 - 1), fill=px("ash"))
    for x in (x0 + 2, x1 - 2):
        d.point((x, y0 + 2), fill=px("slate"))
        d.point((x, y1 - 2), fill=px("slate"))
    # the hatch, open: dark inside, two cogs, a piston, red and teal wires
    hx0, hy0, hx1, hy1 = cx - 6, y0 + 4, cx + 4, y1 - 1
    d.rectangle((hx0, hy0, hx1, hy1), fill=px("shadow"), outline=px("ink"))
    for ox, oy, r in ((hx0 + 3, hy0 + 3, 2), (hx0 + 7, hy0 + 5, 2)):
        d.ellipse((ox - r, oy - r, ox + r, oy + r), fill=px("ash"), outline=px("stone"))
        d.point((ox, oy), fill=px("slate"))
        for dx, dy in ((0, -r - 1), (0, r + 1), (-r - 1, 0), (r + 1, 0)):
            d.point((ox + dx, oy + dy), fill=px("ash"))
    d.line((hx1 - 1, hy0 + 1, hx1 - 1, hy1 - 1), fill=px("stone"))  # the piston rod
    d.point((hx1 - 1, hy0 + 1), fill=px("bone"))
    d.line((hx0 + 1, hy1 - 1, hx0 + 4, hy1 - 2), fill=px("brick"))
    d.line((hx0 + 6, hy1 - 1, hx0 + 9, hy1 - 2), fill=px("vat"))
    # the door of the hatch hanging off its hinge on the right
    d.rectangle((hx1 + 1, hy0 + 1, hx1 + 4, hy1 + 1), fill=px("stone"), outline=px("ink"))
    # the plate, top left of the chest, its number a scratch of dark
    d.rectangle((x1 - 7, y0 + 1, x1 - 2, y0 + 3), fill=px("bone"), outline=px("slate"))
    d.point((x1 - 5, y0 + 2), fill=px("slate"))
    # rust flakes fallen at its feet
    for i, x in enumerate(range(box[0] + 4, box[2] - 4, 5)):
        y = box[3] - 2 - (i % 2)
        if not im.getpixel((x, y))[3]:
            im.putpixel((x, y), px("flame") if i % 3 else px("timber"))
    save(im, "mine/drone_wreck.png")

def millstone():
    """The mill's grinding stones, 32x32: a round runner stone on its bedstone, seen from the front and a little
    above, a wooden hopper over the eye. Drawn here: PixelLab's ran off its canvas twice."""
    im = Image.new("RGBA", (32, 32))
    d = ImageDraw.Draw(im)
    # the bedstone's edge, then the runner stone's edge and top
    d.rectangle((2, 22, 29, 28), fill=px("slate"), outline=px("ink"))
    d.ellipse((2, 14, 29, 26), fill=px("stone"), outline=px("ink"))
    d.rectangle((3, 20, 28, 24), fill=px("stone"))
    d.line((3, 25, 28, 25), fill=px("slate"))
    d.line((2, 20, 2, 25), fill=px("ink"))
    d.line((29, 20, 29, 25), fill=px("ink"))
    d.ellipse((3, 10, 28, 21), fill=px("ash"), outline=px("ink"))
    base = im.copy()
    # three frames of the runner stone turning (Henry 2026-12-15: what the story says turns, turns on screen): its
    # four grooves stepped round a third of a quarter turn each frame, in whole pixels; frame 0 is the still stone
    import math
    for k in range(3):
        im = base.copy()
        d = ImageDraw.Draw(im)
        for q in range(4):
            a = math.radians(q * 90 + k * 30 + 45)
            x0, y0 = 15.5 + 5 * math.cos(a), 15.5 + 2.2 * math.sin(a)
            x1, y1 = 15.5 + 10 * math.cos(a), 15.5 + 4.4 * math.sin(a)
            d.line((round(x0), round(y0), round(x1), round(y1)), fill=px("stone"))
        # the hopper over the eye: a little wooden funnel on two legs
        outlined(im, 11, 3, 20, 8)
        outlined(im, 13, 8, 18, 12, fill="oak", hi="timber")
        d.rectangle((11, 1, 20, 2), fill=px("bark"))
        box = (2, 1, 30, 29)
        out = Image.new("RGBA", (32, 32))
        out.alpha_composite(im.crop(box), (box[0], 32 - (box[3] - box[1])))  # standing on the canvas's bottom row
        save(out, "river/millstone.png" if k == 0 else f"river/millstone_{k}.png")

def wheel_frames():
    """The mill wheel, seen edge on at the mill's east wall, turning: five frames of its paddles stepped down a
    pixel at a time (they repeat every five rows), cut from the mill sprite to lie over it (at 58, 47 in it). Frame 0 is the wheel as
    the mill sprite has it, stopped."""
    mill = Image.open(os.path.join(OUT, "river", "mill.png")).convert("RGBA")
    x0, y0, x1, y1 = 59, 48, 72, 80  # the wheel's box in the mill sprite
    wheel = mill.crop((x0, y0, x1, y1))
    band = (2, 2, 11, 29)  # its paddles, inside the rim
    for k in range(5):
        im = wheel.copy()
        strip = wheel.crop(band)
        h = strip.height
        moved = Image.new("RGBA", strip.size)
        moved.paste(strip.crop((0, h - k, strip.width, h)), (0, 0))
        moved.paste(strip.crop((0, 0, strip.width, h - k)), (0, k))
        im.paste(moved, band[:2])
        out = Image.new("RGBA", (im.width + 2, im.height + 1))  # a clear pixel round it but at the bottom (qc.py)
        out.paste(im, (1, 1))
        save(out, f"river/wheel_{k}.png")

def rails():
    """A 4x4 auto-join rail sheet, top-down, index = N*1 + E*2 + S*4 + W*8 for neighbours that are rail too.
    Straights and T-joins run each half from the centre; a corner curves; a dead end gets a buffer stop, so a
    line of rails never just stops."""
    import math
    steel, sleeper = px("stone"), px("timber")
    sheet = Image.new("RGBA", (64, 64))
    dirs = {1: (0, -1), 2: (1, 0), 4: (0, 1), 8: (-1, 0)}
    for i in range(16):
        t = Image.new("RGBA", (16, 16))
        ds = [d for d in dirs if i & d]
        corner = len(ds) == 2 and ds not in ([1, 4], [2, 8])
        if corner:  # quarter circles round the tile corner between the two exits, sleepers along radii
            (ax, ay), (bx, by) = dirs[ds[0]], dirs[ds[1]]
            cx, cy = 8 + 8 * (ax + bx), 8 + 8 * (ay + by)
            sx, sy = (1 if cx == 0 else -1), (1 if cy == 0 else -1)
            def plot(r, a, c):
                x, y = math.floor(cx + sx * r * math.cos(a)), math.floor(cy + sy * r * math.sin(a))
                if 0 <= x < 16 and 0 <= y < 16:
                    t.putpixel((x, y), c)
            for deg in (15, 45, 75):
                for k in range(22):
                    plot(2.5 + k * 0.5, math.radians(deg), sleeper)
            for r in (4.5, 11.5):
                for k in range(181):
                    plot(r, math.radians(k / 2), steel)
        else:
            for layer in (0, 1):
              for d in ds or [1, 4]:
                dx, dy = dirs[d]
                for s in range(0, 9):  # from the centre out to the edge
                    for off in range(2, 14) if layer == 0 else ():  # sleepers every 4 px
                        if (8 + s * (dy or dx)) % 4 == 2:
                            x, y = (off, 8 + s * dy) if dx == 0 else (8 + s * dx, off)
                            if 0 <= x < 16 and 0 <= y < 16:
                                t.putpixel((x, y), sleeper)
                    for off, c in ((4, steel), (11, steel)) if layer == 1 else ():
                        x, y = (off, 8 + s * dy) if dx == 0 else (8 + s * dx, off)
                        if 0 <= x < 16 and 0 <= y < 16:
                            t.putpixel((x, y), c)
            if len(ds) == 1:  # buffer stop on the open side
                dx, dy = dirs[ds[0]]
                if dx == 0:
                    y0 = 5 if dy > 0 else 8
                    outlined(t, 2, y0, 13, y0 + 3, fill="brick", hi="flame", ol="wine")
                else:
                    x0 = 5 if dx > 0 else 8
                    outlined(t, x0, 2, x0 + 3, 13, fill="brick", hi="flame", ol="wine")
        sheet.alpha_composite(t, (i % 4 * 16, i // 4 * 16))
    save(sheet, "mine/rails.png")

def _arc(cx, cy, r, a):
    """Point on a quarter circle round (cx, cy) that bends into the tile, at angle a (0..pi/2)."""
    import math
    sx, sy = (1 if cx == 0 else -1), (1 if cy == 0 else -1)
    return round(cx + sx * r * math.cos(a) - (0.5 if sx < 0 else 0)), round(cy + sy * r * math.sin(a) - (0.5 if sy < 0 else 0))

def derived():
    """Sprites made from others: violet mushrooms for the Wyrmwood."""
    shroom = swap(Image.open(os.path.join(OUT, "woods", "mushrooms.png")).convert("RGBA"),
                  {"wine": "bruise", "brick": "wyrm", "flame": "orchid", "amber": "orchid",
                   "leaf": "pine", "grass": "moss", "spring": "leaf"})
    save(shroom, "wyrmwood/glow_mushrooms.png")
    for n, pairs in (("wisp", {"bone": "orchid", "ash": "wyrm", "stone": "bruise", "mist": "orchid", "ice": "wyrm"}),
                     ("standing_stone", {"bone": "stone", "ash": "stone", "stone": "slate"})):
        path = os.path.join(OUT, "wyrmwood", n + ".png")
        swap(Image.open(path).convert("RGBA"), pairs).save(path)

# Hearthvale Burning: area 1 in ember and ink only. Greens and woods go to the ink ramp (charred), water turns
# to dark wine with flame glints, ember stays (lit windows read as fire inside).
BURN = {"pine": "ink", "moss": "shadow", "leaf": "shadow", "grass": "slate", "spring": "stone",
        "bark": "ink", "oak": "shadow", "timber": "slate", "straw": "stone", "sand": "ash",
        "night": "ink", "dusk": "shadow", "sky": "shadow", "ice": "wine", "mist": "brick",
        "bruise": "ink", "wyrm": "wine", "orchid": "brick"}
CLOTH = {"brick": "shadow", "flame": "wine", "wine": "ink", "amber": "brick"}  # teepee cloth burnt to rags

def burnt():
    """Burnt copies of area 1: sprites into burning/, tilesets as burnt_path (ash grass / ash path) and
    burnt_water (ash grass / dark water), with their plain-tile variants."""
    for f in ("inn", "mayors_hall", "smithy", "elders_lodge", "teepee_red",
              "teepee_blue", "market_stall", "well", "quest_board", "lamp_post", "barrel", "crate", "signpost",
              "fire_pit", "drying_rack", "bush", "training_dummy"):
        im = swap(Image.open(os.path.join(OUT, "hearthvale", f + ".png")).convert("RGBA"), BURN)
        if f.startswith("teepee") or f in ("market_stall", "drying_rack"):
            im = swap(im, CLOTH)
        save(im, f"burning/{f}.png")
    ruin = os.path.join(OUT, "burning", "ruin_cottage.png")  # PixelLab left the logs brown
    save(swap(Image.open(ruin).convert("RGBA"), BURN), "burning/ruin_cottage.png")
    save(swap(Image.open(os.path.join(OUT, "fields", "fence.png")).convert("RGBA"), BURN), "burning/fence.png")
    # the rest of the town: trees, the gate, the wharf, burnt by the same colour map
    for src, dst in (("oak_tree.png", "oak_tree"), ("woods/pine_tree.png", "pine_tree"), ("fields/gate.png", "gate"),
                     ("hearthvale/wharf.png", "wharf"), ("river/jetty.png", "jetty")):
        save(swap(Image.open(os.path.join(OUT, src)).convert("RGBA"), BURN), f"burning/{dst}.png")
    # Dad, lying against what is left of home: his standing picture turned on its side and set on the ground
    dad = Image.open(os.path.join(OUT, "hearthvale", "characters", "bram_south.png")).convert("RGBA")
    box = dad.getchannel("A").getbbox()
    lying = dad.crop(box).rotate(90, expand=True)
    sheet = Image.new("RGBA", dad.size)
    sheet.alpha_composite(lying, ((dad.width - lying.width) // 2, dad.height - lying.height))
    save(sheet, "burning/bram_lying.png")
    for src, dst in (("grass_path", "burnt_path"), ("water_grass", "burnt_water")):
        save(swap(Image.open(os.path.join(OUT, "tiles", src + ".png")).convert("RGBA"), BURN), f"tiles/{dst}.png")
        shutil.copy(os.path.join(OUT, "tiles", src + ".json"), os.path.join(OUT, "tiles", dst + ".json"))
    for src, dst in (("grass", "ash_grass"), ("dirt", "ash_path"), ("water", "dark_water")):
        save(swap(Image.open(os.path.join(OUT, "tiles", src + "_variants.png")).convert("RGBA"), BURN),
             f"tiles/{dst}_variants.png")

# The ship's walls are drawn here, not by PixelLab: its rims came out wobbly and rocky, and its dark set drew floor
# and wall the same colour. name: (floor, floor seam, wall top, rim). "upper" corners are floor, "lower" wall top.
SHIP = {"lab_wall": ("bone", "mist", "ash", "stone"), "ring_wall": ("shadow", "slate", "ink", "dusk"),
        "under_wall": ("stone", "slate", "shadow", "oak"), "vat_wall": ("slate", "shadow", "ink", "vat"),
        "arch_wall": ("shadow", "ink", "ink", "ice")}

def ship():
    """Wang sets for the ship (lab_wall: the white corridor, ring_wall: the dark ring): flat floor panels with a
    seam every 16 px, a flat wall top, and a straight 2 px rim on the wall side of every edge. Wall faces
    (16x32, standing on the floor below a north wall top, a light strip near the top) are drawn here too."""
    for name, (floor, seam, top, rim) in SHIP.items():
        f, sm, t, r = (NAMED[c] + (255,) for c in (floor, seam, top, rim))
        sheet, meta = Image.new("RGBA", (64, 64)), []
        for i in range(16):
            up = {k: bool(i >> b & 1) for b, k in enumerate(("NW", "NE", "SW", "SE"))}
            is_floor = lambda x, y: x < 0 or x > 15 or y < 0 or y > 15 or up[("N" if y < 8 else "S") + ("W" if x < 8 else "E")]
            ox, oy = i % 4 * 16, i // 4 * 16
            for y in range(16):
                for x in range(16):
                    if is_floor(x, y):
                        c = sm if x == 15 or y == 15 else f
                    elif any(is_floor(x + dx, y + dy) and 0 <= x + dx < 16 and 0 <= y + dy < 16
                             for dx in (-2, -1, 0, 1, 2) for dy in (-2, -1, 0, 1, 2)):
                        c = r
                    else:
                        c = t
                    sheet.putpixel((ox + x, oy + y), c)
            meta.append({"x": ox, "y": oy, "corners": {k: "upper" if v else "lower" for k, v in up.items()}})
        save(sheet, f"tiles/{name}.png")
        json.dump(meta, open(os.path.join(OUT, "tiles", name + ".json"), "w"), indent=1)
        kind = name.split("_")[0]
        for part, corner in (("floor", "upper"), ("top", "lower")):
            m = next(m for m in meta if set(m["corners"].values()) == {corner})
            strip = Image.new("RGBA", (96, 16))
            for j in range(6):
                strip.alpha_composite(sheet.crop((m["x"], m["y"], m["x"] + 16, m["y"] + 16)), (j * 16, 0))
            if kind == "under" and part == "floor":  # concrete: grit and a crack or two
                strip = _concrete(strip)
            save(strip, f"tiles/{kind}_{part}_variants.png")
    for name, (panel, seam, base, light) in {"lab_face": ("ash", "stone", "stone", "ice"),
                                             "ring_face": ("shadow", "ink", "ink", "glow"),
                                             "under_face": ("slate", "shadow", "shadow", "oak"),
                                             "vat_face": ("shadow", "ink", "ink", "vat"),
                                             "arch_face": ("slate", "shadow", "ink", "ice")}.items():
        im = Image.new("RGBA", (16, 32), NAMED[panel] + (255,))
        for y in range(32):
            im.putpixel((15, y), NAMED[seam] + (255,))
        for x in range(16):
            for y in (0, 30, 31):
                im.putpixel((x, y), NAMED[base] + (255,))
            for y in (5, 6):
                im.putpixel((x, y), NAMED[light] + (255,))
        if name == "under_face":  # a rusty pipe runs along the tunnel wall instead of a light strip
            for x in range(16):
                for y, c in ((4, "bark"), (5, "timber"), (6, "oak"), (7, "bark")):
                    im.putpixel((x, y), NAMED[c] + (255,))
        save(im, f"objects/{name}.png")
    glow_pipe()
    vats()
    shelves()
    bench = Image.open(os.path.join(OUT, "ring", "bench.png")).convert("RGBA")  # PixelLab's bench came out brown-green
    grey = Image.merge("RGBA", (*[bench.convert("L")] * 3, bench.getchannel("A")))
    save(subset_snap(grey, ["ink", "shadow", "slate", "stone", "ash"]), "ring/bench.png")

def _concrete(strip):
    import random
    rng, out = random.Random(11), strip.copy()
    for i in range(1, strip.width // 16):
        for _ in range(i // 2 + 1):  # grit, sparse to dense
            x, y = rng.randint(1, 13), rng.randint(1, 13)
            out.putpixel((i * 16 + x, y), NAMED["ash"] + (255,))
            out.putpixel((i * 16 + x, y + 1), NAMED["slate"] + (255,))
        if i == 5:  # a short crack
            x, y = rng.randint(3, 8), rng.randint(3, 8)
            for d in range(5):
                out.putpixel((i * 16 + x + d, y + (d + 1) // 2), NAMED["shadow"] + (255,))
    return out

def glow_pipe():
    """A 16x16 floor conduit for the Vats, laid in runs: an ink channel with a teal tube and a bright core."""
    im = Image.new("RGBA", (16, 16))
    for x in range(16):
        for y, c in ((6, "ink"), (7, "vat"), (8, "glow"), (9, "vat"), (10, "ink")):
            im.putpixel((x, y), NAMED[c] + (255,))
    save(im, "objects/glow_pipe.png")

# Vats with someone in them: (built vat, character sprite in OUT). The figure goes into the liquid as a dark
# silhouette, only over liquid pixels, so the glass rim and glints stay in front.
VAT_FIGURES = {"vat_hilde": "hearthvale/characters/hilde_south.png", "vat_hero": "hearthvale/characters/hero_south.png",
               "vat_bram": "hearthvale/characters/bram_south.png", "vat_farmer": "hearthvale/characters/farmer_south.png"}

def vats():
    vat = Image.open(os.path.join(OUT, "vats", "vat.png")).convert("RGBA")
    w, h = vat.size
    x0, y0, x1, y1 = 9, 20, 24, 33  # the liquid inside the glass, in the built vat's pixels
    body = ["..hhh..", ".hhhhh.", "..sss..", "..sss..", "...s...", ".sssss.", "s.sss.s", "s.sss.s", "s.sss.s",
            "..sss..", "..s.s..", "..s.s..", "..s.s.."]  # a figure floating asleep: hair, then a dark body
    def tank(hair=None):
        out = vat.copy()
        for y in range(y0, y1):
            for x in range(x0, x1):
                c = "glow" if x in (x0 + 1, x0 + 2) else "vat"
                out.putpixel((x, y), NAMED[c] + (255,))
        if hair:
            ox = x0 + (x1 - x0 - 7) // 2
            for y, row in enumerate(body):
                for x, c in enumerate(row):
                    if c != ".":
                        out.putpixel((ox + x, y0 + y), (hair if c == "h" else NAMED["pine"]) + (255,))
        for x, y in ((x1 - 3, y0 + 2), (x1 - 2, y0 + 5), (x1 - 3, y0 + 9), (x0 + 3, y1 - 3)):  # bubbles
            out.putpixel((x, y), NAMED["mist"] + (255,))
        return out
    save(tank(), "vats/vat.png")
    for name, src in VAT_FIGURES.items():
        from collections import Counter
        fig = Image.open(os.path.join(OUT, src)).convert("RGBA")
        top = fig.getchannel("A").getbbox()[1]
        dark = {NAMED[c] for c in ("ink", "shadow", "bark")}
        hair = Counter(p[:3] for y in range(top + 1, top + 5) for x in range(fig.width)
                       if (p := fig.getpixel((x, y)))[3] and p[:3] not in dark).most_common(1)[0][0]
        save(tank(hair), f"vats/{name}.png")

def shelves():
    """The Archive's log shelves, straight on (PixelLab's came out cropped or isometric): a black frame, three
    shelves of glowing cubes, one in eight cubes dark. log_shelf_empty has one cracked cube left."""
    import random
    for name, full in (("log_shelf", True), ("log_shelf_empty", False)):
        rng = random.Random(3)
        im = Image.new("RGBA", (32, 48))
        d = lambda x, y, c: im.putpixel((x, y), NAMED[c] + (255,))
        for y in range(48):
            for x in range(32):
                edge = x in (0, 31) or y in (0, 47)
                d(x, y, "ink" if edge else "shadow" if x in (1, 2, 29, 30) or y in (1, 2) else "ink")
        for top in (3, 17, 31):              # three bays, 14 px each: cubes stand on a slate board
            for x in range(3, 29):
                d(x, top + 12, "slate"); d(x, top + 13, "shadow")
            for i, x in enumerate(range(4, 28, 6)):
                lit = full and rng.random() > 0.12
                if not full and not (top == 17 and i == 2):
                    continue
                for dy in range(4):
                    for dx in range(4):
                        c = ("mist" if dx + dy == 0 else "ice" if dx < 2 or dy < 2 else "sky") if lit else \
                            ("stone" if dx + dy == 0 else "slate")
                        d(x + dx, top + 8 + dy, c)
                if not lit:                  # a crack across the dead cube
                    d(x + 1, top + 9, "ink"); d(x + 2, top + 10, "ink")
        save(im, f"archive/{name}.png")

def whiskers():
    """The vet's cat has four ears (PixelLab drew two): a second, smaller pair between them. Whiskers and the sage
    stand on the map as people, whose sprites are 32 px wide with the feet in the middle: pad them to that."""
    path = os.path.join(OUT, "fields", "whiskers.png")
    cat = Image.open(path).convert("RGBA")
    box = cat.getchannel("A").getbbox()
    out = Image.new("RGBA", (cat.width, cat.height + 1))
    out.alpha_composite(cat, (0, 1))
    mid = (box[0] + box[2]) // 2
    line, fur = NAMED["ink"] + (255,), out.getpixel((box[0] + 2, box[1] + 3))
    for dx in (-2, 1):  # two small ears either side of the middle, on top of the head
        x = mid + dx
        out.putpixel((x, box[1]), line)
        out.putpixel((x, box[1] + 1), line)
        out.putpixel((x + (1 if dx < 0 else -1), box[1] + 1), fur)
    out = out.crop(out.getchannel("A").getbbox())
    for name, im in (("whiskers", out), ("sage", Image.open(os.path.join(OUT, "fields", "sage.png")).convert("RGBA"))):
        padded = Image.new("RGBA", (32, im.height))
        padded.alpha_composite(im, ((32 - im.width) // 2, 0))
        save(padded, f"fields/{name}.png")

def feast_table():
    """The Harvest Feast's long table, 64x28, laid (Henry 2026-12-15: the feast was all talk): planks on trestles,
    a roast rump, Oswin's loaves, a bowl of Mum's sage, plates and mugs."""
    im = Image.new("RGBA", (64, 28))
    d = ImageDraw.Draw(im)
    d.rectangle((2, 12, 61, 19), fill=px("timber"), outline=px("bark"))  # the top, seen a little from above
    d.line((3, 13, 60, 13), fill=px("straw"))
    d.rectangle((2, 20, 61, 21), fill=px("oak"), outline=px("bark"))  # its front edge
    for x in (6, 30, 54):  # trestle legs
        d.rectangle((x, 22, x + 3, 26), fill=px("oak"), outline=px("bark"))
    for x in (8, 22, 40, 52):  # plates
        d.ellipse((x - 3, 15, x + 3, 18), fill=px("bone"), outline=px("ash"))
    d.ellipse((24, 6, 38, 15), fill=px("oak"), outline=px("bark"))  # the rump, glazed
    d.ellipse((26, 7, 34, 11), fill=px("timber"))
    d.point((28, 8), fill=px("amber"))
    d.line((37, 8, 41, 6), fill=px("bone"))  # its bone
    d.point((42, 5), fill=px("bone"))
    for x in (8, 15):  # loaves
        d.ellipse((x - 3, 9, x + 4, 15), fill=px("straw"), outline=px("timber"))
        d.line((x - 1, 11, x + 2, 11), fill=px("sand"))
    d.ellipse((45, 10, 53, 16), fill=px("stone"), outline=px("slate"))  # the sage, in a bowl
    for x, y in ((47, 10), (49, 9), (51, 10), (48, 11), (50, 11)):
        d.point((x, y), fill=px("leaf"))
    for x in (57, 60):  # mugs
        d.rectangle((x - 1, 10, x + 1, 15), fill=px("ash"), outline=px("slate"))
        d.point((x, 10), fill=px("amber"))
    save(im, "interiors/feast_table.png")

def spit_roast():
    """The mended roasting spit before the inn's fire, 32x28: two iron stands, the new grey rod Harl made from the
    golem's plate, a rump on it, a drip tray."""
    im = Image.new("RGBA", (32, 28))
    d = ImageDraw.Draw(im)
    for x in (3, 27):  # forked stands
        d.line((x, 8, x, 25), fill=px("slate"))
        d.line((x + 1, 8, x + 1, 25), fill=px("shadow"))
        d.point((x - 1, 7), fill=px("slate"))
        d.point((x + 2, 7), fill=px("slate"))
        d.line((x - 2, 26, x + 3, 26), fill=px("shadow"))
    d.line((2, 9, 29, 9), fill=px("ash"))  # the rod: grey, not iron
    d.line((2, 10, 29, 10), fill=px("stone"))
    d.ellipse((9, 5, 22, 16), fill=px("oak"), outline=px("bark"))  # the rump
    d.ellipse((11, 6, 18, 10), fill=px("timber"))
    d.point((13, 7), fill=px("amber"))
    d.rectangle((8, 21, 23, 23), fill=px("slate"), outline=px("shadow"))  # drip tray
    d.line((10, 22, 21, 22), fill=px("straw"))
    save(im, "interiors/spit_roast.png")

AREAS = ("hearthvale", "fields", "woods", "river", "mine", "wyrmwood", "irondoor", "burning", "corridor", "ring",
         "undercroft", "vats", "archive", "surface", "interiors")
# What else each area's build draws in code, after its PixelLab sprites. "core" is the loose sprites and tilesets.
EXTRA = {"fields": [fences, whiskers], "river": [millstone, wheel_frames], "mine": [support, lantern, rails, shaft, ladder, bedroll, dome_wall, golem_rust, drone_wreck],
         "wyrmwood": [derived], "burning": [burnt],
         "interiors": [feast_table, spit_roast]}

def core():
    elf()
    house()
    pixellab_sprites()
    tilesets()
    save(recolour(Image.open(os.path.join(ART, "2022", "tiles", "tuft.png")), {"006b46": "moss"}), "tiles/tuft.png")

def build(name):
    """Rebuild one area's textures (or "core", or "ship": the ship walls, vats and shelves) and nothing else.
    Every other file in assets/textures stays as it is: walk sheets, backdrops, the font and the title are made by
    other scripts, and some textures were touched up after a build."""
    if name == "core":
        core()
    elif name == "ship":
        ship()
    else:
        area(name)
        for step in EXTRA.get(name, []):
            step()

def run(args):
    names = list(AREAS) + ["core", "ship"]
    if not args or any(a not in names for a in args):
        raise SystemExit("usage: build.py <area> [<area> ...]\n  areas: " + " ".join(names) +
                         "\nRebuilds only the textures of the areas named; nothing else in assets/textures is touched.")
    for name in args:
        build(name)
    import retouch  # the redraws and repairs by hand, which the build above has undone
    retouch.main()

if __name__ == "__main__":
    import sys
    run(sys.argv[1:])
