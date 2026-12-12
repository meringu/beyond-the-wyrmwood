"""A props sheet for the docs: built sprites in rows, bottoms aligned, at x3.

python3 tools/art/props.py docs/images/<name>.png "mine/bat mine/slime" "wyrmwood/wisp ..."   (one argument per row)
"""
import os, sys
from PIL import Image
from sheets import BG
from scale_sheet import T

def sheet(rows, gap=6):
    ims = [[T(n + ".png") for n in r.split()] for r in rows]
    w = max(sum(i.width + gap for i in r) for r in ims) + gap
    h = sum(max(i.height for i in r) + gap + 2 for r in ims) + gap
    out, y = Image.new("RGBA", (w, h), BG + (255,)), gap
    for r in ims:
        rh, x = max(i.height for i in r), gap
        for i in r:
            out.alpha_composite(i, (x, y + rh - i.height))
            x += i.width + gap
        y += rh + gap + 2
    return out.resize((w * 3, h * 3), Image.NEAREST)

if __name__ == "__main__":
    sheet(sys.argv[2:]).save(sys.argv[1])
