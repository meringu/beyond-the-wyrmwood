"""The Surface's and the Spire's own pictures, drawn in code from the palette and sprites that exist (no PixelLab).

python3 tools/art/surface.py
-> assets/textures/surface/{dome_out,flash_sky}.png
-> assets/textures/spire/{pillar,boots_case,schedule,flash_open,flash_free,flash_home}.png
- dome_out: the dome of Hearthvale from outside, the top of a glass bowl standing out of the frost.
- the cairn, the Spire's foot and door, and the Director are PixelLab's: retouch.py.
- flash_sky: the first real sky. flash_open / flash_free / flash_home: the three endings.
"""
import math, os, random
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
    for x in range(w):                                     # its foot goes round like its top, not along a ruler
        for y in range(h - 2 - int(16 * (abs(x - 127.5) / 128) ** 2.2), h):
            im.putpixel((x, y), (0, 0, 0, 0))
    rng = random.Random(5)                                 # frost banked along its foot and on its crown
    for x in range(w):
        bb = [y for y in range(h) if im.getpixel((x, y))[3]]
        if bb:
            bank = 4 + 2 * math.sin(x / 9) + 2 * math.sin(x / 23 + 1) + rng.randint(0, 1)
            for y in range(bb[-1] - int(bank), bb[-1] + 3):
                if bb[0] <= y < h:
                    im.putpixel((x, y), px("ash" if y > bb[-1] or (x * 3 + y) % 11 == 0 else "bone"))
            if 70 < x < 190:
                for y in range(bb[0], bb[0] + rng.randint(1, 3)):
                    im.putpixel((x, y), px("bone"))
    del inside
    save(im, "surface/dome_out")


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


if __name__ == "__main__":
    for f in (dome_out, pillar, boots_case, schedule, flash_sky, flash_open, flash_free, flash_home):
        f()
    print("drawn")
