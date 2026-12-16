"""The Vats' own pictures, drawn in code from the palette and the tanks that exist already (no PixelLab).

python3 tools/art/vats.py   -> assets/textures/vats/*.png listed in `ALL` below

Does not touch any other texture (build.py's `vats` area would ask PixelLab: don't run it for this).
- vat and the tanks with somebody in them: their own picture behind the glass, asleep; vat_bright: the hero's, its lamp
  on (the one bright tank in row nine); vat_broken: the front out of it and the glass on the floor.
- tank_drained: a tank let out and empty, laid over Hilde's once she is out (two clear rows under it: it stands 2 px
  in front of the tank, so it draws over it, like the Iron Door's open door).
- shutter / shutter_up, lift / lift_open: a door in the wall, and its open drawing laid over it (two clear rows too).
- valve / valve_shut: a wall wheel on a coolant line, running (teal) and turned off (grey).
- drain: the big floor grate in row nine. row_1..9: the numbers painted on the floor.
- battle backdrop: tools/art/backdrops.py vats.
"""
import os
from PIL import Image, ImageDraw
from corridor import number
from palette import NAMED as P
from scale_sheet import T
from sheets import ROOT

OUT = os.path.join(ROOT, "assets", "textures", "vats")


def px(n):
    return P[n] + (255,)


def save(im, name):
    im.save(os.path.join(OUT, f"{name}.png"))


GLASS = (8, 20, 23, 40)  # the liquid, once the glass is tall enough for a person's head and shoulders
SLEEPERS = {"vat_hero": "hearthvale/characters/hero_south.png", "vat_hilde": "hearthvale/characters/hilde_south.png",
            "vat_bram": "hearthvale/characters/bram_south.png", "vat_pip": "hearthvale/characters/pip_south.png",
            "vat_farmer": "hearthvale/characters/farmer_south.png",
            "vat_smith": "interiors/characters/smith_south.png", "vat_wenna": "hearthvale/characters/wenna_south.png"}


LIDS = {"vat_hero": ("sand", 13, 17, 28, 30), "vat_hilde": ("sand", 13, 17, 30, 31), "vat_bram": ("straw", 13, 18, 28, 29),
        "vat_pip": ("sand", 12, 18, 29, 30), "vat_farmer": ("sand", 13, 17, 27, 27),
        "vat_smith": ("straw", 13, 18, 28, 29), "vat_wenna": ("straw", 13, 17, 27, 28)}


REDHEADS = ("pip", "hilde")


def tint(c, k=0.2):
    """A colour seen through the liquid: part teal, then the nearest of the palette's."""
    t = P["vat"]
    m = [c[i] * (1 - k) + t[i] * k for i in range(3)]
    return min(P.values(), key=lambda p: sum((p[i] - m[i]) ** 2 for i in range(3)))


def sleeper(path):
    """The person themselves, from the hair to the waist, eyes shut, as the liquid shows them."""
    im = T(path).convert("RGBA")
    if "farmer" in path:      # a clone has no hat: Dunn's face, with short brown hair
        im = bare_head(im)
    im = im.crop(im.getchannel("A").getbbox())
    if im.width > 16:         # what sticks out (a stick, an elbow) stays behind the rim
        cut = (im.width - 16) // 2
        im = im.crop((cut, 0, cut + 16, im.height))
    im = im.crop((0, 0, im.width, GLASS[3] - GLASS[1]))
    return im


