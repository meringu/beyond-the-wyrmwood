"""Redraws chosen from PixelLab's candidates (art/pixellab/picked/<name>_<seed>.png), and repairs by hand: fixed pixels painted
on the built texture. Pictures with a burnt copy get a new one (build.py BURN). Run as part of make.py, after build.py."""
import os, random
from PIL import Image, ImageDraw
from build import BURN, CLOTH, OUT, swap
from palette import NAMED
from recolour import recolour
from common import ROOT

PICKED = os.path.join(ROOT, "art", "pixellab", "picked")
CLEAR = (0, 0, 0, 0)


def px(n):
    return NAMED[n] + (255,)


def pick(name):
    """A chosen PixelLab picture in the game's colours, cut to its drawing, its pin holes closed."""
    im = recolour(Image.open(os.path.join(PICKED, name + ".png"))).convert("RGBA")
    return im


def cut(im):
    return im.crop(im.getchannel("A").getbbox())


def load(path):
    return Image.open(os.path.join(OUT, path + ".png")).convert("RGBA")


def save(im, path):
    close_holes(im).save(os.path.join(OUT, path + ".png"))


def holes(im, most):
    """Groups of see-through pixels shut in on all sides by the drawing, `most` pixels or fewer."""
    w, h = im.size
    a = im.getchannel("A").load()
    seen, found = set(), []
    for y in range(h):
        for x in range(w):
            if a[x, y] or (x, y) in seen:
                continue
            group, todo, edge = [], [(x, y)], False
            seen.add((x, y))
            while todo:
                cx, cy = todo.pop()
                group.append((cx, cy))
                for nx, ny in ((cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)):
                    if not (0 <= nx < w and 0 <= ny < h):
                        edge = True
                    elif not a[nx, ny] and (nx, ny) not in seen:
                        seen.add((nx, ny))
                        todo.append((nx, ny))
            if not edge and len(group) <= most:
                found.append(group)
    return found


def close_holes(im, most=3):
    for group in holes(im, most):
        for p in group:
            im.putpixel(p, px("ink"))
    return im


def clear(im, x0, y0, x1, y1):
    im.paste(CLEAR, (x0, y0, x1 + 1, y1 + 1))


