"""Fight backdrops, drawn from the area's own tiles and sprites: the training yard, the inn's cellar and the Fields.

python3 tools/art/backdrops.py [name ...]  -> assets/textures/ui/battle_yard.png, battle_cellar.png, battle_fields.png,
                                   battle_woods.png, battle_river.png, battle_hill.png, battle_mine.png, battle_wyrm.png
(800 x 400, centred on screen)

The fighters stand on the lower two thirds; the top third is scenery (a tree line, a cellar wall).
"""
import os, random
from PIL import Image, ImageDraw
from ground import pick
from scale_sheet import T
from palette import NAMED as P
from scenes import Scene
from sheets import ROOT

# tall enough to fill a phone held upright below the scenery; src/battle.rs puts row SHOWN[0] - 7 at the screen's top
W, H = 800, 800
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


def fields():
    # the crop field's edge across the top third (the part a phone shows): trees and the barn far off, crops with
    # wheat standing in them, a fence along their edge; the fight happens on the grass in front
    s = Scene("grass", cols=W // 16, rows=H // 16, w=W, h=H)
    s.areas = [("crops", lambda x, y: 6 <= y <= 9)]
    im, _ = s.ground()
    rng = random.Random(5)
    x = -10
    while x < W:  # a tree line behind the crops
        n = rng.choice(["oak_tree.png", "woods/pine_tree.png", "oak_tree.png"])
        spr = T(n)
        if not 40 < x < 150:
            im.alpha_composite(spr, (x, 92 - spr.height + rng.randrange(-4, 3)))
        x += spr.width - 4 + rng.randrange(0, 16)
    barn = T("fields/barn.png")
    im.alpha_composite(barn, (60, 94 - barn.height))
    x = 30
    while x < W:
        spr = T("fields/wheat.png")
        im.alpha_composite(spr, (x, 140 - spr.height + rng.randrange(-8, 6)))
        x += 40 + rng.randrange(0, 50)
    rail = T("fields/fence.png").crop((32, 32, 48, 48))  # the run with neighbours east and west
    for x in range(0, W, 16):
        im.alpha_composite(rail, (x, 146))
    for n, x, b in [("fields/hay_bale.png", 610, 180), ("hearthvale/bush.png", 150, 178), ("hearthvale/bush.png", 700, 186)]:
        spr = T(n)
        im.alpha_composite(spr, (x, b - spr.height))
    im.save(os.path.join(OUT, "battle_fields.png"))


def woods():
    # a clearing in Boarback Woods: a wall of trees across the top (down to where a phone held sideways starts
    # showing it, as in fields()), a few in front at the sides, logs,
    # stumps, ferns and mushrooms; the fight happens on the forest floor
    s = Scene("forest", cols=W // 16, rows=H // 16, w=W, h=H)
    im, _ = s.ground()
    rng = random.Random(9)
    for row, base in enumerate([32, 52, 72, 92, 112, 132, 152]):
        x = -20 + row * 9
        while x < W:  # rows of trees, the back ones first
            spr = T(rng.choice(["woods/pine_tree.png", "oak_tree.png", "woods/pine_tree.png"]))
            im.alpha_composite(spr, (x, base + rng.randrange(-5, 5) - spr.height))
            x += spr.width - 8 + rng.randrange(0, 10) + max(row - 3, 0) * 6
    for x, b in [(-6, 200), (40, 226), (700, 210), (750, 236)]:  # a few closer, at the sides
        spr = T("woods/pine_tree.png")
        im.alpha_composite(spr, (x, b - spr.height))
    for n, x, b in [("woods/log.png", 120, 236), ("woods/stump.png", 640, 222), ("woods/fern.png", 200, 196),
                    ("woods/mushrooms.png", 560, 240), ("woods/fern.png", 680, 260), ("woods/mushrooms.png", 90, 262)]:
        spr = T(n)
        im.alpha_composite(spr, (x, b - spr.height))
    im.save(os.path.join(OUT, "battle_woods.png"))


def river():
    # the Millrun's bank: the far bank's trees across the top, the river across the band a phone shows behind the
    # foes (lily pads on it, the mill and its wheel on the far bank), reeds along the near bank; the fight is on the
    # grass in front
    s = Scene("grass", cols=W // 16, rows=H // 16, w=W, h=H)
    s.areas = [("water", lambda x, y: 6 <= y <= 9)]
    im, _ = s.ground()
    rng = random.Random(13)
    for row, base in enumerate([40, 62, 84]):
        x = -20 + row * 11
        while x < W:  # the far bank's trees, the back ones first; a gap for the mill
            spr = T(rng.choice(["woods/pine_tree.png", "oak_tree.png", "oak_tree.png"]))
            if not 560 < x + spr.width // 2 < 680 or row == 0:
                im.alpha_composite(spr, (x, base + rng.randrange(-4, 4) - spr.height))
            x += spr.width - 6 + rng.randrange(0, 12)
    mill = T("river/mill.png")
    im.alpha_composite(mill, (580, 96 + 5 - mill.height))  # walls on the far bank, the wheel dipping in
    for x, y in [(80, 112), (210, 124), (330, 108), (470, 130), (720, 118), (760, 132)]:
        im.alpha_composite(T("river/lily_pads.png"), (x, y))
    for x, b in [(20, 168), (60, 172), (150, 166), (300, 170), (420, 168), (520, 172), (650, 166), (700, 170),
                 (770, 168)]:
        spr = T("river/reeds.png")
        im.alpha_composite(spr, (x, b - spr.height))
    im.save(os.path.join(OUT, "battle_river.png"))


def hill():
    # the end of the mine road: the rocky hill across the top with pines on it, the mine's mouth in it and its two
    # lanterns, a cart and rubble on the grass; the fight is on the grass in front
    s = Scene("grass", cols=W // 16, rows=H // 16, w=W, h=H)
    s.areas = [("hill", lambda x, y: y <= 7 or (22 <= x <= 30 and y <= 8))]
    im, _ = s.ground()
    rng = random.Random(17)
    for row, base in enumerate([40, 64, 88, 110]):
        x = -20 + row * 13
        while x < W:  # pines on the hill, the back ones first, none in front of the mouth
            spr = T("woods/pine_tree.png")
            if not 330 < x + spr.width // 2 < 470:
                im.alpha_composite(spr, (x, base + rng.randrange(-4, 4) - spr.height))
            x += spr.width + rng.randrange(4, 40)
    for n, x, b in [("mine/mine_entrance.png", 368, 144), ("mine/lantern.png", 346, 150), ("mine/lantern.png", 438, 150),
                    ("mine/mine_cart.png", 560, 176), ("mine/ore_rock.png", 150, 168), ("mine/rubble.png", 250, 172),
                    ("mine/rubble.png", 640, 160), ("objects/rock.png", 60, 160), ("objects/rock.png", 720, 170)]:
        spr = T(n)
        im.alpha_composite(spr, (x, b - spr.height))
    im.save(os.path.join(OUT, "battle_hill.png"))


def mine():
    # a gallery of the Old Mine: the rock wall across the top, lanterns and supports along it, ore and a cart on
    # rails; dark away from the lanterns (scenes.darken, as the mine's maps)
    from scenes import darken
    s = Scene("mine_floor", cols=W // 16, rows=H // 16, w=W, h=H)
    s.areas = [("rock", lambda x, y: y <= 7)]
    s.rails = {(x, 12) for x in range(W // 16)}
    im, _ = s.ground()
    s.draw_rails(im)
    things = [("mine/support.png", 96, 150), ("mine/lantern.png", 180, 146), ("mine/ore_rock.png", 250, 160),
              ("mine/support.png", 380, 150), ("mine/lantern.png", 470, 146), ("mine/mine_cart.png", 540, 204),
              ("mine/support.png", 660, 150), ("mine/lantern.png", 744, 146), ("mine/rubble.png", 30, 164),
              ("mine/rubble.png", 320, 168), ("mine/scrap.png", 610, 160)]
    lights = []
    for n, x, b in things:
        spr = T(n)
        im.alpha_composite(spr, (x, b - spr.height))
        if "lantern" in n:
            lights.append((x + 10, b - 20))
    im = darken(im, lights, radius=90, unlit=lambda x, y: y < 7 * 16 - 8)
    im.save(os.path.join(OUT, "battle_mine.png"))


def wyrm():
    # the Wyrmwood: dead red trees and leafy wyrm trees in rows across the top (down to where a phone held sideways
    # starts showing them), a rot patch and a stone circle behind the foes, mushrooms and eyes in the bushes; the
    # fight is on the moss floor in front
    s = Scene("wyrm_floor", cols=W // 16, rows=H // 16, w=W, h=H)
    s.areas = [("rot", lambda x, y: 9 <= y <= 12 and (4 <= x <= 12 or 36 <= x <= 44))]
    im, _ = s.ground()
    rng = random.Random(21)
    for row, base in enumerate([40, 62, 84, 106, 128, 150]):
        x = -20 + row * 11
        while x < W:  # rows of trees, the back ones first
            spr = T(rng.choice(["wyrmwood/wyrm_tree.png", "wyrmwood/twisted_tree.png", "wyrmwood/twisted_tree.png"]))
            im.alpha_composite(spr, (x, base + rng.randrange(-5, 5) - spr.height))
            x += spr.width - 10 + rng.randrange(0, 14)
    for x, b in [(-6, 214), (30, 238), (716, 222), (756, 244)]:  # a few closer, at the sides
        spr = T("wyrmwood/twisted_tree.png")
        im.alpha_composite(spr, (x, b - spr.height))
    for n, x, b in [("wyrmwood/standing_stone.png", 310, 190), ("wyrmwood/standing_stone.png", 385, 176),
                    ("wyrmwood/standing_stone.png", 460, 176), ("wyrmwood/standing_stone.png", 535, 190),
                    ("wyrmwood/glow_mushrooms.png", 150, 232), ("wyrmwood/glow_mushrooms.png", 640, 236),
                    ("wyrmwood/eyes_bush.png", 250, 214), ("wyrmwood/eyes_bush.png", 690, 204),
                    ("wyrmwood/thorns.png", 110, 200), ("wyrmwood/roots.png", 520, 244),
                    ("wyrmwood/glow_mushrooms.png", 60, 262)]:
        spr = T(n)
        im.alpha_composite(spr, (x, b - spr.height))
    im.save(os.path.join(OUT, "battle_wyrm.png"))


def ring():
    """The Observation Ring: its dark floor panels, a wall of consoles and planters above a long window onto the dome;
    the fight is on the walkway."""
    s = Scene("ring_top", cols=W // 16, rows=H // 16, w=W, h=H)
    s.areas = [("ring_floor", lambda x, y: y >= 11)]
    im, _ = s.ground()
    face = T("objects/ring_face.png")
    for x in range(0, W, 16):
        im.alpha_composite(face, (x, 108 - face.height))
    for i, x in enumerate(range(20, W - 30, 70)):
        spr = T("ring/console.png" if i % 2 else "ring/planter.png")
        im.alpha_composite(spr, (x, 136 - spr.height))
    window = T("ring/dome.png").crop((0, 0, 800, 44))
    d = ImageDraw.Draw(im)
    d.rectangle((0, 136, W, 184), fill=P["shadow"])
    im.alpha_composite(window, (0, 140))
    d.rectangle((0, 184, W, 188), fill=P["slate"])
    d.line((0, 189, W, 189), fill=P["glow"])
    for x in range(0, W, 160):   # mullions
        d.rectangle((x, 136, x + 3, 188), fill=P["shadow"])
    im.save(os.path.join(OUT, "battle_ring.png"))


def under():
    """The Undercroft: concrete floor, a rusty pipe wall with valves, warm bulbs on poles, hay and a scrap teepee."""
    s = Scene("under_top", cols=W // 16, rows=H // 16, w=W, h=H)
    s.areas = [("under_floor", lambda x, y: y >= 6)]
    im, _ = s.ground()
    face = T("objects/under_face.png")
    for x in range(0, W, 16):
        im.alpha_composite(face, (x, 108 - face.height))
    for x in range(30, W - 30, 110):
        im.alpha_composite(T("undercroft/pipe_valve.png"), (x, 108 - 32))
    for x, name in ((20, "scrap_teepee"), (170, "hay_crate"), (300, "scrap_teepee_blue"), (430, "hay_crate"), (560, "scrap_pile")):
        spr = T(f"undercroft/{name}.png")
        im.alpha_composite(spr, (x, 142 - spr.height))
    for x in (110, 250, 400, 520):
        im.alpha_composite(T("undercroft/work_lamp.png"), (x, 150 - 36))
    im.save(os.path.join(OUT, "battle_under.png"))


def vats():
    """The Vats: dark panels, a wall of tanks with someone asleep in most of them, and the coolant lines before it."""
    s = Scene("vat_top", cols=W // 16, rows=H // 16, w=W, h=H)
    s.areas = [("vat_floor", lambda x, y: y >= 6)]
    im, _ = s.ground()
    face, pipe = T("objects/vat_face.png"), T("objects/glow_pipe.png")
    for x in range(0, W, 16):
        im.alpha_composite(face, (x, 108 - face.height))
        im.alpha_composite(pipe, (x, 150))
    row = ("vat_smith", "vat", "vat_farmer", "vat_wenna", "vat", "vat_farmer", "vat_smith", "vat")
    for i, x in enumerate(range(8, W - 32, 44)):
        spr = T(f"vats/{row[i % len(row)]}.png")
        im.alpha_composite(spr, (x, 146 - spr.height))
    im.save(os.path.join(OUT, "battle_vats.png"))


# The rows of a backdrop a phone held sideways shows behind the fighters' heads. Scenery has to be there, not above
# it (the first woods backdrop put its trees above, and its fights looked like an empty lawn).
SHOWN = (90, 170)


def check(name):
    """At least a fifth of the shown band is something other than the plain ground."""
    band = Image.open(os.path.join(OUT, f"battle_{name}.png")).convert("RGB").crop((0, SHOWN[0], W, SHOWN[1]))
    plain = max(band.getcolors(1 << 20))[0] / (band.width * band.height)
    return None if plain < 0.8 else f"battle_{name}.png: the part a phone shows is {plain:.0%} bare ground"


def archive():
    """The Archive: dark panels, a wall of log shelves broken by light pillars."""
    s = Scene("arch_top", cols=W // 16, rows=H // 16, w=W, h=H)
    s.areas = [("arch_floor", lambda x, y: y >= 6)]
    im, _ = s.ground()
    face = T("objects/arch_face.png")
    for x in range(0, W, 16):
        im.alpha_composite(face, (x, 108 - face.height))
    for i, x in enumerate(range(6, W - 30, 38)):
        n, dx = ("light_pillar", 8) if i % 6 == 5 else ("log_shelf_empty" if i % 7 == 3 else "log_shelf", 0)
        spr = T(f"archive/{n}.png")
        im.alpha_composite(spr, (x + dx, 140 - spr.height))
    im.save(os.path.join(OUT, "battle_archive.png"))


def surface():
    """The Surface: the violet sky over the hills, frost to stand on."""
    import surface as art
    im = Image.new("RGBA", (W, H), P["ink"] + (255,))
    d = ImageDraw.Draw(im)
    art.sky(im, d, 96)
    art.land(im, d, 96)
    art.far_spire(d, 250, 104, 6, 6)
    for n, x in [(n, x + k) for k in range(0, W, 340) for n, x in (("alien_rock_tall", 20), ("crystal_plant", 62), ("frost_fern", 130), ("alien_rock", 250))]:
        spr = T(f"surface/{n}.png")
        if x + spr.width < W:
            im.alpha_composite(spr, (x, 146 - spr.height))
    im.save(os.path.join(OUT, "battle_surface.png"))


def spire():
    """The Spire: white panels, pillars with a light in them, a white floor."""
    s = Scene("lab_top", cols=W // 16, rows=H // 16, w=W, h=H)
    s.areas = [("lab_floor", lambda x, y: y >= 6)]
    im, _ = s.ground()
    face = T("objects/lab_face.png")
    for x in range(0, W, 16):
        im.alpha_composite(face, (x, 108 - face.height))
    for x in range(20, W - 24, 76):
        im.alpha_composite(T("spire/pillar.png"), (x, 140 - 72))
    im.save(os.path.join(OUT, "battle_spire.png"))


ALL = {"surface": surface, "spire": spire, "yard": yard, "cellar": cellar, "fields": fields, "woods": woods, "river": river, "hill": hill, "mine": mine, "wyrm": wyrm, "ring": ring, "under": under, "vats": vats, "archive": archive}

if __name__ == "__main__":
    import sys
    os.makedirs(OUT, exist_ok=True)
    names = sys.argv[1:] or list(ALL)  # e.g. `backdrops.py mine`: only that one
    for n in names:
        ALL[n]()
    problems = [p for p in map(check, names) if p]
    if problems:
        raise SystemExit("\n".join(problems))