def tanks():
    from PIL import ImageChops
    plain = T("vats/vat.png").convert("RGBA")
    if plain.height == 48:    # eight more rows of glass
        tall = Image.new("RGBA", (32, 56))
        tall.alpha_composite(plain.crop((0, 0, 32, 24)))
        for y in range(8):
            tall.alpha_composite(plain.crop((0, 24, 32, 25)), (0, 24 + y))
        tall.alpha_composite(plain.crop((0, 24, 32, 48)), (0, 32))
        plain = tall
        save(plain, "vat")
    for name, path in SLEEPERS.items():
        im, who = plain.copy(), sleeper(path)
        x0, y0 = 16 - who.width // 2, GLASS[1] + 1
        for y in range(min(who.height, GLASS[3] - y0 + 1)):
            for x in range(who.width):
                c = who.getpixel((x, y))
                if c[3] and GLASS[0] <= x0 + x <= GLASS[2]:
                    red = any(r in path for r in REDHEADS) and y < 9 and c[:3] in (P["wine"], P["brick"], P["flame"], P["amber"])
                    im.putpixel((x0 + x, y0 + y), c if red else tint(c) + (255,))
        d = ImageDraw.Draw(im)
        skin, left, right, top, low = LIDS[name]           # their eyes, shut
        for x in (left, right):
            d.rectangle((x if x == left else x - 1, top, x + 2 if x == left else x + 1, low), fill=px(skin))
            d.line((x, low, x + 1, low), fill=px("bark"))
        if name == "vat_bram":                              # none of his scars
            d.rectangle((14, 25, 19, 27), fill=px("straw"))
        if name == "vat_hero":                              # the white of an eye left over
            im.putpixel((12, 29), px("slate"))
        if name == "vat_farmer":                            # what was left of the hat
            d.rectangle((8, 20, 9, 27), fill=px("vat")); d.rectangle((10, 20, 11, 27), fill=px("glow")); d.rectangle((12, 20, 23, 27), fill=px("vat"))
            d.rectangle((12, 23, 20, 29), fill=px("oak"), outline=px("pine")); d.line((13, 22, 19, 22), fill=px("pine")); d.line((14, 23, 18, 23), fill=px("timber"))
            for x, y in ((12, 23), (20, 23)):
                im.putpixel((x, y), px("vat"))
            d.line((13, 24, 17, 24), fill=px("timber"))
            d.rectangle((13, 26, 19, 29), fill=px("sand"))
            for x in (13, 15, 18, 19):                      # his fringe
                im.putpixel((x, 26), px("oak"))
            d.line((13, 28, 14, 28), fill=px("bark")); d.line((18, 28, 19, 28), fill=px("bark"))
        save(im, name)
    bright = T("vats/vat_hero.png").convert("RGBA")
    for y in range(GLASS[1], GLASS[3] + 1):
        for x in range(GLASS[0], GLASS[2] + 1):
            if bright.getpixel((x, y))[:3] == P["vat"]:
                bright.putpixel((x, y), px("glow"))
            elif bright.getpixel((x, y))[:3] == P["glow"]:
                bright.putpixel((x, y), px("bone"))
    ImageDraw.Draw(bright).line((10, 18, 22, 18), fill=px("bone"))   # the lamp under the cap
    save(bright, "vat_bright")
    empty = plain.copy()
    d = ImageDraw.Draw(empty)
    d.rectangle((GLASS[0], GLASS[1], GLASS[2], GLASS[3]), fill=px("shadow"))
    d.rectangle((10, GLASS[1], 11, GLASS[3]), fill=px("slate"))
    d.line((GLASS[0], GLASS[3], GLASS[2], GLASS[3]), fill=px("vat"))   # what is left in the bottom
    drained = Image.new("RGBA", (32, 58))
    drained.alpha_composite(empty)
    save(drained, "tank_drained")
    broken = Image.new("RGBA", (44, 60))                   # the front out of it, the glass on the floor before it
    broken.alpha_composite(empty, (6, 0))
    d = ImageDraw.Draw(broken)
    for x, top, low in ((15, 4, 5), (17, 2, 3), (19, 5, 2), (21, 1, 5), (23, 3, 2), (25, 6, 4), (27, 3, 6)):   # teeth of glass, top and bottom
        d.polygon([(x - 1, GLASS[1]), (x + 1, GLASS[1]), (x, GLASS[1] + top)], fill=px("ice"))
        d.polygon([(x - 1, GLASS[3]), (x + 1, GLASS[3]), (x, GLASS[3] - low)], fill=px("ice"))
    d.line((14, GLASS[1], 14, GLASS[3]), fill=px("ice")); d.line((29, GLASS[1], 29, GLASS[3]), fill=px("vat"))
    d.ellipse((4, 51, 40, 59), fill=px("vat")); d.ellipse((8, 52, 34, 56), fill=px("glow"))  # what ran out
    broken.alpha_composite(empty.crop((0, 41, 32, 56)), (6, 41))
    d.ellipse((6, 55, 38, 59), fill=px("vat")); d.line((12, 57, 28, 57), fill=px("glow"))
    for x, y in ((2, 55), (9, 58), (17, 56), (24, 58), (31, 56), (39, 57), (41, 53)):
        d.polygon([(x, y), (x + 2, y - 3), (x + 2, y)], fill=px("mist"), outline=px("ice"))
    save(broken, "vat_broken")