def edge(im, colour="ink"):
    """An outline on the drawing's own outermost pixels, where a cut left it bare."""
    a = im.getchannel("A").copy().load()
    for y in range(im.height):
        for x in range(im.width):
            if a[x, y] and any(not (0 <= x + i < im.width and 0 <= y + j < im.height) or not a[x + i, y + j]
                               for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                im.putpixel((x, y), px(colour))
    return im


def person(im, w=32):
    """Padded to stand on the map as a person: 32 px wide, feet in the middle."""
    out = Image.new("RGBA", (max(w, im.width), im.height))
    out.alpha_composite(im, ((out.width - im.width) // 2, 0))
    return out


def ascii_art(rows, key):
    im = Image.new("RGBA", (max(map(len, rows)), len(rows)))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c not in ". ":
                im.putpixel((x, y), px(key[c]))
    return im


def eyes(im, spots):
    """Eyes two px wide and three tall, a glint in the corner, white behind them."""
    for x, y, white in spots:
        d = ImageDraw.Draw(im)
        d.rectangle((x, y, x + 1, y + 2), fill=px("ink"))
        im.putpixel((x, y), px("bone"))
        if white is not None:
            d.line((x + white, y, x + white, y + 2), fill=px("bone"))


# ---------------------------------------------------------------------------------------------- beasts

def cow():
    im = pick("cow_2")
    d = ImageDraw.Draw(im)
    d.rectangle((20, 18, 23, 22), fill=px("timber"))   # the one eye it came with
    d.rectangle((13, 18, 14, 21), fill=px("bone"))
    eyes(im, [(13, 15, None), (13, 19, None), (20, 15, 2), (20, 19, 2)])
    save(cut(im), "hearthvale/cow")


def calf():
    im = pick("calf_1")
    d = ImageDraw.Draw(im)
    d.rectangle((12, 12, 14, 15), fill=px("timber"))
    eyes(im, [(7, 8, None), (6, 12, None), (12, 8, 2), (12, 12, 2)])
    save(person(cut(im)), "undercroft/calf")


def whiskers():
    rows = ["......#.....#......",
            ".....#p#...#p#.....",
            "#....#pp#.#pp#....#",
            "##..#gpgg#ggpg#..##",
            "#p##ggggsgsgggg##p#",
            "#pp#gggsgsgsggg#pp#",
            ".#p#ggggggggggg#p#.",
            "..##googggggoog##..",
            "...#gnnglplgnng#...",
            "....#gglllllgg#....",
            ".....#########.....",
            "....#gglllllgg#....",
            "...#ggglllllggg#...",
            "...#ggsglllgsgg#...",
            "...#gwwgglggwwg#...",
            "....###########...."]
    im = ascii_art(rows, {"#": "ink", "g": "stone", "s": "slate", "p": "skin", "l": "ash", "o": "gold", "n": "ink", "w": "bone"})
    tail = Image.new("RGBA", (im.width + 8, im.height))
    tail.alpha_composite(im, (4, 0))
    for x, y in ((20, 14), (21, 13), (22, 12), (22, 11), (22, 10), (21, 9)):
        for i, j in ((0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)):
            if not tail.getpixel((x + i, y + j))[3]:
                tail.putpixel((x + i, y + j), px("ink"))
        tail.putpixel((x, y), px("stone"))
    save(person(tail), "fields/whiskers")


def smith():
    """Harl's third arm, up and waving, behind him."""
    arms = {"south": (8, 14, 3, 5), "south-east": (10, 14, 5, 5), "east": (12, 13, 6, 5), "north-east": (21, 14, 26, 5),
            "north": (24, 13, 29, 5), "north-west": (22, 13, 27, 5), "west": (19, 13, 25, 5), "south-west": (9, 13, 4, 5)}
    for way, (x0, y0, x1, y1) in arms.items():
        path = f"interiors/characters/smith_{way}"
        body = load(path)
        if body.info.get("arms") or body.getpixel((x1, y1))[3]:
            continue
        arm = Image.new("RGBA", body.size)
        d = ImageDraw.Draw(arm)
        d.line((x0, y0, x1, y1 + 3), fill=px("ink"), width=5)
        d.rectangle((x1 - 2, y1 - 2, x1 + 2, y1 + 2), fill=px("ink"))
        d.line((x0, y0, x1, y1 + 2), fill=px("amber"), width=3)
        d.line((x0 + 1, y0, x1 + 1, y1 + 2), fill=px("straw"), width=1)
        d.rectangle((x1 - 1, y1 - 1, x1 + 1, y1 + 1), fill=px("skin"))
        arm.putpixel((x1, y1 - 2), px("skin"))
        arm.alpha_composite(body)
        save(arm, path)


def rust_golem():
    """The shadow PixelLab baked in under it, and the scraps it stood on, gone."""
    for name in ("rust_golem", "drone_wreck"):
        im = load(f"mine/{name}")
        for y in range(39, im.height):
            for x in range(im.width):
                if y > 43 or x < 10 + (y - 39) or x > 41 - (y - 39) * 2:
                    im.putpixel((x, y), CLEAR)
        save(close_holes(edge_bottom(im), 20), f"mine/{name}")


def edge_bottom(im):
    for x in range(im.width):
        col = [y for y in range(im.height) if im.getpixel((x, y))[3]]
        if col:
            im.putpixel((x, col[-1]), px("ink"))
    return im


# ---------------------------------------------------------------------------------------------- the town

def mayors_hall():
    """The side roofs were cut off straight: they slope out to eaves now. The grass at its foot is gone."""
    im = load("hearthvale/mayors_hall")
    src = im.copy()
    for y in range(31, 50):
        x0 = 12 - (y - 31) * 9 // 18
        for x in range(0, 24):
            mirror = im.width - 1 - x
            for at, s in ((x, max(x, 8)), (mirror, im.width - 1 - max(x, 8))):
                c = src.getpixel((s, y))
                if not c[3]:
                    c = px("ink")
                if x < x0:
                    im.putpixel((at, y), CLEAR)
                elif x < x0 + 2 or y in (31, 49):
                    im.putpixel((at, y), px("ink") if x == x0 or y in (31, 49) else px("ash"))
                elif x < 14:
                    im.putpixel((at, y), c)
    d = ImageDraw.Draw(im)
    for x0, x1 in ((7, 22), (57, 72)):
        d.rectangle((x0 + 1, 71, x1 - 1, 72), fill=px("stone"))
        d.line((x0 + 1, 71, x1 - 1, 71), fill=px("slate"))
        d.line((x0, 73, x1, 73), fill=px("ink"))
    save(im, "hearthvale/mayors_hall")


def inn():
    im = load("hearthvale/inn")
    clear(im, 0, 45, 13, 63)                           # half a lean-to, cut off
    ImageDraw.Draw(im).line((14, 45, 14, 63), fill=px("ink"))
    clear(im, 67, 38, 79, 63)                          # a ledge sticking out of nothing
    clear(im, 50, 0, 60, 5)                            # the chimney's bent pipe
    d = ImageDraw.Draw(im)
    d.rectangle((48, 5, 56, 7), fill=px("stone"), outline=px("ink"))
    d.line((14, 63, 66, 63), fill=px("ink"))
    d.rectangle((35, 62, 46, 63), fill=px("stone"))
    save(im, "hearthvale/inn")


def smithy():
    im = load("hearthvale/smithy")
    roof = {NAMED["moss"]: "wine", NAMED["leaf"]: "brick", NAMED["grass"]: "brick", NAMED["pine"]: "wine", NAMED["spring"]: "flame"}
    wall = {NAMED["moss"]: "bark", NAMED["leaf"]: "oak", NAMED["grass"]: "timber", NAMED["pine"]: "bark", NAMED["spring"]: "straw"}
    for y in range(im.height):
        for x in range(im.width):
            c = im.getpixel((x, y))
            if c[3] and c[:3] in roof:
                im.putpixel((x, y), px((roof if y < 39 else wall)[c[:3]]))
            elif c[3] and y < 39 and c[:3] == NAMED["gold"]:
                im.putpixel((x, y), px("flame"))
    save(im, "hearthvale/smithy")


def feet(name, top, posts):
    """Grass or ground painted under a post sprite comes off; its posts run down to the bottom row."""
    im = load(f"hearthvale/{name}")
    above = [[im.getpixel((x, top - 1)) for x in range(a, b + 1)] for a, b in posts]
    clear(im, 0, top, im.width - 1, im.height - 1)
    for (a, _), row in zip(posts, above):
        for i, c in enumerate(row):
            for y in range(top, im.height):
                im.putpixel((a + i, y), px("ink") if y == im.height - 1 and c[3] else c)
    save(im, f"hearthvale/{name}")


def market_stall():
    """A green lump stood behind it, and its awning was lower than the hero's head: the lump goes, the posts grow."""
    im = load("hearthvale/market_stall")
    if im.getpixel((20, 4))[3]:                        # done already
        return
    clear(im, 0, 0, 3, 22); clear(im, 0, 0, 12, 9)
    greens = [NAMED[n] for n in ("moss", "leaf", "grass", "pine", "spring")]
    for y in range(24):
        for x in range(12):
            if im.getpixel((x, y))[:3] in greens:
                im.putpixel((x, y), CLEAR)
    d = ImageDraw.Draw(im)
    d.line((5, 10, 12, 10), fill=px("wine")); d.line((4, 11, 4, 17), fill=px("wine"))
    awning, posts = im.crop((0, 9, 32, 18)), im.crop((0, 18, 32, 19))
    clear(im, 0, 0, 31, 17)
    im.paste(awning, (0, 1))
    for y in range(10, 18):
        im.paste(posts, (0, y))
    save(im, "hearthvale/market_stall")


def crate():
    im = Image.new("RGBA", (16, 16))
    d = ImageDraw.Draw(im)
    d.rectangle((0, 2, 15, 15), fill=px("timber"), outline=px("ink"))
    d.rectangle((1, 3, 14, 5), fill=px("sand")); d.line((1, 6, 14, 6), fill=px("bark"))
    d.line((5, 3, 5, 5), fill=px("straw")); d.line((10, 3, 10, 5), fill=px("straw"))
    for y in (10,):
        d.line((3, y, 12, y), fill=px("oak"))
    d.rectangle((1, 7, 2, 14), fill=px("straw")); d.rectangle((13, 7, 14, 14), fill=px("straw"))
    d.line((3, 13, 12, 8), fill=px("straw"), width=2)
    d.line((3, 14, 12, 14), fill=px("oak"))
    save(im, "hearthvale/crate")


def bush():
    """A leafy round clump, lit from the top left, instead of a green ball."""
    rng = random.Random(4)
    im = Image.new("RGBA", (22, 18))
    d = ImageDraw.Draw(im)
    blobs = [(1, 7, 11, 16), (10, 7, 20, 16), (5, 1, 16, 12)]
    for b in blobs:
        d.ellipse(b, fill=px("ink"))
    for x0, y0, x1, y1 in blobs:
        d.ellipse((x0 + 1, y0 + 1, x1 - 1, y1 - 1), fill=px("moss"))
        d.ellipse((x0 + 1, y0 + 1, x1 - 3, y1 - 3), fill=px("leaf"))
        d.ellipse((x0 + 2, y0 + 2, x1 - 5, y1 - 5), fill=px("grass"))
    for _ in range(26):
        x, y = rng.randrange(2, 19), rng.randrange(2, 15)
        c = im.getpixel((x, y))
        if c == px("grass"):
            im.putpixel((x, y), px(rng.choice(("spring", "leaf"))))
        elif c == px("leaf"):
            im.putpixel((x, y), px(rng.choice(("moss", "grass"))))
        elif c == px("moss"):
            im.putpixel((x, y), px("leaf"))
    save(cut(im), "hearthvale/bush")


def teepees():
    red = pick("teepee_red_2")
    clear(red, 0, 60, 63, 63)
    save(edge_bottom(cut(red)), "hearthvale/teepee_red")
    blue = pick("teepee_blue_2")
    clear(blue, 0, 8, 22, 18)                          # a flap blowing off its top
    for y in range(12, 22):
        clear(blue, 0, y, 27 - (y - 12) // 2 - 1, y)
        blue.putpixel((27 - (y - 12) // 2, y), px("ink"))
    clear(blue, 0, 62, 63, 63)
    save(cut(blue), "hearthvale/teepee_blue")


def taller(path, blocks):
    """More rows in a house whose door was half the hero's height: each (first, last, times) block of rows repeats."""
    im = load(path)
    if im.height > 48:                                 # done already
        return None
    rows = list(range(im.height))
    for first, last, times in sorted(blocks, reverse=True):
        rows[last + 1:last + 1] = list(range(first, last + 1)) * times
    out = Image.new("RGBA", (im.width, len(rows)))
    for y, row in enumerate(rows):
        out.paste(im.crop((0, row, im.width, row + 1)), (0, y))
    return out


def cottages():
    im = taller("hearthvale/cottage_blue", [(23, 26, 1), (41, 43, 3)])
    if im:
        save(im, "hearthvale/cottage_blue")
    im = load("hearthvale/cottage_red")
    if im.height == 48:
        clear(im, 0, 29, 5, 47); clear(im, 57, 29, 63, 47)  # firewood and weeds, half of them cut off
        im.save(os.path.join(OUT, "hearthvale/cottage_red.png"))
        im = taller("hearthvale/cottage_red", [(19, 22, 1), (40, 40, 8)])
        save(im, "hearthvale/cottage_red")
    im = taller("burning/ruin_cottage", [(38, 41, 2)])
    if im:
        ImageDraw.Draw(im).rectangle((4, 54, 59, 55), fill=px("ink"))
        save(im, "burning/ruin_cottage")


def scrap_teepees():
    """The Discards' teepees, sheet metal on poles: the town's, in rust and steel, with seams and rivets."""
    rust = {"bone": "timber", "sand": "oak", "straw": "bark", "brick": "slate", "wine": "shadow"}
    steel = {"bone": "ash", "sand": "stone", "straw": "slate", "brick": "dusk", "wine": "night"}
    for name, colours in (("scrap_teepee", rust), ("scrap_teepee_blue", steel)):
        im = load("hearthvale/teepee_red")
        hide = {NAMED["bone"], NAMED["sand"]}
        sheet = [(x, y) for y in range(im.height) for x in range(im.width) if im.getpixel((x, y))[:3] in hide and im.getpixel((x, y))[3]]
        im = swap(im, colours)
        seam, light = ("bark", "straw") if name == "scrap_teepee" else ("slate", "bone")
        for x, y in sheet:
            if y % 9 == 2:
                im.putpixel((x, y), px(seam))
            elif y % 9 == 4 and x % 5 == 2:
                im.putpixel((x, y), px(light))
        save(im, "undercroft/" + name)


def lamp_post():
    save(cut(pick("lamp_post_1")), "hearthvale/lamp_post")


def training_dummy():
    im = pick("training_dummy_1")
    clear(im, 0, 43, 13, 47); clear(im, 18, 43, 31, 47)
    d = ImageDraw.Draw(im)
    d.rectangle((14, 42, 17, 47), fill=px("ink")); d.rectangle((15, 42, 16, 46), fill=px("timber"))
    im.paste(im.crop((0, 44, 32, 48)), (0, 38)); clear(im, 0, 42, 31, 47)   # a shorter post: it stood twice the hero's height
    save(cut(im), "hearthvale/training_dummy")


def vet_cottage():
    im = pick("vet_cottage_2")
    clear(im, 0, 54, 12, 63); clear(im, 48, 54, 63, 63)  # it stood on little claws
    d = ImageDraw.Draw(im)
    d.line((10, 54, 24, 54), fill=px("ink")) if False else None
    for x0, x1 in ((13, 23), (39, 47)):
        for y in range(54, 59):
            d.line((x0, y, x1, y), fill=px("stone" if y < 57 else "slate"))
        d.line((x0, 59, x1, 59), fill=px("ink"))
    d.line((12, 54, 12, 59), fill=px("ink")); d.line((48, 54, 48, 59), fill=px("ink"))
    d.line((10, 54, 12, 54), fill=px("ink")); d.line((48, 54, 51, 54), fill=px("ink"))
    save(cut(im), "fields/vet_cottage")


def flames():
    """Fire with no logs under it, for a roof; and smoke that thins and drifts as it goes up."""
    im = pick("roof_fire_1")
    clear(im, 0, 24, 31, 31)
    for x, n in enumerate((0, 0, 0, 0, 0, 0, 0, 3, 2, 1, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 1, 2, 3, 4)):
        if n:
            clear(im, x, 24 - n, x, 24)
    im = cut(im)
    tall = Image.new("RGBA", (im.width, im.height + 48))  # clear rows under it: it stands in front of the house
    tall.alpha_composite(im)
    tall.save(os.path.join(OUT, "burning/flames.png"))
    rng = random.Random(8)
    out = Image.new("RGBA", (40, 56))
    d = ImageDraw.Draw(out)
    puffs = []
    for i in range(22):
        t = i / 21                                     # 0 at the fire, 1 at the top
        r = 3 + t * 7
        puffs.append((17 + t * 9 + rng.uniform(-3, 3) * (0.4 + t), 52 - t * 44, r, t))
    for x, y, r, t in puffs:
        d.ellipse((x - r, y - r * .8, x + r, y + r * .8), fill=px("slate" if t < .45 else "stone"))
    for x, y, r, t in puffs:
        d.ellipse((x - r * .75, y - r * .75, x + r * .35, y + r * .2), fill=px("stone" if t < .45 else "ash"))
    for y in range(56):                                # it thins towards the top
        for x in range(40):
            if y < 22 and (x + y) % 2 and rng.random() < (22 - y) / 18:
                out.putpixel((x, y), CLEAR)
    cut(out).save(os.path.join(OUT, "burning/smoke.png"))


# ---------------------------------------------------------------------------------------------- below and above

def small():
    for name, path in (("slime_1", "mine/slime"), ("eel_3", "river/eel"), ("drying_rack_3", "hearthvale/drying_rack"),
                       ("shop_stall_1", "undercroft/shop_stall"), ("fur_rug_3", "interiors/furs")):
        im = cut(pick(name))
        save(person(im) if path.startswith(("mine", "river")) else im, path)


def work_lamp():
    """A bulb in a wire cage on a pole with three feet."""
    foot = pick("work_lamp_1").crop((8, 24, 24, 47))
    im = Image.new("RGBA", (16, 36))
    im.alpha_composite(foot, (0, 13))
    d = ImageDraw.Draw(im)
    d.ellipse((3, 1, 12, 11), fill=px("amber"), outline=px("ink"))
    d.ellipse((5, 3, 10, 9), fill=px("gold")); d.rectangle((6, 4, 8, 6), fill=px("bone"))
    d.rectangle((4, 10, 11, 14), fill=px("slate"), outline=px("ink"))
    d.line((5, 12, 10, 12), fill=px("stone"))
    save(im, "undercroft/work_lamp")


def cairn():
    im = pick("cairn_1")
    def hand(x, y):
        d = ImageDraw.Draw(im)
        d.rectangle((x, y + 3, x + 4, y + 6), fill=px("brick"))
        for i, top in ((0, 1), (2, 0), (4, 1)):
            d.line((x + i, y + top, x + i, y + 3), fill=px("brick"))
        im.putpixel((x + 5, y + 4), px("brick"))
    hand(11, 22); hand(22, 25)
    d = ImageDraw.Draw(im)
    d.line((19, 9, 26, 9), fill=px("brick"), width=2)
    for x, y in ((23, 7), (24, 7), (24, 8), (25, 8), (25, 11), (24, 11), (24, 12), (23, 12)):
        im.putpixel((x, y), px("brick"))
    save(cut(im), "surface/cairn")


def director():
    im = pick("director_1")
    for y, n in ((60, 0), (61, 1), (62, 2), (63, 5)):  # the hem of the coat, rounded
        xs = [x for x in range(64) if im.getpixel((x, y))[3]]
        for x in xs:
            if x - xs[0] < n or xs[-1] - x < n:
                im.putpixel((x, y), CLEAR)
    for x in range(64):
        if im.getpixel((x, 63))[3]:
            im.putpixel((x, 63), px("ink"))
    for x in (27, 28, 32, 33):                         # two lights for eyes
        im.putpixel((x, 17), px("glow"))
    im.putpixel((28, 18), px("vat")); im.putpixel((32, 18), px("vat"))
    save(im, "spire/director")


def spire():
    """The Spire's foot: four white legs round a dark shaft with a light in it, steps up to a tall door."""
    im = pick("spire_base_4").crop((4, 0, 124, 122))
    save(im, "surface/spire_base")
    # the door fills the shaft between the two front legs, at the top of the steps, so the legs frame it. The shaft is x 51 to 64 of the foot; the door's picture starts at x 40
    for open_, extra in ((False, 22), (True, 24)):
        door = Image.new("RGBA", (32, 48 + extra))
        d = ImageDraw.Draw(door)
        d.rectangle((10, 2, 25, 46), fill=px("ink"))
        d.rectangle((11, 3, 24, 6), fill=px("ash")); d.line((11, 3, 24, 3), fill=px("mist")); d.line((13, 5, 22, 5), fill=px("glow"))   # lintel
        d.line((11, 7, 24, 7), fill=px("ink"))
        if open_:
            d.rectangle((11, 8, 24, 46), fill=px("bone"))
            d.rectangle((11, 8, 12, 46), fill=px("ash")); d.rectangle((23, 8, 24, 46), fill=px("stone"))     # the leaves, slid aside
            d.line((13, 8, 13, 46), fill=px("slate")); d.line((22, 8, 22, 46), fill=px("slate"))
            d.rectangle((16, 14, 19, 38), fill=px("mist"))                                                   # a white hall beyond
            d.polygon([(14, 46), (16, 38), (19, 38), (21, 46)], fill=px("mist"))
        else:
            d.rectangle((11, 8, 17, 46), fill=px("ash")); d.rectangle((18, 8, 24, 46), fill=px("stone"))
            d.line((11, 8, 11, 46), fill=px("mist")); d.line((24, 8, 24, 46), fill=px("slate"))
            d.line((17, 8, 17, 46), fill=px("ink"))
            for y in (18, 40):
                d.line((11, y, 24, y), fill=px("slate"))
            d.rectangle((19, 26, 23, 32), fill=px("ink")); d.rectangle((20, 27, 22, 31), fill=px("glow"))
        door.save(os.path.join(OUT, "surface", ("spire_door_open" if open_ else "spire_door") + ".png"))


def dais():
    """A low step, two stairs high, for the Director to stand on and then sit down on."""
    im = Image.new("RGBA", (112, 30))
    d = ImageDraw.Draw(im)
    d.rectangle((0, 8, 111, 29), fill=px("stone"), outline=px("slate"))
    d.rectangle((1, 9, 110, 25), fill=px("ash"))
    d.rectangle((8, 0, 103, 21), fill=px("stone"), outline=px("slate"))
    d.rectangle((9, 1, 102, 17), fill=px("bone"))
    d.line((9, 17, 102, 17), fill=px("glow"))
    save(im, "spire/dais")


def repaint(im, box, colours):
    """Swap palette colours inside a box of a picture only."""
    part = im.crop((box[0], box[1], box[2] + 1, box[3] + 1))
    im.paste(swap(part, colours), (box[0], box[1]))


def shrink(im, rows):
    keep = [y for y in range(im.height) if y not in rows]
    out = Image.new("RGBA", (im.width, len(keep)))
    for y, row in enumerate(keep):
        out.paste(im.crop((0, row, im.width, row + 1)), (0, y))
    return out


def elder_face():
    for way in ("south", "east", "west", "south-east", "south-west"):   # Elder Nine is an old woman: no beard
        im = load(f"undercroft/characters/discard_elder_{way}")
        repaint(im, (0, 10, 31, 12), {"bone": "skin", "mist": "skin", "ash": "skin"})
        if way != "east" and way != "west":
            repaint(im, (12, 11, 20, 13), {"straw": "skin", "timber": "skin"})
        repaint(im, (0, 13, 31, 17), {"bone": "stone", "mist": "stone", "ash": "slate"})
        save(im, f"undercroft/characters/discard_elder_{way}")


def frost_beast():
    big = pick("frost_asleep_4")                       # asleep before the Spire's door, its eyes shut
    d = ImageDraw.Draw(big)
    d.rectangle((21, 40, 25, 43), fill=px("ice")); d.line((21, 42, 25, 42), fill=px("ink"))
    d.rectangle((13, 41, 14, 42), fill=px("ice")); d.line((13, 42, 14, 42), fill=px("ink"))
    save(cut(big), "surface/frost_asleep")
    up = pick("frost_awake_2")                         # the same beast awake, for the fight; the shadow under it cut away
    was = up.copy()
    for y in range(55, 64):
        for x in range(64):
            near = [was.getpixel((i, j)) for i in range(max(x - 1, 0), min(x + 2, 64)) for j in range(max(y - 1, 0), min(y + 2, 64))]
            if all(not p[3] or p[:3] in (NAMED["ink"], NAMED["shadow"]) for p in near):
                up.putpixel((x, y), CLEAR)
    save(cut(up), "surface/frost_thing_big")


def old_director():
    old = cut(pick("director_old_2"))                  # old, and small
    old = swap(old, {"flame": "ink", "amber": "ink", "gold": "ink", "brick": "ink", "grass": "ink", "leaf": "ink", "spring": "ink"})
    save(person(shrink(old, (17, 20, 22, 24, 26))), "spire/director_sat")


def den():
    save(cut(pick("thorn_wall_1")), "wyrmwood/thorn_wall")
    den = pick("den_3")
    d = ImageDraw.Draw(den)
    d.rectangle((18, 24, 47, 52), fill=px("ink"))
    for x in range(16, 49):
        for y in range(47 + (x * 7) % 3, 53):
            den.putpixel((x, y), px("straw" if (x + y) % 3 else "timber"))
    save(cut(den), "woods/den")


def straw_bed():
    bed = Image.new("RGBA", (60, 34))                  # a perfect square, seen at the maps' slant
    d = ImageDraw.Draw(bed)
    d.rectangle((0, 0, 59, 33), fill=px("straw"), outline=px("timber"))
    for y in range(3, 32, 4):
        for x in range(2 + (y * 5) % 7, 56, 8):
            d.line((x, y, x + 4, y), fill=px("sand")); d.point((x + 5, y + 1), fill=px("timber"))
    save(bed, "woods/straw_bed")
    save(cut(pick("sacks_flat_1")), "interiors/sacks_flat")


def iterations():
    mass = load("vats/mass_of_iterations")             # Dad's grey hair, Pip's red, and the hero's
    repaint(mass, (17, 3, 24, 10), {"wyrm": "stone", "orchid": "ash", "bruise": "slate"})
    repaint(mass, (33, 4, 44, 11), {"grass": "straw", "leaf": "timber", "spring": "sand", "moss": "oak", "vat": "straw", "glow": "sand"})
    save(mass, "vats/mass_of_iterations")


def burnt_board():
    board = load("burning/quest_board")                # one card left, hanging by a corner
    ImageDraw.Draw(board).rectangle((7, 11, 24, 20), fill=px("shadow"))
    ImageDraw.Draw(board).rectangle((13, 12, 18, 19), fill=px("bone"))
    for p in ((13, 12), (14, 12), (15, 12), (13, 13), (13, 14), (18, 19), (17, 19), (18, 18)):  # it hangs askew
        board.putpixel(p, px("shadow"))
    board.putpixel((17, 12), px("flame")); board.putpixel((15, 15), px("slate")); board.putpixel((16, 17), px("slate"))
    save(board, "burning/quest_board")


def straggler_down():
    down = load("irondoor/straggler_down")             # eyes shut, the rod out of his hand and dark
    repaint(down, (6, 14, 13, 18), {"bone": "ice", "brick": "ice", "flame": "ice", "ink": "ice", "wine": "ice"})
    ImageDraw.Draw(down).line((9, 16, 12, 16), fill=px("ink"))
    repaint(down, (4, 26, 30, 31), {"glow": "slate", "vat": "shadow", "mist": "stone", "ice": "slate", "sky": "shadow", "bone": "ash"})
    ImageDraw.Draw(down).rectangle((17, 24, 20, 26), fill=px("ice"))
    clear(down, 16, 27, 18, 27)
    save(down, "irondoor/straggler_down")


def iron_doors():
    for name, x0, x1 in (("iron_door", 25, 34), ("iron_door_open", 8, 10)):
        door = load("irondoor/" + name)
        repaint(door, (x0, 16, x1, 38), {"vat": "stone", "glow": "stone", "slate": "stone", "ink": "stone", "shadow": "stone", "dusk": "stone",
                                              "night": "stone", "ice": "stone", "sky": "stone", "mist": "stone"})
        if name == "iron_door":
            d = ImageDraw.Draw(door)
            d.line((34, 18, 34, 38), fill=px("slate")); d.line((25, 18, 25, 38), fill=px("ash"))
        save(door, "irondoor/" + name)


def sealed_doors():
    for name in ("sealed_door", "sealed_door_open"):
        door = load("corridor/" + name)
        d = ImageDraw.Draw(door)
        d.line((1, 9, 30, 9), fill=px("ink")); d.line((1, 10, 30, 10), fill=px("mist"))
        close_holes(door, 12)
        if name == "sealed_door":
            d.line((15, 12, 15, 47), fill=px("vat")); d.line((16, 12, 16, 47), fill=px("glow"))
        save(door, "corridor/" + name)


def dad_shelf():
    bare = load("archive/dad_shelf_bare")
    ImageDraw.Draw(bare).rectangle((15, 24, 20, 28), fill=px("ink"))
    save(bare, "archive/dad_shelf_bare")


def flash_dad_night():
    night = load("archive/flash_dad")                  # the night before: dark outside
    for x0 in (112, 336):
        repaint(night, (x0 - 10, 30, x0 + 40, 76), {"ice": "night", "sky": "ink", "mist": "night"})
    night.save(os.path.join(OUT, "archive/flash_dad.png"))


def mushroom_ring():
    ring = Image.new("RGBA", (72, 60))                 # eight, each exactly as far from the next
    cap = cut(load("wyrmwood/glow_mushrooms"))
    import math
    spots = sorted((36 + 27 * math.cos(i * math.pi / 4), 24 + 20 * math.sin(i * math.pi / 4)) for i in range(8))
    for x, y in sorted(spots, key=lambda p: p[1]):
        ring.alpha_composite(cap, (round(x - cap.width / 2), round(y + 14 - cap.height)) if y + 14 >= cap.height else (round(x - cap.width / 2), 0))
    save(cut(ring), "wyrmwood/mushroom_ring")


def wyrm_hill():
    """The cliff's edge against the Wyrmwood's floor: the grass one in the wood's colours."""
    for a, b in (("tiles/grass_hill", "tiles/wyrm_hill"),):
        im = swap(load(a), {"leaf": "pine", "moss": "slate", "pine": "shadow", "grass": "slate"})
        im.save(os.path.join(OUT, b + ".png"))
        import shutil
        shutil.copy(os.path.join(OUT, a + ".json"), os.path.join(OUT, b + ".json"))


def board(rows, hand=False):
    """A square board on one post: the two warnings about the Wyrmwood. `hand`: a hand on it, pointing back north."""
    im = Image.new("RGBA", (24, 32))
    d = ImageDraw.Draw(im)
    d.rectangle((10, 1, 13, 31), fill=px("oak"), outline=px("bark"))
    d.rectangle((0, 4, 23, 19), fill=px("timber"), outline=px("bark"))
    d.line((1, 5, 22, 5), fill=px("straw")); d.line((1, 18, 22, 18), fill=px("oak")); d.line((1, 11, 22, 11), fill=px("oak"))
    for x, y in ((2, 7), (21, 7), (2, 16), (21, 16)):
        im.putpixel((x, y), px("ink"))
    if hand:                                           # a fist with one long finger up, painted white
        d.rectangle((9, 12, 14, 16), fill=px("bone")); d.line((10, 7, 10, 12), fill=px("bone")); d.line((11, 7, 11, 12), fill=px("bone"))
        d.line((15, 13, 15, 14), fill=px("bone")); d.line((12, 13, 12, 14), fill=px("stone")); d.line((14, 13, 14, 14), fill=px("stone"))
    for y, words in rows:
        for x0, x1 in words:
            d.line((x0, y, x1, y), fill=px("bone"))
    return im


def warning_boards():
    save(board((), hand=True), "wyrmwood/turn_back")
    warning = board(((8, ((4, 8), (10, 19))), (13, ((6, 17),)), (15, ((6, 17),)), (16, ((7, 18),))))
    save(warning, "hearthvale/warning_sign")
    save(swap(warning, BURN), "burning/warning_sign")


def bram_still():
    dad = load("burning/bram_lying")                   # after his last words: eyes shut, one arm down by his side
    d = ImageDraw.Draw(dad)
    for y in (17, 22):
        d.rectangle((10, y, 11, y + 1), fill=px("amber")); d.line((11, y, 11, y + 1), fill=px("bark"))
    clear(dad, 14, 28, 24, 31)
    d.line((14, 28, 23, 28), fill=px("ink")); d.line((13, 27, 16, 27), fill=px("bark"))
    d.rectangle((22, 27, 25, 29), fill=px("amber"), outline=px("ink"))
    save(dad, "burning/bram_still")


def alarm_light():
    im = Image.new("RGBA", (896, 2), px("brick"))
    ImageDraw.Draw(im).line((0, 0, 895, 0), fill=px("flame"))
    im.save(os.path.join(OUT, "ring/alarm_light.png"))


def dome_wall():
    wall = load("mine/dome_wall")                      # the rock breaks off raggedly round it, not along a ruler
    rng = random.Random(4)
    for y in range(0, wall.height, 3):
        left, right = rng.randint(1, 5), rng.randint(1, 5)
        clear(wall, 0, y, left, min(y + 2, wall.height - 1)); clear(wall, wall.width - 1 - right, y, wall.width - 1, min(y + 2, wall.height - 1))
    wall.save(os.path.join(OUT, "mine/dome_wall.png"))


def light_pillar():
    lamp = Image.new("RGBA", (16, 32))                 # a lamp column: a glass tube of light in a steel post
    d = ImageDraw.Draw(lamp)
    d.rectangle((3, 27, 12, 31), fill=px("slate"), outline=px("ink")); d.line((4, 28, 11, 28), fill=px("stone"))
    d.rectangle((5, 14, 10, 27), fill=px("stone"), outline=px("ink")); d.line((6, 15, 6, 26), fill=px("ash")); d.line((9, 15, 9, 26), fill=px("slate"))
    d.rectangle((4, 3, 11, 14), fill=px("ice"), outline=px("ink")); d.rectangle((6, 5, 8, 12), fill=px("mist")); d.line((6, 5, 6, 12), fill=px("bone"))
    d.rectangle((3, 1, 12, 3), fill=px("slate"), outline=px("ink"))
    save(lamp, "archive/light_pillar")


def archive_sentry():
    sentry = load("archive/archive_sentry_big")
    for y in range(22, 27):
        for x in range(20, 29):
            xs = [i for i in range(32) if sentry.getpixel((i, y))[3]]
            if not sentry.getpixel((x, y))[3] and xs[0] < x < xs[-1]:
                sentry.putpixel((x, y), px("slate" if y < 25 else "shadow"))
    save(sentry, "archive/archive_sentry_big")


def viewer_card():
    viewer = load("ring/viewer")                       # a card taped over the coin slot
    d = ImageDraw.Draw(viewer)
    d.rectangle((11, 21, 21, 27), fill=px("bone"), outline=px("ink")); d.line((13, 23, 19, 23), fill=px("brick")); d.line((14, 25, 18, 25), fill=px("brick"))
    save(viewer, "ring/viewer")


def guard_spears():
    for way in ("south", "south-east", "south-west", "north", "north-east", "north-west", "east", "west"):
        path = f"irondoor/characters/curator_guard_{way}"
        im = load(path)                                # the spear's point: an ink edge, and no green cloud by it
        green = (NAMED["moss"], NAMED["vat"])
        light = (NAMED["ice"], NAMED["sky"], NAMED["glow"], NAMED["bone"])
        src = im.copy()
        for y in range(13):
            for x in range(32):
                c = src.getpixel((x, y))
                if not c[3] or c[:3] not in green:
                    continue
                if way == "east" and 12 <= x <= 16 and y >= 8:       # his head shows through there
                    im.putpixel((x, y), px("dusk" if y > 8 else "sky"))
                    continue
                by = any(0 <= x + i < 32 and 0 <= y + j < 32 and src.getpixel((x + i, y + j))[3] and src.getpixel((x + i, y + j))[:3] in light
                         for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1)))
                im.putpixel((x, y), px("sky") if c[:3] == NAMED["vat"] else px("ink") if by else CLEAR)
        for x, y in {"north-west": ((25, 3), (26, 4)), "south-west": ((17, 5),)}.get(way, ()):   # stray dots
            im.putpixel((x, y), CLEAR)
        save(im, path)


def elder_scarf():
    for way, x0, x1 in (("south", 13, 18), ("south-east", 14, 19), ("south-west", 12, 17), ("east", 16, 19), ("west", 12, 15)):
        path = f"undercroft/characters/discard_elder_{way}"
        im = load(path)                                # a chin, and a blue scarf under it, where the grey read as a beard
        for x in range(32):
            for y in (13, 14, 15):
                c = im.getpixel((x, y))
                if x0 <= x <= x1 and c[3] and c[:3] in (NAMED["slate"], NAMED["stone"], NAMED["bruise"], NAMED["dusk"]):
                    im.putpixel((x, y), px("skin" if y == 13 and x0 < x < x1 else "dusk" if y < 15 else "night"))
        save(im, path)


def boar_lying():
    chief = load("woods/boar_chief")                   # the same boar, down on its belly with its eyes shut
    d = ImageDraw.Draw(chief)
    d.rectangle((15, 19, 18, 21), fill=px("timber")); d.line((14, 21, 17, 21), fill=px("ink"))
    d.rectangle((19, 19, 22, 21), fill=px("oak")); d.line((19, 21, 22, 21), fill=px("ink")); d.line((19, 20, 21, 20), fill=px("timber"))
    down = shrink(chief, set(range(34, 43)))
    for x in range(down.width):                        # its belly on the ground: the cut closed with a line
        ys = [y for y in range(down.height) if down.getpixel((x, y))[3]]
        if ys and down.getpixel((x, ys[-1]))[:3] != NAMED["ink"]:
            down.putpixel((x, ys[-1]), px("ink"))
    for x0, y0, x1, y1, at in ((7, 38, 15, 43, 31), (33, 37, 41, 42, 31)):   # and its other feet, tucked under
        down.alpha_composite(chief.crop((x0, y0, x1 + 1, y1 + 1)), (x0, at))
    save(down, "woods/boar_lying")


def lantern_notice():
    post = load("mine/lantern")                        # the mine's notice, nailed to the lantern post at the mouth
    d = ImageDraw.Draw(post)
    d.rectangle((0, 17, 10, 28), fill=px("sand"), outline=px("ink"))
    d.line((2, 19, 8, 19), fill=px("brick")); d.line((2, 20, 8, 20), fill=px("brick"))
    for y, x in ((22, 8), (24, 7), (26, 5)):
        d.line((2, y, x, y), fill=px("bark"))
    save(post, "mine/lantern_notice")


def carved_tree():
    tree = load("wyrmwood/twisted_tree")               # the dead tree Dad cut his B into, pale in the bark
    d = ImageDraw.Draw(tree)                           # (the trunk is thin: the bark is off round the letter)
    d.rectangle((15, 28, 21, 32), fill=px("straw")); d.rectangle((16, 26, 20, 34), fill=px("straw")); d.rectangle((16, 27, 20, 33), fill=px("sand"))
    for i, row in enumerate(("XX.", "X.X", "XX.", "X.X", "XX.")):
        for j, c in enumerate(row):
            if c == "X":
                tree.putpixel((17 + j, 28 + i), px("ink"))
    save(tree, "wyrmwood/carved_tree")


def rockfall():
    save(cut(pick("rockfall_1")), "mine/rockfall")
    cart = cut(pick("specimen_cart_3"))
    save(cart, "vats/specimen_cart")


def frost_thing_eye():
    thing = load("surface/frost_thing")                # one eye: the second, at the edge of the face, painted out
    repaint(thing, (5, 13, 7, 18), {"ink": "ash", "shadow": "ash", "orchid": "ash", "wyrm": "ash", "bruise": "ash"})
    save(thing, "surface/frost_thing")


def hilde_hair():
    for way in ("north", "north-east", "north-west"):  # Mum's bun, not a hat's brim
        for who in ("hearthvale/characters/hilde_",):
            im = load(who + way)
            box = im.getchannel("A").getbbox()
            for y in range(box[1] + 1, box[1] + 10):
                row = [x for x in range(32) if im.getpixel((x, y))[3]]
                for x in row[1:-1]:
                    if im.getpixel((x, y))[:3] in (NAMED["ink"], NAMED["shadow"]):
                        im.putpixel((x, y), px("wine"))
            x = {"north": 16, "north-east": 15, "north-west": 16}[way]
            d = ImageDraw.Draw(im)
            d.ellipse((x - 3, box[1], x + 2, box[1] + 5), fill=px("brick"), outline=px("ink")); d.line((x - 2, box[1] + 5, x + 1, box[1] + 5), fill=px("wine"))
            save(im, who + way)


def burnt_cottage():
    red = swap(load("hearthvale/cottage_red"), {       # Pip's house, burnt: the same house with half its roof
        "flame": "shadow", "brick": "slate", "wine": "ink", "amber": "shadow", "mist": "stone", "bone": "ash", "ice": "slate", "sky": "shadow",
        "dusk": "shadow", "night": "ink", "straw": "slate", "timber": "shadow", "oak": "ink", "bark": "ink", "orchid": "shadow", "wyrm": "ink",
        "bruise": "ink", "grass": "shadow", "leaf": "ink", "moss": "ink", "pine": "ink", "sand": "stone", "gold": "shadow", "skin": "stone"})
    w = red.width
    for x in range(w):                                 # the right half of the roof has fallen in, along a ragged edge
        if x > w * 0.42:
            drop = 13 + (x * 7) % 5 - (3 if x % 9 < 2 else 0)
            for y in range(0, min(drop, 20)):
                red.putpixel((x, y), CLEAR)
    d = ImageDraw.Draw(red)
    for x in (27, 35, 43):                             # its rafters
        d.rectangle((x, 6, x + 1, 18), fill=px("ink"))
    d.line((24, 7, 45, 11), fill=px("ink"))
    for x, y in ((20, 14), (31, 20), (40, 21), (12, 19), (46, 19)):
        red.putpixel((x, y), px("flame")); red.putpixel((x + 1, y), px("brick"))
    save(red, "burning/ruin_cottage_red")


def road_fire():
    bank = Image.new("RGBA", (72, 76))                 # a road shut by fire, thick smoke over it
    smoke, flame = load("burning/smoke"), load("burning/flames")
    for x, y in ((1, 12), (39, 14), (20, 0), (9, 18), (31, 17)):
        puff = smoke.transpose(Image.FLIP_LEFT_RIGHT) if x % 4 == 0 else smoke
        bank.paste(puff, (x, y), puff)
    for x, y in ((3, 50), (25, 51), (48, 50), (14, 53), (36, 53)):
        bank.paste(flame, (x, y), flame)
    bank.save(os.path.join(OUT, "burning/road_fire.png"))   # (its thin smoke is meant to have holes)


def tent_sign():
    tent = load("undercroft/scrap_teepee_blue")        # a road sign over the door, upside down
    d = ImageDraw.Draw(tent)
    d.rectangle((20, 24, 39, 32), fill=px("leaf"), outline=px("ink")); d.rectangle((21, 25, 38, 31), outline=px("bone"))
    for x in (23, 25, 27, 30, 33, 35):
        d.line((x, 27, x, 28 + x % 2), fill=px("bone"))
    d.point((22, 26), fill=px("ink")); d.point((37, 26), fill=px("ink"))
    save(tent, "undercroft/scrap_teepee_blue")


def drum_mugs():
    drum = load("undercroft/oil_drum_fire")            # four mugs on the rim, each another size
    d = ImageDraw.Draw(drum)
    y = 17
    for x, w, h, c in ((9, 1, 3, "bone"), (12, 2, 2, "sky"), (16, 1, 4, "sand"), (19, 3, 3, "glow")):
        d.rectangle((x, y - h, x + w, y), fill=px(c)); d.line((x, y - h, x + w, y - h), fill=px("ink"))
    save(drum, "undercroft/oil_drum_fire")


def glow_pipes():
    pipe = Image.new("RGBA", (16, 34))                 # the floor pipe's riser, to a valve or the shutter
    for y in range(34):
        for x, c in ((5, "ink"), (6, "vat"), (7, "glow"), (8, "glow"), (9, "vat"), (10, "ink")):
            pipe.putpixel((x, y), px(c))
    save(pipe, "objects/glow_pipe_up")
    flange = Image.new("RGBA", (16, 16))               # where a pipe goes into a wall
    d = ImageDraw.Draw(flange)
    d.rectangle((8, 2, 15, 14), fill=px("slate"), outline=px("ink")); d.line((10, 4, 10, 12), fill=px("ash")); d.rectangle((0, 7, 8, 9), fill=px("vat"))
    d.line((0, 8, 8, 8), fill=px("glow")); d.line((0, 6, 7, 6), fill=px("ink")); d.line((0, 10, 7, 10), fill=px("ink"))
    save(flange, "objects/glow_pipe_end")
    save(flange.transpose(Image.FLIP_LEFT_RIGHT), "objects/glow_pipe_out")


OPEN = ("tiles", "ui", "gate", "bridge", "rails", "wharf", "wheat", "herb_rack", "smoke", "road_fire", "reeds", "frost_fern", "row_")


def pin_holes():
    """PixelLab leaves one- to three-pixel holes in a drawing that the ground shows through: all closed, but in
    things that are meant to be open (a gate, a bridge, a fern)."""
    for folder, _, files in os.walk(OUT):
        for f in sorted(files):
            path = os.path.relpath(os.path.join(folder, f), OUT)
            if f.endswith(".png") and not any(o in path for o in OPEN):
                im = Image.open(os.path.join(OUT, path))
                if im.width <= 200 and holes(im.convert("RGBA"), 3):
                    save(im.convert("RGBA"), path[:-4])


def burnt():
    for f in ("inn", "smithy", "teepee_red", "teepee_blue", "market_stall", "quest_board", "lamp_post",
              "crate", "signpost", "drying_rack", "bush", "training_dummy"):
        im = swap(load("hearthvale/" + f), BURN)
        if f.startswith("teepee") or f in ("market_stall", "drying_rack"):
            im = swap(im, CLOTH)
        if f.startswith("teepee"):                     # scorched hide, not white
            im = swap(im, {"bone": "stone", "ash": "slate", "stone": "shadow", "slate": "shadow"})
        save(im, "burning/" + f)


def main():
    cow(); calf(); whiskers(); smith(); rust_golem()
    mayors_hall(); inn(); smithy(); market_stall(); crate(); bush(); cottages(); teepees(); scrap_teepees(); lamp_post(); training_dummy(); vet_cottage()
    feet("signpost", 28, [(7, 9)]); feet("quest_board", 24, [(5, 8), (24, 27)])
    flames(); small(); work_lamp(); cairn(); director(); spire(); dais(); burnt(); elder_face(); frost_beast(); old_director(); den(); straw_bed(); iterations(); burnt_board(); straggler_down(); iron_doors(); sealed_doors(); dad_shelf(); flash_dad_night(); mushroom_ring(); rockfall(); frost_thing_eye(); hilde_hair(); burnt_cottage(); road_fire(); tent_sign(); drum_mugs(); glow_pipes(); warning_boards(); bram_still(); alarm_light(); dome_wall(); light_pillar(); archive_sentry(); viewer_card(); guard_spears(); elder_scarf(); boar_lying(); lantern_notice(); carved_tree(); wyrm_hill(); pin_holes()


if __name__ == "__main__":
    main()
