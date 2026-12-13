"""Size rules: a mock game screen at the virtual resolution, plus the size classes."""
import json, os
from PIL import Image
from PIL import ImageDraw
from ground import pick as plain_pick
from palette import NAMED as P
from sheets import ROOT, OUT, BG, scale

TEX = os.path.join(ROOT, "assets", "textures")
T = lambda p: Image.open(os.path.join(TEX, p)).convert("RGBA")
VW, VH, GRID = 480, 270, 16

def wang(name):
    sheet, meta = T(f"tiles/{name}.png"), json.load(open(os.path.join(TEX, "tiles", name + ".json")))
    return {tuple(m["corners"][k] == "upper" for k in ("NW", "NE", "SW", "SE")):
            sheet.crop((m["x"], m["y"], m["x"] + 16, m["y"] + 16)) for m in meta}

def ground(cols, rows, path, water):
    """path(x, y) / water(x, y) say what is at each grid vertex."""
    import random
    gp, wg = wang("grass_path"), wang("water_grass")
    strip = lambda n: [T(f"tiles/{n}_variants.png").crop((i * 16, 0, i * 16 + 16, 16)) for i in range(6)]
    var = {"grass": strip("grass"), "dirt": strip("dirt"), "water": strip("water")}
    pick = lambda kind, x, y: plain_pick(var[kind], x, y)
    im = Image.new("RGBA", (cols * 16, rows * 16))
    for y in range(rows):
        for x in range(cols):
            cs = [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)]
            if any(water(*c) for c in cs):  # water is "lower" in its set, grass "upper"
                key = tuple(not water(*c) for c in cs)
                tile = pick("water", x, y) if not any(key) else wg[key]
            else:
                key = tuple(not path(*c) for c in cs)  # grass is upper
                tile = pick("grass", x, y) if all(key) else pick("dirt", x, y) if not any(key) else gp[key]
            im.alpha_composite(tile, (x * 16, y * 16))
    return im

def screen(grid=False):
    path = lambda x, y: y in (10, 11) or (x in (5, 6) and y >= 10 and y <= 13) or (x in (21, 22) and 4 <= y <= 10)
    water = lambda x, y: y >= 15 or (y == 14 and 12 <= x <= 17)
    im = ground(30, 17, path, water).crop((0, 0, VW, VH))
    put = lambda s, x, y: im.alpha_composite(s, (x, y - s.height))  # y = bottom edge
    put(T("oak_tree.png"), 0, 140)
    put(T("house.png"), 48, 152)
    put(T("house.png"), 192, 152)
    put(T("oak_tree.png"), 128, 120)
    put(T("teepee.png"), 384, 150)
    put(T("double_teepee.png"), 280, 120)
    put(T("objects/mine_entrance.png"), 400, 96)
    put(T("objects/rock.png"), 350, 200)
    put(T("oak_tree.png"), 400, 250)
    hero = T("player.png")
    put(hero.crop((0, 0, 16, 32)), 240, 184)          # facing down
    put(hero.crop((32, 64, 48, 96)), 150, 184)        # walking right
    put(T("enemies/eyeball.png"), 300, 232)
    for i, n in enumerate(("sword", "bow", "coins", "potion_red", "potion_blue")):
        put(T(f"items/{n}.png"), 8 + i * 20, VH - 4)
    if grid:
        for x in range(0, VW, GRID):
            for y in range(0, VH, 4):
                im.putpixel((x, y), P["ink"] + (255,))
        for y in range(0, VH, GRID):
            for x in range(0, VW, 4):
                im.putpixel((x, y), P["ink"] + (255,))
    return im

def size_classes():
    classes = [("tile", 16, 16), ("icon", 16, 16), ("hero", 16, 32), ("Curator", 16, 32),
               ("small foe", 24, 24), ("medium foe", 32, 32), ("large foe", 48, 48), ("boss", 96, 96),
               ("touch target", 36, 36)]
    k = 3
    w = sum(c[1] * k + 24 for c in classes) + 16
    out = Image.new("RGBA", (w, 96 * k + 40), BG + (255,))
    d = ImageDraw.Draw(out)
    x = 16
    for name, cw, ch in classes:
        y = 96 * k + 8 - ch * k
        d.rectangle([x, y, x + cw * k - 1, y + ch * k - 1], outline=P["ash"])
        art = {"hero": lambda: T("player.png").crop((0, 0, 16, 32)), "icon": lambda: T("items/sword.png"),
               "tile": lambda: T("tiles/grass.png").crop((0, 0, 16, 16)),
               "medium foe": lambda: T("enemies/eyeball.png")}.get(name)
        if art:
            out.alpha_composite(scale(art(), k), (x, y))
        if name == "Curator":
            d.rectangle([x + 4 * k, y + 2 * k, x + 11 * k, y + 8 * k], fill=P["ice"])
            d.rectangle([x + 3 * k, y + 8 * k, x + 12 * k, y + 32 * k - 1], fill=P["dusk"])
            d.rectangle([x + 5 * k, y + 4 * k, x + 6 * k - 1, y + 5 * k - 1], fill=P["flame"])
            d.rectangle([x + 9 * k, y + 4 * k, x + 10 * k - 1, y + 5 * k - 1], fill=P["flame"])
        d.text((x, 96 * k + 14), name, fill=P["bone"])
        d.text((x, 96 * k + 26), f"{cw}x{ch}", fill=P["ash"])
        x += cw * k + 24
    return out

if __name__ == "__main__":
    scale(screen(), 2).save(os.path.join(OUT, "screen-mock.png"))
    size_classes().save(os.path.join(OUT, "sizes.png"))
