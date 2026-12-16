"""The Long Corridor and the Iron Door's last scene, drawn in code from sprites that already exist (no PixelLab).

python3 tools/art/corridor.py     -> assets/textures/corridor/*, assets/textures/irondoor/{straggler_down,iron_door_open,scanner}.png

Does not touch any other texture (build.py's `corridor` area would ask PixelLab for sprites: don't run it for this).
- straggler_down: the Curator foe turned on his side, lying where he fell (as Dad lies in the burnt town).
- iron_door_open: the door's middle, drawn open (a dark way in, teal light spilling out), laid over the closed door.
- scanner: a waist-high grey post with a smooth teal plate, by the door.
- floor_plate: a paler square in the corridor's floor, where a flash of the hero's birth comes back (baked into the
  ground; the marker below is laid over it).
- plate_N_K: the numbered marker laid over each square (a map animation, `Story::animated`): frame 0 is dim (done, or
  not its turn yet); 1..4 swell from a faint ring to a bright teal one, stepped through while it is the next square.
- flash_1..3: full-screen cut-ins (480x270) built from the vats' sprites: waking in the vat, the templates, the
  thirty-seven before.
"""
import os
from PIL import Image, ImageDraw
from palette import NAMED as P
from scale_sheet import T
from sheets import ROOT

OUT = os.path.join(ROOT, "assets", "textures")


def px(n):
    return P[n] + (255,)


def save(im, dst):
    path = os.path.join(OUT, dst)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    im.save(path)


