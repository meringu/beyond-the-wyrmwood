"""Quality checks for a batch of sprites. Prints one line per problem; exit code 1 if any.

python3 tools/art/qc.py art/pixellab/hearthvale   (run on the raw PixelLab images)
- cropped: opaque pixels on the top, left or right edge of the canvas (the bottom edge is the ground line)
- small: on canvases of 32 px and up, the drawing fills less than 85% of the canvas height
- colours: more than 24 distinct colours (busy)
- tech: Curator colours (vat, glow) in Act 1 art outside the few things the Curators made (art direction §1).
  Checked on built textures: python3 tools/art/qc.py --tech
- ground: a drawn-in ground patch: the bottom rows of a big sprite are mostly grass, dirt or sand colours, or
  spread wider than the body above them (a slab). Run it on the built textures too (assets/textures/<area>).
- floating: a line under a sprite cut off from it by an empty row (the elf's old drawn shadow, Henry 2026-12-14:
  "floating extra black lines under his feet"). Checked on every built texture, the hero's frames one by one:
  python3 tools/art/qc.py --floating
- holes: one to three see-through pixels shut in by a drawing (the ground shows through). retouch.py closes them;
  this checks every built texture: python3 tools/art/qc.py --holes
- scale: something people live in, stand under or walk through is taller than they are (HEADROOM), and nobody's
  picture is cut by its canvas: python3 tools/art/qc.py --scale
"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from PIL import Image

def check(path):
    from recolour import recolour
    im = recolour(Image.open(path))
    w, h = im.size
    a = im.getchannel("A")
    box = a.getbbox()
    if not box:
        return ["empty"]
    problems = []
    edges = {"top": [(x, 0) for x in range(w)], "left": [(0, y) for y in range(h)],
             "right": [(w - 1, y) for y in range(h)]}
    touched = [n for n, pts in edges.items() if sum(1 for p in pts if a.getpixel(p) > 0) > 1]
    if touched:
        problems.append("cropped " + "/".join(touched))
    bw, bh = box[2] - box[0], box[3] - box[1]
    if min(w, h) >= 32 and bh < 0.85 * h:
        problems.append(f"small {bw}x{bh} in {w}x{h}")
    if min(w, h) >= 32:
        problems += ground(im, box)
    n = len({p[:3] for p in im.getdata() if p[3]})
    if n > 24:
        problems.append(f"colours {n}")
    return problems

def ground(im, box):
    from palette import NAMED
    soil = {NAMED[n] for n in ("pine", "moss", "leaf", "grass", "spring", "straw", "sand", "oak")}
    a = im.getchannel("A")
    rows = {y: [x for x in range(box[0], box[2]) if a.getpixel((x, y))] for y in range(box[1], box[3])}
    bottom = [y for y in rows if y >= box[3] - 4]
    pts = [(x, y) for y in bottom for x in rows[y]]
    out = []
    if pts and sum(im.getpixel(p)[:3] in soil for p in pts) > 0.4 * len(pts):
        out.append("ground: bottom rows are mostly grass/dirt colours")
    width = lambda y: (rows[y][-1] - rows[y][0] + 1) if rows[y] else 0
    body = sorted(width(y) for y in rows if box[1] + (box[3] - box[1]) // 2 <= y < box[3] - 6)
    if body and max(width(y) for y in bottom) > 1.12 * body[len(body) // 2] + 2:
        out.append("ground: bottom rows wider than the body (a slab?)")
    return out

ACT1 = ("hearthvale", "interiors", "fields", "woods", "river", "mine")
TECH_ALLOWED = ("mine/drone", "mine/dome_wall", "mine/rust_golem", "mine/scrap", "hearthvale/characters/guard_")  # Curator-made things; the guards are Curators in disguise

def tech(tex):
    """Built Act 1 sprites that use the tech ramp."""
    from palette import NAMED
    teal = {NAMED["vat"], NAMED["glow"]}
    out = []
    for area in ACT1:
        for root, _, files in os.walk(os.path.join(tex, area)):
            for f in sorted(files):
                rel = os.path.relpath(os.path.join(root, f), tex)
                if f.endswith(".png") and not rel.startswith(TECH_ALLOWED):
                    im = Image.open(os.path.join(root, f)).convert("RGBA")
                    n = sum(1 for p in im.getdata() if p[3] and p[:3] in teal)
                    if n:
                        out.append(f"{rel}: tech: {n} teal pixels in Act 1 art")
    return out

def floating(im, box):
    """Pixels in the bottom rows with an empty row between them and the body."""
    a = im.getchannel("A").crop(box)
    rows = [any(a.getpixel((x, y)) for x in range(a.width)) for y in range(a.height)]
    filled = [y for y, r in enumerate(rows) if r]
    if not filled:
        return False
    last = filled[-1]
    gap = any(not rows[y] for y in range(max(0, last - 3), last))
    return gap and any(rows[y] for y in range(max(0, last - 8), max(0, last - 3)))


def floating_all(tex):
    found = []
    for root, _, files in os.walk(tex):
        for f in sorted(files):
            path = os.path.join(root, f)
            if not f.endswith(".png") or "/tiles" in path or "/ui" in path:
                continue
            im = Image.open(path).convert("RGBA")
            # the hero's sheet: 16x32 frames
            boxes = ([(c * 16, r * 32, c * 16 + 16, r * 32 + 32) for r in range(4) for c in range(4)]
                     if f == "player.png" and root == tex else [(0, 0, im.width, im.height)])
            if any(floating(im, b) for b in boxes):
                found.append(f"{os.path.relpath(path, tex)}: floating line under the sprite")
    return found


HERO_TALL = 26
HEADROOM = {"teepee": 50, "stall": 28, "cottage": 44, "inn.png": 56, "smithy": 48, "mayors_hall": 64, "elders_lodge": 48, "barn": 56,
            "lamp_post": 36, "work_lamp": 32, "spire_door": 44}  # part of a file's name: how tall its drawing is at least
SMALLER = {"whiskers": 18, "calf": 28, "crate": 16, "barrel": 18, "sage": 16}  # and things that must stay below the hero


def scale(tex):
    found = []
    for root, _, files in os.walk(tex):
        for f in sorted(files):
            if not f.endswith(".png") or not any(a in root for a in ("hearthvale", "burning", "fields", "undercroft", "surface")):
                continue
            box = Image.open(os.path.join(root, f)).convert("RGBA").getchannel("A").getbbox()
            tall = box[3] - box[1]
            for part, least in HEADROOM.items():
                if part in f and tall < least:
                    found.append(f"{f}: {tall} px tall, needs {least} (the hero is {HERO_TALL})")
            for part, most in SMALLER.items():
                if f.startswith(part) and tall > most:
                    found.append(f"{f}: {tall} px tall, at most {most} (the hero is {HERO_TALL})")
    return found


def holes_all(tex):
    from retouch import OPEN, holes
    found = []
    for root, _, files in os.walk(tex):
        for f in sorted(files):
            path = os.path.relpath(os.path.join(root, f), tex)
            if f.endswith(".png") and not any(o in path for o in OPEN):
                im = Image.open(os.path.join(tex, path)).convert("RGBA")
                if im.width <= 200 and holes(im, 3):
                    found.append(f"{path}: pin holes")
    return found


if __name__ == "__main__":
    if sys.argv[1] in ("--holes", "--scale"):
        check_all = {"--holes": holes_all, "--scale": scale}[sys.argv[1]]
        found = check_all(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets", "textures"))
        print("\n".join(found) or f"{sys.argv[1][2:]}: ok")
        sys.exit(1 if found else 0)
    if sys.argv[1] == "--floating":
        found = floating_all(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets", "textures"))
        print("\n".join(found) or "floating: ok")
        sys.exit(1 if found else 0)
    if sys.argv[1] == "--tech":
        found = tech(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets", "textures"))
        print("\n".join(found) or "tech: ok")
        sys.exit(1 if found else 0)
    bad = 0
    for root, _, files in os.walk(sys.argv[1]):
        for f in sorted(files):
            if f.endswith(".png") and "/characters" not in root:
                for p in check(os.path.join(root, f)):
                    print(f"{os.path.relpath(os.path.join(root, f), sys.argv[1])}: {p}")
                    bad += 1
    sys.exit(1 if bad else 0)
