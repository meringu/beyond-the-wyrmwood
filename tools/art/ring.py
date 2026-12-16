"""The Observation Ring's own pictures, drawn in code from sprites and maps that already exist (no PixelLab).

python3 tools/art/ring.py     -> assets/textures/ring/{dome,flash_dome,hatch,hatch_open,sentry_down}.png,
                                 assets/textures/corridor/sealed_door_open.png

Does not touch any other texture (build.py's `ring` area would ask PixelLab for sprites: don't run it for this).
- dome: the strip of the dome seen through the ring's floor window: the real maps' ground, a third of their size, a step
  darker, with glints across the glass. Burnt Hearthvale is in the middle of it, and the rest is as it was.
- flash_dome: the whole dome from above (480x270), the cut-in behind the window's talk.
- hatch / hatch_open: the maintenance hatch at the east end, shut (flat, drawn into the floor) and open (warm light).
- sentry_down: the security drone on its side where it fell.
- sealed_door_open: the corridor's end door with its leaves slid apart on the dark, laid over the shut one.
"""
import json, os
from PIL import Image, ImageDraw
from palette import NAMED as P
from recolour import nearest
from scale_sheet import T
from sheets import ROOT
from scenes import step_down

OUT = os.path.join(ROOT, "assets", "textures")
MAPS = os.path.join(ROOT, "assets", "maps")


def px(n):
    return P[n] + (255,)


def save(im, dst):
    path = os.path.join(OUT, dst)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    im.save(path)


def world(k):
    """The dome's floor as one picture, each map reduced k times: the woods, burnt Hearthvale, the Fields over the
    Wyrmwood, the mine road, the river (the places the story has been, as they were seen from above)."""
    rows = [["woods", "burning", "fields"], ["wyrmwood", "mine_road", "river"]]
    cw, ch = 960 // k, 576 // k
    im = Image.new("RGBA", (cw * 3, ch * 2), px("ink"))
    for r, row in enumerate(rows):
        for c, name in enumerate(row):
            g = Image.open(os.path.join(MAPS, name, "ground.png")).convert("RGBA")
            data = json.load(open(os.path.join(MAPS, name + ".json")))
            gw, gh = g.size
            for o in data["objects"]:   # trees and roofs too, so it reads as a place and not a plan
                spr = Image.open(os.path.join(ROOT, "assets", o["sprite"])).convert("RGBA")
                g.alpha_composite(spr, (o["x"], gh - o["y"] - spr.height))
            g = g.resize((cw, ch), Image.BOX)
            im.alpha_composite(g, (c * cw, r * ch))
    # snap to the palette (a box filter blends colours) and go a step darker: it is seen through glass
    im.putdata([nearest(p[:3]) + (255,) for p in im.getdata()])
    return step_down(im)


