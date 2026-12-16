"""The Undercroft's own pictures, drawn in code from the palette (no PixelLab).

python3 tools/art/undercroft.py   -> assets/textures/undercroft/{vats_hatch,vats_hatch_open}.png

The hatch at the end of the north tunnel, down to the Vats: shut (32x16, flat, drawn into the floor) and open on teal
light (laid over it while the story says so). Does not touch any other texture.
"""
import os
from PIL import Image, ImageDraw
from palette import NAMED as P
from sheets import ROOT

OUT = os.path.join(ROOT, "assets", "textures", "undercroft")


def px(n):
    return P[n] + (255,)


def hatch():
    for name, opened in (("vats_hatch", False), ("vats_hatch_open", True)):
        im = Image.new("RGBA", (32, 16))
        d = ImageDraw.Draw(im)
        d.rectangle((0, 0, 31, 15), fill=px("slate"), outline=px("ink"))
        for x in range(1, 31):   # a teal ring, dashed
            if x % 4 < 2:
                d.point((x, 1), fill=px("vat"))
                d.point((x, 14), fill=px("vat"))
        for y in range(2, 14):
            if y % 4 < 2:
                d.point((1, y), fill=px("vat"))
                d.point((30, y), fill=px("vat"))
        if opened:
            d.rectangle((5, 3, 26, 12), fill=px("ink"))
            for x in range(5, 27):   # cold light climbing the opening's far wall
                d.point((x, 3), fill=px("glow") if x % 2 else px("vat"))
                d.point((x, 4), fill=px("vat"))
            d.rectangle((10, 6, 21, 11), fill=px("night"))
            d.line((10, 6, 21, 6), fill=px("glow"))
        else:
            d.rectangle((5, 3, 26, 12), fill=px("shadow"), outline=px("ink"))
            d.line((15, 3, 15, 12), fill=px("ink"))
            d.rectangle((13, 6, 18, 9), fill=px("stone"), outline=px("ink"))
            d.point((15, 7), fill=px("glow"))
            d.point((16, 7), fill=px("glow"))
        os.makedirs(OUT, exist_ok=True)
        im.save(os.path.join(OUT, f"{name}.png"))


if __name__ == "__main__":
    hatch()
    print("drawn")
