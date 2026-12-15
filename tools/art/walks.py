"""Walk cycles for 8-direction PixelLab characters: download a character's walking animation, then pack it into
one sheet the game steps through.

python3 tools/art/walks.py <character id> <name> [<characters folder>]
  e.g. python3 tools/art/walks.py 8e01c43d-d374-4b73-99af-840c02591733 pip art/pixellab/hearthvale/characters
Make the animation first (PixelLab /characters/animations, template_animation_id "walking"), then run this.
Writes <folder>/<name>_walk/<direction>_<frame>.png (as drawn, 48 px) and
assets/textures/hearthvale/characters/<name>_walk.png: one row per direction in DIRS order, one 32 px column a
frame, cropped so the feet land where they do in the standing sprites (<name>_<direction>.png).
"""
import os, sys
from PIL import Image

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
# the row order src/follow.rs reads the sheet in
DIRS = ["south", "south-west", "west", "north-west", "north", "north-east", "east", "south-east"]
SIZE = 32

def fetch(cid, folder):
    from characters import get, download
    os.makedirs(folder, exist_ok=True)
    for a in get(f"/characters/{cid}")["animations"]:
        if a["animation_type"] != "walking":
            continue
        for d in a["directions"]:
            for i, url in enumerate(d["frames"]):
                download(url, os.path.join(folder, f"{d['direction']}_{i}.png"))

# whose walk gets steady_heads: the elf's walk is fine as drawn (its scarf moves in the top rows)
STEADY = {"pip"}
# rows from the top that hold the head (hair and face); the shoulders start below
HEAD_ROWS = 14

def steady_heads(sheet):
    """Every frame of a row gets the row's first frame's head, so the head holds still while the legs walk (Henry
    2026-12-15: Pip's head wobbled; PixelLab redrew it a pixel to the side, a different shape, every frame of the
    west walk). Returns how many frames changed."""
    changed = 0
    for r in range(sheet.height // SIZE):
        head = sheet.crop((0, r * SIZE, SIZE, r * SIZE + HEAD_ROWS))
        for i in range(1, sheet.width // SIZE):
            box = (i * SIZE, r * SIZE, (i + 1) * SIZE, r * SIZE + HEAD_ROWS)
            if sheet.crop(box).tobytes() != head.tobytes():
                sheet.paste(head, box[:2])
                changed += 1
    return changed

def pack(name, folder, standing):
    frames = {d: sorted((f for f in os.listdir(folder) if f.startswith(d + "_") and f[len(d) + 1:-4].isdigit()),
                        key=lambda f: int(f[len(d) + 1:-4])) for d in DIRS}
    n = min(len(v) for v in frames.values())
    sheet = Image.new("RGBA", (SIZE * n, SIZE * len(DIRS)))
    for r, d in enumerate(DIRS):
        stand = Image.open(os.path.join(standing, f"{name}_{d}.png")).convert("RGBA").getbbox()
        first = Image.open(os.path.join(folder, frames[d][0])).convert("RGBA")
        box = first.getbbox()
        # line the feet (bottom) and the middle up with the standing sprite
        dx = (box[0] + box[2]) // 2 - (stand[0] + stand[2]) // 2
        dy = box[3] - stand[3]
        for i, f in enumerate(frames[d][:n]):
            im = Image.open(os.path.join(folder, f)).convert("RGBA").crop((dx, dy, dx + SIZE, dy + SIZE))
            sheet.alpha_composite(im, (SIZE * i, SIZE * r))
    steady = steady_heads(sheet) if name in STEADY else 0
    out = os.path.join(standing, f"{name}_walk.png")
    sheet.save(out)
    print(f"{steady} frames got their row's head")
    print(out, sheet.size, n, "frames")

if __name__ == "__main__":
    sys.path.insert(0, os.path.dirname(__file__))
    cid, name = sys.argv[1], sys.argv[2]
    chars = sys.argv[3] if len(sys.argv) > 3 else os.path.join(ROOT, "art/pixellab/hearthvale/characters")
    folder = os.path.join(chars, f"{name}_walk")
    if cid != "-":
        fetch(cid, folder)
    pack(name, folder, os.path.join(ROOT, "assets/textures/hearthvale/characters"))