def straggler_down():
    foe = T("irondoor/curator_foe.png")
    box = foe.getchannel("A").getbbox()
    lying = foe.crop(box).rotate(90, expand=True)
    sheet = Image.new("RGBA", foe.size)
    sheet.alpha_composite(lying, ((foe.width - lying.width) // 2, foe.height - lying.height))
    save(sheet, "irondoor/straggler_down.png")


def door_open():
    """The middle 32 columns of the door, its panel slid aside to a dark way in, light spilling on the floor. Two
    clear rows under it: it stands 2 px in front of the door's base (so it draws over it)."""
    door = T("irondoor/iron_door.png")
    mid = door.crop((16, 0, 48, 48))
    d = ImageDraw.Draw(mid)
    # the panel (x 24..37, y 17..39 in the door) is x 8..21 here: the leaf slid left, a dark opening to its right
    for x in range(12, 21):
        for y in range(18, 39):
            k = (y - 18) / 20
            d.point((x, y), fill=px("ink") if k < 0.7 else px("shadow") if k < 0.85 else px("slate"))
    for y in range(18, 39):
        d.point((11, y), fill=px("stone"))   # the leaf's edge
        d.point((12, y), fill=px("vat") if y % 3 else px("glow"))   # the light along it
    for x in range(12, 21):   # teal on the sill, from the light inside
        d.point((x, 38), fill=px("vat"))
        d.point((x, 39), fill=px("glow") if x % 2 else px("vat"))
    out = Image.new("RGBA", (32, 50))
    out.alpha_composite(mid, (0, 0))
    save(out, "irondoor/iron_door_open.png")


def scanner():
    im = Image.new("RGBA", (16, 28))
    d = ImageDraw.Draw(im)
    d.rectangle((5, 12, 10, 27), fill=px("stone"), outline=px("ink"))
    d.rectangle((3, 4, 12, 13), fill=px("slate"), outline=px("ink"))
    d.rectangle((5, 6, 10, 11), fill=px("vat"))          # the plate, a hand's size at this scale
    d.line((5, 6, 10, 6), fill=px("glow"))
    d.point((7, 8), fill=px("glow"))
    d.line((5, 26, 10, 26), fill=px("shadow"))
    save(im, "irondoor/scanner.png")


def floor_plate():
    im = Image.new("RGBA", (32, 16))
    d = ImageDraw.Draw(im)
    d.rectangle((0, 0, 31, 15), fill=px("mist"), outline=px("ice"))
    d.rectangle((3, 3, 28, 12), outline=px("bone"))
    d.line((4, 7, 27, 7), fill=px("ice"))
    save(im, "corridor/floor_plate.png")


def plate_marker(n, k):
    """32x16 square with a ring and its number; k 0 (dim) to 4 (bright)."""
    ring = [px("ice"), px("vat"), px("vat"), px("vat"), px("glow")][k]
    fill = [None, None, None, px("mist"), px("vat")][k]
    digit = [px("stone"), px("stone"), px("slate"), px("slate"), px("bone")][k]
    im = Image.new("RGBA", (32, 16), px("mist"))
    d = ImageDraw.Draw(im)
    d.rectangle((0, 0, 31, 15), outline=px("ice"))
    d.ellipse((3, 1, 28, 14), fill=fill, outline=ring)
    if k >= 2:
        d.ellipse((5, 3, 26, 12), outline=ring)
    if k == 4:
        d.ellipse((7, 4, 24, 11), fill=px("vat"))
    number(d, str(n), 14, 5, 1, digit)
    return im


def plate_markers():
    for n in (1, 2, 3):
        for k in range(5):
            save(plate_marker(n, k), f"corridor/plate_{n}_{k}.png")


def vignette(im, strength):
    """Ink creeping in from the edges, in whole palette steps (a dither, not a gradient)."""
    w, h = im.size
    out = im.copy()
    px_ = out.load()
    for y in range(h):
        for x in range(w):
            dx, dy = abs(x - w / 2) / (w / 2), abs(y - h / 2) / (h / 2)
            d = max(dx, dy * 1.2) + (0.03 if (x + y) % 2 else -0.03)
            if d > strength:
                px_[x, y] = P["ash"] + (255,) if d < strength + 0.12 else P["stone"] + (255,)
    return out


DIGITS = {"0": ["111", "101", "101", "101", "111"], "1": ["010", "110", "010", "010", "111"], "2": ["111", "001", "111", "100", "111"],
          "3": ["111", "001", "011", "001", "111"], "4": ["101", "101", "111", "001", "001"], "5": ["111", "100", "111", "001", "111"],
          "6": ["111", "100", "111", "101", "111"], "7": ["111", "001", "010", "010", "010"], "8": ["111", "101", "111", "101", "111"], "9": ["111", "101", "111", "001", "111"]}


def number(d, text, x, y, k, colour, mirrored=False):
    """`text` in 3x5 digits, k px to a dot; mirrored: as read from the far side of the glass."""
    glyphs = [DIGITS[c] for c in text]
    if mirrored:
        glyphs = [[r[::-1] for r in g] for g in reversed(glyphs)]
    for i, g in enumerate(glyphs):
        for gy, row in enumerate(g):
            for gx, c in enumerate(row):
                if c == "1":
                    px0, py0 = x + (i * 4 + gx) * k, y + gy * k
                    d.rectangle((px0, py0, px0 + k - 1, py0 + k - 1), fill=colour)


def scaled(sprite, k):
    return sprite.resize((sprite.width * k, sprite.height * k), Image.NEAREST)


def flash(n):
    im = Image.new("RGBA", (480, 270), px("bone"))
    d = ImageDraw.Draw(im)
    for y in range(0, 270, 18):   # the corridor's floor panels, faint, in whatever the flash is
        d.line((0, y, 480, y), fill=px("mist"))
    for x in range(0, 480, 32):
        d.line((x, 0, x, 270), fill=px("mist"))
    vat = lambda name: T(f"vats/{name}.png")
    if n == 1:   # waking in a vat: one tank, tubes either side, the floor line, a light from above
        d.polygon([(240, 0), (150, 270), (330, 270)], fill=px("mist"))
        d.rectangle((0, 226, 480, 270), fill=px("ash"))
        d.line((0, 226, 480, 226), fill=px("stone"))
        for x, flip in ((46, False), (370, True)):
            t = scaled(T("vats/tube_bundle.png"), 2)
            im.alpha_composite(t.transpose(Image.FLIP_LEFT_RIGHT) if flip else t, (x, 150))
        im.alpha_composite(scaled(vat("vat_hero"), 4), (176, 20))
        number(d, "38", 230, 76, 3, px("bone"))   # on its collar, read from outside
    elif n == 2:   # the templates: Bram and Hilde, and what was made from them between
        d.rectangle((0, 226, 480, 270), fill=px("ash"))
        d.line((0, 226, 480, 226), fill=px("stone"))
        for x, name in ((50, "vat_bram"), (192, "vat_hero"), (334, "vat_hilde")):
            im.alpha_composite(scaled(vat(name), 3), (x, 64))
        for x in (146, 288):   # a line from each template to the middle tank
            d.line((x, 156, x + 40, 156), fill=px("vat"), width=2)
    else:   # the thirty-seven before: rows of dark tanks, numbered, broken and empty, and one lit at the end
        d.rectangle((0, 0, 480, 270), fill=px("ink"))
        for k, left, step, base, shade in ((1, 44, 35, 78, "night"), (2, 34, 75, 238, "shadow")):   # rows going back into the dark
            for col in range(8 if k == 1 else 4):
                name = "vat_broken" if k == 2 and col % 2 else "tank_drained" if (col + k) % 3 == 0 else "vat"
                t = scaled(vat(name).crop((6, 0, 38, 56) if name == "vat_broken" else (0, 0, 32, 56)), k)
                dark = Image.new("RGBA", t.size, P[shade] + (170 if k == 2 else 215,))
                dark.putalpha(t.getchannel("A").point(lambda a, k=k: (150 if k == 2 else 205) if a else 0))
                t.alpha_composite(dark)
                im.alpha_composite(t, (left + col * step, base - t.height))
                if k == 2:
                    number(d, str(34 + col), left + col * step + 25, base - t.height + 30, 2, px("ash"))
        for y in range(270):   # the last one's light, in whole steps
            for x in range(300, 480):
                r = (((x - 400) / 78) ** 2 + ((y - 156) / 118) ** 2) ** 0.5 + (0.04 if (x + y) % 2 else -0.04)
                if im.getpixel((x, y))[:3] == P["ink"] and r < 1:
                    im.putpixel((x, y), px("vat" if r < 0.55 else "pine" if r < 0.8 else "shadow"))
        im.alpha_composite(scaled(vat("vat_hero"), 3), (352, 70))   # the last: lit, with its number
        number(d, "38", 393, 113, 2, px("bone"))
    save(im if n == 3 else vignette(im, 0.94 if n == 1 else 0.88), f"corridor/flash_{n}.png")


if __name__ == "__main__":
    straggler_down()
    door_open()
    scanner()
    floor_plate()
    plate_markers()
    for n in (1, 2, 3):
        flash(n)
    print("drawn")