def glints(im, xs, step=2):
    w, h = im.size
    for x0 in xs:
        for i in range(h):
            x = x0 + i // step
            if 0 <= x < w and (i // 3) % 4 != 3:
                im.putpixel((x, i), px("dusk"))


def dome():
    """800x96: the strip of the dome under the ring's walkway (the window is cells 3..52 of the ring, 6 rows tall)."""
    w = world(3)   # 960 x 384
    im = w.crop((80, 144, 880, 240))
    glints(im, (60, 150, 330, 470, 610, 720))
    save(im, "ring/dome.png")


def flash_dome():
    """The whole dome from above, a bowl of green in the dark, its glass catching light; one pale grid across it."""
    im = Image.new("RGBA", (480, 270), px("ink"))
    d = ImageDraw.Draw(im)
    for y in range(0, 270, 3):   # the dark round it, a faint dither of night
        for x in range((y // 3) % 2 * 2, 480, 4):
            d.point((x, y), fill=px("night"))
    w = world(6)   # 480 x 192
    w = w.resize((420, 168), Image.NEAREST)
    cx, cy = 240, 135
    # the bowl: an ellipse cut from the world, its rim in steel and its glass in pale glints
    mask = Image.new("L", (480, 270), 0)
    ImageDraw.Draw(mask).ellipse((cx - 214, cy - 112, cx + 214, cy + 112), fill=255)
    layer = Image.new("RGBA", (480, 270), (0, 0, 0, 0))
    layer.alpha_composite(w, (cx - 210, cy - 84))
    for y in range(cy - 112, cy + 112):   # past the world's top and bottom edges, the bowl's far glass
        for x in range(cx - 214, cx + 214):
            if layer.getpixel((x, y))[3] == 0:
                layer.putpixel((x, y), px("shadow") if (x + y) % 2 else px("night"))
    im.paste(layer, (0, 0), mask)
    d = ImageDraw.Draw(im)
    d.ellipse((cx - 214, cy - 112, cx + 214, cy + 112), outline=px("slate"), width=2)
    d.ellipse((cx - 218, cy - 116, cx + 218, cy + 116), outline=px("shadow"), width=1)
    d.arc((cx - 200, cy - 100, cx + 200, cy + 100), 200, 250, fill=px("mist"), width=2)   # the glass catching the light
    d.arc((cx - 200, cy - 100, cx + 200, cy + 100), 262, 280, fill=px("ice"), width=1)
    d.arc((cx - 200, cy - 100, cx + 200, cy + 100), 20, 40, fill=px("dusk"), width=2)
    for x in range(cx - 190, cx + 190, 38):   # the faint grid the sky shows at dusk, seen from outside
        for y in range(cy - 100 + abs(x - cx) // 14, cy + 100 - abs(x - cx) // 14, 2):
            d.point((x, y), fill=px("dusk"))
    # window frame: dark mullions at the edges, as if looked at through the floor
    d.rectangle((0, 0, 479, 5), fill=px("shadow"))
    d.rectangle((0, 264, 479, 269), fill=px("shadow"))
    d.rectangle((0, 0, 5, 269), fill=px("shadow"))
    d.rectangle((474, 0, 479, 269), fill=px("shadow"))
    d.line((6, 6, 473, 6), fill=px("glow"))
    save(im, "ring/flash_dome.png")


def hatch():
    """A square hatch in the floor, a yellow safety ring round it: shut (32x16, flat), and open on warm light."""
    for name, opened in (("hatch", False), ("hatch_open", True)):
        im = Image.new("RGBA", (32, 16))
        d = ImageDraw.Draw(im)
        d.rectangle((0, 0, 31, 15), fill=px("slate"), outline=px("ink"))
        for x in range(1, 31):   # yellow ring, dashed
            if x % 4 < 2:
                d.point((x, 1), fill=px("gold"))
                d.point((x, 14), fill=px("gold"))
        for y in range(2, 14):
            if y % 4 < 2:
                d.point((1, y), fill=px("gold"))
                d.point((30, y), fill=px("gold"))
        if opened:
            d.rectangle((5, 3, 26, 12), fill=px("ink"))
            for x in range(5, 27):   # warm light climbing the opening's far wall
                d.point((x, 3), fill=px("amber") if x % 2 else px("flame"))
                d.point((x, 4), fill=px("oak"))
            d.rectangle((10, 6, 21, 11), fill=px("brick"))
            d.line((10, 6, 21, 6), fill=px("gold"))
        else:
            d.rectangle((5, 3, 26, 12), fill=px("stone"), outline=px("shadow"))
            d.line((15, 3, 15, 12), fill=px("shadow"))
            d.rectangle((13, 6, 18, 9), fill=px("ash"), outline=px("shadow"))
        save(im, f"ring/{name}.png")


def sentry_down():
    foe = T("ring/security_drone.png")
    box = foe.getchannel("A").getbbox()
    lying = foe.crop(box).rotate(90, expand=True)
    sheet = Image.new("RGBA", foe.size)
    sheet.alpha_composite(lying, ((foe.width - lying.width) // 2, foe.height - lying.height))
    # a dead lens: the eye gone dull
    px_ = sheet.load()
    for y in range(sheet.height):
        for x in range(sheet.width):
            r, g, b, a = px_[x, y]
            if a and r > 150 and g < 110 and b < 90:
                px_[x, y] = px("slate")
    save(sheet, "ring/sentry_down.png")


def sealed_door_open():
    """The corridor's end door (32x48) with the two leaves slid apart: a dark way in, the teal light along each edge."""
    door = T("corridor/sealed_door.png")
    d = ImageDraw.Draw(door)
    for x in range(12, 20):
        for y in range(11, 48):
            k = (y - 11) / 36
            d.point((x, y), fill=px("ink") if k < 0.8 else px("shadow"))
    for y in range(11, 48):
        d.point((11, y), fill=px("stone"))
        d.point((20, y), fill=px("stone"))
        d.point((12, y), fill=px("vat") if y % 3 else px("glow"))
        d.point((19, y), fill=px("vat") if y % 3 else px("glow"))
    for x in range(12, 20):   # teal on the sill
        d.point((x, 46), fill=px("glow") if x % 2 else px("vat"))
        d.point((x, 47), fill=px("vat"))
    save(door, "corridor/sealed_door_open.png")


if __name__ == "__main__":
    dome()
    flash_dome()
    hatch()
    sentry_down()
    sealed_door_open()
    print("drawn")