def bare_head(im):
    """Farmer Dunn's clone: the hat's rows turned into short hair."""
    out = im.copy()
    top = im.getchannel("A").getbbox()[1]
    for y in range(top, top + 7):
        for x in range(im.width):
            out.putpixel((x, y), (0, 0, 0, 0))
    d = ImageDraw.Draw(out)
    d.rectangle((12, top + 3, 20, top + 7), fill=px("bark")); d.rectangle((13, top + 2, 19, top + 2), fill=px("ink"))
    d.line((13, top + 3, 18, top + 3), fill=px("oak"))
    return out


def doors():
    """32x40 doors in the wall: a ribbed shutter, and a lift with a lamp over it; each with its open drawing."""
    for name, opened in (("shutter", False), ("shutter_up", True)):
        im = Image.new("RGBA", (32, 42 if opened else 40))
        d = ImageDraw.Draw(im)
        d.rectangle((0, 2, 31, 39), fill=px("slate"), outline=px("ink"))
        d.rectangle((4, 8, 27, 39), fill=px("stone"), outline=px("ink"))
        if opened:
            d.rectangle((5, 13, 26, 39), fill=px("ink"))
            d.rectangle((5, 9, 26, 12), fill=px("stone"))
            d.line((5, 12, 26, 12), fill=px("shadow"))
            d.rectangle((5, 36, 26, 39), fill=px("night"))
            d.line((5, 39, 26, 39), fill=px("vat"))   # row nine's light on the sill
        else:
            for y in range(12, 39, 4):
                d.line((5, y, 26, y), fill=px("shadow"))
        number(d, "9", 14, 3, 1, px("glow"))
        save(im, name)
    for name, opened in (("lift", False), ("lift_open", True)):
        im = Image.new("RGBA", (32, 42 if opened else 40))
        d = ImageDraw.Draw(im)
        d.rectangle((1, 2, 30, 39), fill=px("ash"), outline=px("ink"))
        d.rectangle((5, 9, 26, 39), fill=px("mist"), outline=px("ink"))
        if opened:
            d.rectangle((6, 10, 25, 39), fill=px("shadow"))
            d.rectangle((6, 10, 25, 12), fill=px("ice"))     # its own lamp
            d.rectangle((9, 13, 22, 34), fill=px("slate"))
            d.line((6, 39, 25, 39), fill=px("ice"))
        else:
            d.line((15, 10, 15, 39), fill=px("stone"))
            d.line((16, 10, 16, 39), fill=px("ink"))
        d.rectangle((14, 4, 17, 6), fill=px("ice") if opened else px("shadow"))
        save(im, name)


def valves():
    for name, on in (("valve", True), ("valve_shut", False)):
        im = Image.new("RGBA", (32, 34) if not on else (16, 32))
        x = 0 if on else 8
        d = ImageDraw.Draw(im)
        d.rectangle((x + 5, 18, x + 10, 31), fill=px("slate"), outline=px("ink"))
        d.line((x + 7, 19, x + 7, 30), fill=px("glow") if on else px("shadow"))
        d.ellipse((x + 1, 6, x + 14, 19), fill=px("vat") if on else px("stone"), outline=px("ink"))
        d.ellipse((x + 4, 9, x + 11, 16), fill=px("shadow"), outline=px("ink"))
        spokes = ((x + 7, 8, x + 7, 17), (x + 3, 12, x + 12, 12)) if on else ((x + 4, 9, x + 11, 16), (x + 11, 9, x + 4, 16))
        for s in spokes:
            d.line(s, fill=px("glow") if on else px("ash"))
        save(im, name)


def floor():
    im = Image.new("RGBA", (64, 32))
    d = ImageDraw.Draw(im)
    d.rectangle((0, 0, 63, 31), fill=px("stone"), outline=px("ink"))
    d.rectangle((3, 3, 60, 28), fill=px("ink"))
    for x in range(7, 60, 6):
        d.rectangle((x, 3, x + 1, 28), fill=px("slate"))
    d.line((3, 28, 60, 28), fill=px("vat"))
    save(im, "drain")
    for n in "123456789":
        im = Image.new("RGBA", (16, 16))
        d = ImageDraw.Draw(im)
        number(d, n, 5, 3, 2, px("vat"))
        save(im, f"row_{n}")


if __name__ == "__main__":
    tanks()
    doors()
    valves()
    floor()
    print("drawn")
