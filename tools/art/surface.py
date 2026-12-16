"""The Surface's and the Spire's own pictures, drawn in code from the palette and sprites that exist (no PixelLab).

python3 tools/art/surface.py
-> assets/textures/surface/{dome_out,cairn,spire_base,spire_door,spire_door_open,flash_sky}.png
-> assets/textures/spire/{pillar,boots_case,schedule,director,director_sat,flash_open,flash_free,flash_home}.png
- dome_out: the dome of Hearthvale from outside, the top of a glass bowl standing out of the frost.
- cairn: stones somebody piled up, with handprints on them and an arrow.
- spire_base: the foot of the Spire; it goes up off the map. spire_door(_open): its door, the open one laid over it.
- director: the Director, the one dark shape in a white hall; director_sat: sitting on the step, beaten.
- flash_sky: the first real sky. flash_open / flash_free / flash_home: the three endings.
"""
import os, random
from PIL import Image, ImageDraw
from palette import NAMED as P
from scale_sheet import T
from sheets import ROOT

TEX = os.path.join(ROOT, "assets", "textures")


def px(n):
    return P[n] + (255,)


def save(im, path):
    os.makedirs(os.path.dirname(os.path.join(TEX, path)), exist_ok=True)
    im.save(os.path.join(TEX, path + ".png"))


def new(w, h, c=None):
    im = Image.new("RGBA", (w, h), px(c) if c else (0, 0, 0, 0))
    return im, ImageDraw.Draw(im)


def dome_out():
    """256x96: the top of the dome, steel ribs over dark glass, the burnt town a smudge of red far down inside."""
    w, h = 256, 96
    im, d = new(w, h)
    box = (0, 0, w - 1, h * 2 - 1)
    d.ellipse(box, fill=px("night"), outline=px("ink"))
    d.ellipse((3, 3, w - 4, h * 2 - 4), fill=px("dusk"), outline=px("slate"))
    d.ellipse((12, 16, w - 13, h * 2 - 4), fill=px("night"))
    inside = im.copy()
    d.ellipse((92, 54, 164, 74), fill=px("shadow"))       # the valley, and the town in it
    for x, y in ((118, 62), (124, 60), (131, 64), (138, 61), (127, 67)):
        d.rectangle((x, y, x + 2, y + 1), fill=px("brick"))
        d.point((x + 1, y), fill=px("flame"))
    for i in (-100, -62, -22, 22, 62, 100):                # ribs, bending over the top
        pts = [(128 + int(i * (1 - (1 - t / 24) ** 2) ** 0.5), int(2 + t / 24 * (h - 2))) for t in range(25)]
        d.line(pts, fill=px("slate"), width=2)
        d.line([(x + 1, y) for x, y in pts], fill=px("stone"))
    for y, half in ((30, 93), (62, 119)):
        d.arc((128 - half, y - 10, 128 + half, y + 14), 180, 360, fill=px("slate"), width=2)
    d.arc((14, 8, w - 15, h * 2 - 12), 205, 245, fill=px("mist"), width=2)
    d.arc((20, 16, w - 21, h * 2 - 18), 208, 222, fill=px("ice"), width=1)
    rng = random.Random(5)                                 # frost along its foot and on its crown
    for x in range(w):
        bb = [y for y in range(h) if im.getpixel((x, y))[3]]
        if bb:
            for y in range(h - rng.randint(2, 6), h):
                if y >= bb[0]:
                    im.putpixel((x, y), px("bone" if (x + y) % 5 else "ash"))
            if 70 < x < 190:
                for y in range(bb[0], bb[0] + rng.randint(1, 3)):
                    im.putpixel((x, y), px("bone"))
    del inside
    save(im, "surface/dome_out")


def cairn():
    """32x40: a pile of stones, the biggest with two red handprints, a flat one on top scratched with an arrow."""
    im, d = new(32, 40)
    def stone(x0, y0, x1, y1, base="stone"):
        d.rounded_rectangle((x0, y0, x1, y1), 3, fill=px(base), outline=px("ink"))
        d.line((x0 + 3, y0 + 1, x1 - 3, y0 + 1), fill=px("ash"))
        d.line((x0 + 3, y1 - 1, x1 - 3, y1 - 1), fill=px("slate"))
    stone(1, 28, 12, 39); stone(11, 29, 21, 39, "slate"); stone(20, 28, 31, 39)
    stone(4, 15, 27, 30)
    stone(8, 8, 23, 17, "ash")
    for x in (8, 17):                                     # a hand: palm and five fingers
        d.rectangle((x + 1, 22, x + 4, 25), fill=px("brick"))
        for i, top in enumerate((20, 19, 19, 20)):
            d.line((x + 1 + i, top, x + 1 + i, 22), fill=px("brick"))
        d.point((x + 5, 24), fill=px("brick"))
    d.line((11, 12, 19, 12), fill=px("ink")); d.line((17, 10, 19, 12), fill=px("ink")); d.line((17, 14, 19, 12), fill=px("ink"))
    stone(12, 2, 19, 9)
    save(im, "surface/cairn")


