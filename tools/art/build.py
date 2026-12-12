"""Build every game texture in assets/textures/ from the sources in art/.

- art/2022: Henry's house and elf, cleaned up here (palette, grid size, hair shading, a stone footing).
- art/pixellab: sprites drawn by PixelLab (requests in art/pixellab/requests), snapped to the palette.
- art/pixellab/tilesets: Wang tilesets (16 px), snapped along the palette's ramps.
- art/2012: bow and coin icons, still the best we have.

Run: python3 tools/art/build.py
"""
import base64, io, json, os, shutil
from PIL import Image
from palette import NAMED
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
    """14x25 frames (4 columns: steps; 4 rows: down, left, right, up) -> 16x32 frames with a ground shadow."""
    src = recolour(Image.open(os.path.join(ART, "2022", "player.png")), HERO)
    sheet = Image.new("RGBA", (64, 128))
    for row in range(4):
        for col in range(4):
            f = shade_hair(src.crop((col * 14, row * 25, col * 14 + 14, row * 25 + 25)))
            ox, oy = col * 16 + 1, row * 32 + 3
            for x in range(3, 11):  # shadow under the feet, one row below the frame's last row
                sheet.putpixel((ox + x, oy + 25), px("shadow") if 4 <= x <= 9 else (0, 0, 0, 0))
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
}

def tilesets():
    """Each tileset becomes a 4x4 sheet plus a JSON of each tile's position and corners.

    Terrains ("upper" / "lower" corners): grass_path grass/dirt, water_grass grass/water, grass_crops
    grass/crops, forest_path forest floor/dirt, sand_water water/sand.
    """
    for name, (bases, step, plain) in TILESETS.items():
        data = json.load(open(os.path.join(ART, "pixellab", "tilesets", name + ".json")))["tileset"]["tiles"]
        tiles = [Image.open(io.BytesIO(base64.b64decode(t["image"]["base64"]))) for t in data]
        snapped = ramp_snap(_strip(tiles), bases, step)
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

def save_variants(sheet, meta, corner, dst, seed):
    m = next(m for m in meta if set(m["corners"].values()) == {corner})
    tile = sheet.crop((m["x"], m["y"], m["x"] + 16, m["y"] + 16))
    vs = variants(tile, seed=seed)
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

def area(name):
    """Every sprite of an area batch (art/pixellab/<name>, and its characters) -> assets/textures/<name>."""
    folder = os.path.join(ART, "pixellab", name)
    spec = json.load(open(os.path.join(folder, "spec.json")))["items"]
    for item, args in spec.items():
        path = os.path.join(folder, item + ".png")
        if not os.path.exists(path):
            continue
        im = recolour(Image.open(path))
        opts = args[3] if len(args) > 3 else {}
        if "keep" in opts:  # [[x0, y0, x1, y1], ...] in raw pixels, ends exclusive: the rest is drawn-in ground
            im = keep(im, opts["keep"])
        if "erase" in opts:
            for x0, y0, x1, y1 in opts["erase"]:
                im.paste((0, 0, 0, 0), (x0, y0, x1, y1))
        im = im.crop(im.getchannel("A").getbbox())
        if opts.get("style", "").endswith("_style"):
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
        save(im, f"{name}/{item}.png")
    chars = os.path.join(folder, "characters")
    if os.path.isdir(chars):
        for f in sorted(os.listdir(chars)):
            save(recolour(Image.open(os.path.join(chars, f))), f"{name}/characters/{f}")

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

def run():
    if os.path.isdir(OUT):
        shutil.rmtree(OUT)
    elf()
    house()
    pixellab_sprites()
    tilesets()
    save(recolour(Image.open(os.path.join(ART, "2022", "tiles", "tuft.png")), {"006b46": "moss"}), "tiles/tuft.png")
    for name in ("hearthvale", "fields", "woods", "river"):
        area(name)
    fences()

if __name__ == "__main__":
    run()
