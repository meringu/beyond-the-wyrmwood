"""The Vats' own pictures, drawn in code from the palette and the tanks that exist already (no PixelLab).

python3 tools/art/vats.py   -> assets/textures/vats/*.png listed in `ALL` below

Does not touch any other texture (build.py's `vats` area would ask PixelLab: don't run it for this).
- vat_pip: the sleeper's tank with Pip's hair; vat_bright: the hero's, its lamp on (the one bright tank in row nine).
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
LIQUID = (9, 20, 24, 33)  # the liquid inside the glass (build.py vats)


def px(n):
    return P[n] + (255,)


def save(im, name):
    im.save(os.path.join(OUT, f"{name}.png"))


def recolour(im, swaps, box):
    out = im.copy()
    for y in range(box[1], box[3]):
        for x in range(box[0], box[2]):
            p = out.getpixel((x, y))
            if p in swaps:
                out.putpixel((x, y), swaps[p])
    return out


def hair(im):
    """The sleeper's hair colour: the row of it at the top of the figure."""
    return im.getpixel((16, LIQUID[1]))


def tanks():
    hero, hilde, plain = (T(f"vats/{n}.png").convert("RGBA") for n in ("vat_hero", "vat_hilde", "vat"))
    save(recolour(hero, {hair(hero): px("amber")}, LIQUID), "vat_pip")
    bright = recolour(hero, {px("vat"): px("glow"), px("glow"): px("bone")}, LIQUID)
    d = ImageDraw.Draw(bright)
    d.line((10, 18, 22, 18), fill=px("bone"))   # the lamp under the cap
    save(bright, "vat_bright")
    drained = Image.new("RGBA", (32, 50))
    body = plain.copy()
    for y in range(LIQUID[1], LIQUID[3]):
        for x in range(LIQUID[0], LIQUID[2]):
            body.putpixel((x, y), px("shadow") if x not in (10, 11) else px("slate"))
    for x in range(LIQUID[0], LIQUID[2]):   # what is left in the bottom
        body.putpixel((x, LIQUID[3] - 1), px("vat"))
    drained.alpha_composite(body)
    save(drained, "tank_drained")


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