def spire_base():
    """112x112: the foot of the Spire, white and smooth, a thin light running up it; its top is off the map."""
    w, h = 112, 112
    im, d = new(w, h)
    for y in range(h):
        half = 40 + (y * y) // (h * 9) + (10 if y > h - 8 else 0)
        for x in range(56 - half, 56 + half):
            if not 0 <= x < w:
                continue
            t = (x - (56 - half)) / (2 * half)
            c = "ash" if t < 0.10 else "bone" if t < 0.58 else "ash" if t < 0.82 else "stone"
            if t in (0,) or x in (56 - half, 56 + half - 1) or y == h - 1:
                c = "ink"
            elif y in (30, 31, 70):
                c = "stone"
            im.putpixel((x, y), px(c))
    for x in (30, 82):
        d.line((x, 0, x, h - 14), fill=px("glow")); d.line((x + 1, 0, x + 1, h - 14), fill=px("vat"))
    save(im, "surface/spire_base")


def spire_door():
    """32x48 (and the open one, two clear rows under it: it stands 2 px in front)."""
    for open_, extra in ((False, 0), (True, 2)):
        im, d = new(32, 48 + extra)
        d.rectangle((0, 0, 31, 47), fill=px("slate"), outline=px("ink"))
        d.rectangle((2, 2, 29, 47), fill=px("glow" if not open_ else "vat"))
        if open_:
            d.rectangle((4, 4, 27, 47), fill=px("bone"))
            d.polygon([(4, 47), (10, 36), (21, 36), (27, 47)], fill=px("ash"))
            d.rectangle((10, 12, 21, 35), fill=px("mist"))
            d.rectangle((14, 20, 17, 35), fill=px("night"))   # somebody dark, a long way in
        else:
            d.rectangle((4, 4, 27, 47), fill=px("ash"))
            d.line((15, 4, 15, 47), fill=px("slate")); d.line((16, 4, 16, 47), fill=px("bone"))
            d.rectangle((20, 24, 25, 30), fill=px("ink")); d.rectangle((21, 25, 24, 29), fill=px("glow"))
        save(im, "surface/spire_door_open" if open_ else "surface/spire_door")


