"""The Archive's own pictures, drawn in code from what exists already (no PixelLab).

python3 tools/art/archive.py   -> assets/textures/archive/{dad_shelf,flash_dad}.png
- dad_shelf: a log shelf with one gold cube on it: Dad's.
- flash_dad: Dad at his table the night before you left, as his log shows it (the cut-in).
"""
import os
from PIL import Image, ImageDraw
from palette import NAMED as P
from scale_sheet import T
from sheets import ROOT

OUT = os.path.join(ROOT, "assets", "textures", "archive")


def px(n):
    return P[n] + (255,)


def dad_shelf():
    im = T("archive/log_shelf_empty.png").convert("RGBA").copy()
    d = ImageDraw.Draw(im)
    d.rectangle((13, 23, 18, 28), fill=px("gold"), outline=px("amber"))
    d.point((14, 24), fill=px("bone"))
    im.save(os.path.join(OUT, "dad_shelf.png"))
    # the same shelf once Mum has taken the log, laid over it (two clear rows under it: it stands 2 px in front)
    bare = T("archive/log_shelf_empty.png").convert("RGBA")
    over = Image.new("RGBA", (bare.width, bare.height + 2))
    over.paste(bare, (0, 0))
    over.save(os.path.join(OUT, "dad_shelf_bare.png"))


def flash_dad():
    """The room at home from above, Dad by the fire, in the pale blue frame of a log."""
    import levels
    level = levels.LEVELS["home"]()
    char = "hearthvale/characters/bram_south.png"
    room, _ = level.scene.render(people=[("bram", char, 136, 104)])
    room = room.convert("RGBA")
    im = Image.new("RGBA", (480, 270), px("ink"))
    room = room.crop((0, 8, room.width, 126)).resize((room.width * 2, 236), Image.NEAREST)
    x, y = (480 - room.width) // 2, (270 - room.height) // 2
    im.alpha_composite(room, (x, y))
    d = ImageDraw.Draw(im)
    for i, c in enumerate(("mist", "ice", "sky")):
        d.rectangle((x - 1 - i, y - 1 - i, x + room.width + i, y + room.height + i), outline=px(c))
    im.save(os.path.join(OUT, "flash_dad.png"))


if __name__ == "__main__":
    dad_shelf()
    flash_dad()
    print("drawn")
