"""Fight backdrops, drawn from the area's own tiles and sprites: the training yard and the inn's cellar.

python3 tools/art/backdrops.py   -> assets/textures/ui/battle_yard.png, battle_cellar.png (800 x 400, centred on screen)

The fighters stand on the lower two thirds; the top third is scenery (a tree line, a cellar wall).
"""
import os, random
from PIL import Image, ImageDraw
from ground import pick
from scale_sheet import T
from palette import NAMED as P
from scenes import Scene
from sheets import ROOT

W, H = 800, 400
OUT = os.path.join(ROOT, "assets", "textures", "ui")


def strip(n):
    return [T(f"tiles/{n}_variants.png").crop((i * 16, 0, i * 16 + 16, 16)) for i in range(6)]


def yard():
    # a trodden patch where the fight happens, joined to the grass by the town's own path tiles
    s = Scene("grass", cols=W // 16, rows=H // 16, w=W, h=H)
    s.areas = [("dirt", lambda x, y: ((x - 25) / 17) ** 2 + ((y - 13.5) / 4.6) ** 2 <= 1)]
    im, _ = s.ground()
    # a tree line across the top
    rng = random.Random(3)
    trees = [("oak_tree.png", 0), ("woods/pine_tree.png", 0), ("hearthvale/bush.png", 1)]
    for row, base in enumerate((96, 120, 140)):
        x = -20 + row * 18
        while x < W:
            n, small = rng.choice(trees)
            spr = T(n)
            if not (small and row == 0):
                im.alpha_composite(spr, (x, base - spr.height + rng.randrange(-4, 5)))
            x += spr.width - 6 + rng.randrange(0, 10)
    im.save(os.path.join(OUT, "battle_yard.png"))


def cellar():
    im = Image.new("RGBA", (W, H), P["slate"] + (255,))
    d = ImageDraw.Draw(im)
    wall_bottom = 140
    # the wall: stone blocks
    d.rectangle((0, 0, W, wall_bottom), fill=P["stone"])
    for i, y in enumerate(range(0, wall_bottom, 10)):
        d.line((0, y, W, y), fill=P["slate"])
        for x in range((i % 2) * 14, W, 28):
            d.line((x, y, x, y + 9), fill=P["slate"])
            d.point((x + 1, y + 1), fill=P["ash"])
    d.rectangle((0, wall_bottom - 3, W, wall_bottom), fill=P["shadow"])
    # floor slabs
    for i, y in enumerate(range(wall_bottom + 1, H, 14)):
        d.line((0, y, W, y), fill=P["shadow"])
        for x in range((i % 2) * 12, W, 24):
            d.line((x, y, x, y + 13), fill=P["shadow"])
    # barrels and sacks along the wall, the rat hole in the middle
    things = [("hearthvale/barrel.png", 60), ("hearthvale/barrel.png", 80), ("interiors/sacks.png", 150),
              ("hearthvale/crate.png", 250), ("interiors/rat_hole.png", 384), ("hearthvale/barrel.png", 560),
              ("hearthvale/crate.png", 600), ("hearthvale/crate.png", 616), ("interiors/sacks.png", 700)]
    for n, x in things:
        spr = T(n)
        im.alpha_composite(spr, (x, wall_bottom + 6 - spr.height if "rat_hole" not in n else wall_bottom - spr.height))
    im.save(os.path.join(OUT, "battle_cellar.png"))


if __name__ == "__main__":
    os.makedirs(OUT, exist_ok=True)
    yard()
    cellar()