def person(im, path, x, y):
    s = T(path)
    im.alpha_composite(s, (x - s.width // 2, y - s.height))


def big(path, k):
    s = T(path).convert("RGBA")
    return s.resize((s.width * k, s.height * k), Image.NEAREST)


def stand(im, path, x, y, k=2):
    s = big(path, k)
    im.alpha_composite(s, (x - s.width // 2, y - s.height))


HERO, PIP = "hearthvale/characters/hero_north.png", "hearthvale/characters/pip_north.png"
SEVEN, HILDE = "undercroft/characters/seven_north.png", "hearthvale/characters/hilde_north.png"


def sky(im, d, horizon, seed=3):
    """The violet sky, dithered, with stars, two moons and nothing holding it up."""
    cols = ["ink", "night", "bruise", "wyrm", "orchid", "mist"]
    for y in range(horizon + 12):   # a little behind the hills
        t = min(y / horizon, 1) ** 1.2 * (len(cols) - 1)
        i, f = int(t), t - int(t)
        for x in range(im.width):
            hi = f > ((x % 2) * 2 + ((x + y) % 2) * 1 + 0.5) / 4
            im.putpixel((x, y), px(cols[min(i + hi, len(cols) - 1)]))
    rng = random.Random(seed)
    for _ in range(140):
        x, y = rng.randrange(im.width), rng.randrange(int(horizon * 0.6))
        im.putpixel((x, y), px(rng.choice(("bone", "mist", "ice"))))
    d.ellipse((70, 26, 118, 74), fill=px("mist")); d.ellipse((84, 22, 126, 66), fill=px("bruise"))
    for x, y, r in ((76, 48, 2), (82, 60, 3)):
        d.ellipse((x - r, y - r, x + r, y + r), fill=px("ice"))
    d.ellipse((352, 60, 370, 78), fill=px("ice")); d.ellipse((355, 62, 362, 69), fill=px("bone"))


def land(im, d, horizon, seed=4):
    w, h = im.size
    rng = random.Random(seed)
    d.polygon([(0, horizon + 6), (70, horizon - 22), (130, horizon - 4), (210, horizon - 26), (300, horizon - 2), (390, horizon - 18), (w, horizon), (w, h), (0, h)], fill=px("slate"))
    d.polygon([(0, horizon + 14), (110, horizon + 2), (250, horizon + 16), (380, horizon + 4), (w, horizon + 14), (w, h), (0, h)], fill=px("stone"))
    d.polygon([(0, horizon + 34), (150, horizon + 22), (330, horizon + 36), (w, horizon + 24), (w, h), (0, h)], fill=px("ash"))
    for _ in range(260):
        x, y = rng.randrange(w), rng.randrange(horizon + 40, h)
        d.line((x, y, x + rng.randrange(2, 7), y), fill=px(rng.choice(("bone", "mist", "stone"))))


def far_spire(d, x, y, half=7, top=8):
    d.polygon([(x - half, y), (x - 1, top), (x + 1, top), (x + half, y)], fill=px("bone"))
    d.polygon([(x + 1, top), (x + half, y), (x + 2, y)], fill=px("ash"))
    d.line((x - 2, top + 30, x - 3, y), fill=px("glow"))


def flash_sky():
    im, d = new(480, 270, "ink")
    sky(im, d, 150); land(im, d, 150)
    far_spire(d, 268, 158)
    for p, x in ((HILDE, 150), (HERO, 206), (PIP, 250), (SEVEN, 306)):
        stand(im, p, x, 226)
    save(im, "surface/flash_sky")


def flash_open():
    """Escape: the dome open like a hand, and everybody walking away from it over the frost."""
    im, d = new(480, 270, "ink")
    sky(im, d, 130, 8); land(im, d, 130)
    d.pieslice((20, 96, 250, 260), 180, 360, fill=px("dusk"), outline=px("ink"))
    for i in range(5):                                       # its petals, folded back
        x = 34 + i * 50
        d.polygon([(x - 22, 178), (x + (i - 2) * 16 - 4, 96 + abs(i - 2) * 12), (x + (i - 2) * 16 + 6, 98 + abs(i - 2) * 12), (x + 22, 178)], fill=px("slate"), outline=px("ink"))
        d.line((x, 176, x + (i - 2) * 16 + 1, 102 + abs(i - 2) * 12), fill=px("mist"))
    d.rectangle((34, 170, 236, 178), fill=px("leaf")); d.rectangle((34, 170, 236, 171), fill=px("grass"))
    d.rectangle((14, 178, 256, 182), fill=px("stone"))
    walkers = ["undercroft/characters/discard_elder_east.png", "undercroft/characters/discard_kid_east.png", "undercroft/characters/discard_trader_east.png",
               "hearthvale/characters/bram_east.png", "hearthvale/characters/hero_east.png", "hearthvale/characters/pip_east.png"]
    for i, w in enumerate(walkers):
        stand(im, w, 214 + i * 34, 196 + (i % 2) * 8, 1)
    for p, x, y in (("hearthvale/characters/hilde_east.png", 270, 246), ("hearthvale/characters/hero_east.png", 318, 250), ("hearthvale/characters/pip_east.png", 360, 244), ("undercroft/characters/seven_east.png", 410, 252)):
        stand(im, p, x, y)
    save(im, "spire/flash_open")


def flash_free():
    """The hidden ending: people and Curators walking on together, past the cairn, the way the arrow points."""
    im, d = new(480, 270, "ink")
    sky(im, d, 130, 12); land(im, d, 130)
    far_spire(d, 60, 140, 9, 30)
    stand(im, "surface/cairn.png", 92, 222, 2)
    line = ["irondoor/characters/curator_north-east.png", "undercroft/characters/discard_elder_north-east.png", "archive/characters/vess_north-east.png",
            "undercroft/characters/discard_trader_north-east.png", "irondoor/characters/curator_north-east.png", "hearthvale/characters/bram_north-east.png"]
    for i, p in enumerate(line):
        stand(im, p, 210 + i * 34, 196 - i * 5, 1)
    for p, x, y in ((HILDE, 180, 250), (HERO, 236, 252), (PIP, 284, 246), (SEVEN, 340, 250)):
        stand(im, p.replace("_north", "_north-east"), x, y)
    save(im, "spire/flash_free")


def flash_home():
    """Reset: the hero's own bed at home, in the morning, as it was on the first day."""
    import levels
    level = levels.LEVELS["home"]()
    room, _ = level.scene.render(people=[(n, s, x, y) for n, s, x, y in level.people if n in ("bram", "hilde")])
    room = room.convert("RGBA").crop((0, 8, level.scene.w, 126)).resize((level.scene.w * 2, 236), Image.NEAREST)
    im, d = new(480, 270, "ink")
    x, y = (480 - room.width) // 2, 17
    im.alpha_composite(room, (x, y))
    for i, c in enumerate(("sand", "gold", "amber")):
        d.rectangle((x - 1 - i, y - 1 - i, x + room.width + i, y + room.height + i), outline=px(c))
    save(im, "spire/flash_home")


def pillar():
    im, d = new(24, 72)
    d.rectangle((3, 4, 20, 66), fill=px("bone"), outline=px("stone"))
    d.rectangle((15, 5, 19, 65), fill=px("ash"))
    d.rectangle((0, 0, 23, 6), fill=px("bone"), outline=px("stone")); d.rectangle((0, 64, 23, 71), fill=px("ash"), outline=px("stone"))
    d.line((10, 9, 10, 61), fill=px("glow")); d.line((11, 9, 11, 61), fill=px("vat"))
    save(im, "spire/pillar")


def boots_case():
    im, d = new(32, 40)
    d.rectangle((2, 26, 29, 39), fill=px("ash"), outline=px("slate")); d.rectangle((4, 28, 27, 29), fill=px("bone"))
    d.rectangle((9, 32, 22, 35), fill=px("slate"))
    d.rectangle((3, 4, 28, 26), fill=px("mist"), outline=px("stone"))
    for x in (8, 17):                                        # a pair of old boots, toes to the glass
        d.rectangle((x, 12, x + 4, 22), fill=px("oak")); d.rectangle((x, 19, x + 7, 23), fill=px("timber"))
        d.line((x, 12, x + 4, 12), fill=px("straw")); d.line((x, 24, x + 7, 24), fill=px("bark"))
    d.line((5, 7, 9, 22), fill=px("bone"))
    save(im, "spire/boots_case")


def schedule():
    im, d = new(32, 48)
    d.rectangle((13, 34, 18, 47), fill=px("ash"), outline=px("slate"))
    d.rectangle((2, 4, 29, 35), fill=px("slate"), outline=px("ink")); d.rectangle((4, 6, 27, 33), fill=px("ink"))
    for i, w in enumerate((18, 14, 20, 11, 16)):
        d.line((6, 10 + i * 4, 6 + w, 10 + i * 4), fill=px("glow" if i == 4 else "vat"))
    save(im, "spire/schedule")


def director():
    """48x64: tall, narrow, a dark coat to the floor, no face but two lights; a white ring behind the head."""
    im, d = new(48, 64)
    d.ellipse((11, 0, 36, 25), outline=px("bone"), width=2)
    d.ellipse((10, 0, 37, 26), outline=px("ice"))
    for y in range(20, 63):                                  # the coat, widening to the floor
        half = 7 + (y - 20) * 9 // 43
        d.line((24 - half, y, 23 + half, y), fill=px("ink"))
        d.line((24 - half + 2, y, 24 - half + 3, y), fill=px("night"))
        if y > 30:
            d.point((23 + half - 2, y), fill=px("shadow"))
    d.line((23, 26, 23, 62), fill=px("shadow"))
    d.rectangle((10, 26, 13, 46), fill=px("ink")); d.rectangle((34, 26, 37, 46), fill=px("ink"))     # sleeves
    d.line((10, 27, 10, 45), fill=px("night")); d.rectangle((10, 46, 13, 48), fill=px("ice")); d.rectangle((34, 46, 37, 48), fill=px("ice"))
    d.ellipse((17, 5, 30, 21), fill=px("ink"), outline=px("night"))
    d.rectangle((20, 12, 21, 14), fill=px("glow")); d.rectangle((26, 12, 27, 14), fill=px("glow"))
    save(im, "spire/director")
    sat, d = new(48, 40)
    d.ellipse((6, 27, 41, 39), fill=px("ink")); d.polygon([(15, 18), (32, 18), (38, 36), (9, 36)], fill=px("ink"))
    d.line((15, 20, 10, 35), fill=px("night")); d.line((23, 20, 23, 36), fill=px("shadow"))
    d.ellipse((17, 3, 30, 19), fill=px("ice"), outline=px("ink"))                # its hood is back: it is old, and blue
    d.arc((17, 3, 30, 19), 180, 360, fill=px("night"), width=2)
    d.rectangle((20, 11, 21, 12), fill=px("ink")); d.rectangle((26, 11, 27, 12), fill=px("ink")); d.line((22, 16, 25, 16), fill=px("dusk"))
    d.rectangle((17, 28, 20, 31), fill=px("ice")); d.rectangle((27, 28, 30, 31), fill=px("ice"))
    save(sat, "spire/director_sat")


if __name__ == "__main__":
    for f in (dome_out, cairn, spire_base, spire_door, pillar, boots_case, schedule, director, flash_sky, flash_open, flash_free, flash_home):
        f()
    print("drawn")
