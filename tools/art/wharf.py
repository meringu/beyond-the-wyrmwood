"""The wharf at Hearthvale's pond: a plank walk from the end of the jetty path out over the water.

python3 tools/art/wharf.py   writes assets/textures/hearthvale/wharf.png (levels.py draws it into the town's ground)

Drawn for its spot: the top 28 rows lie on the bank, the rest over water, so posts, ripples and the deck's shadow
are only drawn below that.
"""
import os
from PIL import Image, ImageDraw
from palette import NAMED as P

W, H = 30, 106
DECK = (3, 26)        # the deck's left and right columns
END = 94              # the deck's last row; its front face below
BANK = 28             # rows above this lie on grass


def wharf():
    im = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    x0, x1 = DECK
    # shadow on the water: east of the deck and under its front
    d.rectangle((x1 + 1, BANK + 8, x1 + 2, END + 4), fill=P["night"])
    d.rectangle((x0 + 1, END + 5, x1 + 2, END + 6), fill=P["night"])
    # posts at the sides, standing in the water
    for y in range(BANK + 10, END - 6, 20):
        for x in (x0 - 2, x1 + 1):
            d.rectangle((x, y, x + 1, y + 5), fill=P["bark"])
            d.point((x, y), fill=P["oak"])
            d.point((x + (1 if x > x1 else 0), y), fill=P["timber"])
            d.point((x - 1 if x < x0 else x + 2, y + 6), fill=P["ice"])
            d.point((x + 1 if x < x0 else x, y + 6), fill=P["ice"])
    # planks across, four rows each: a light top edge, the wood, a dark gap
    for i, y in enumerate(range(0, END + 1, 4)):
        wood = P["oak"] if i % 3 else P["timber"]
        d.rectangle((x0, y, x1, min(y + 3, END)), fill=wood)
        d.line((x0, y, x1, y), fill=P["straw"] if i % 3 else P["sand"])
        if y + 3 <= END:
            d.line((x0, y + 3, x1, y + 3), fill=P["bark"])
        # a knot or a worn end here and there
        if i % 4 == 1:
            d.point((x0 + 3 + (i * 5) % 9, y + 2), fill=P["bark"])
    # nails where planks cross the stringers
    for y in range(1, END, 4):
        d.point((x0 + 1, y + 1), fill=P["ash"])
        d.point((x1 - 1, y + 1), fill=P["ash"])
    # side stringers and the front face
    d.line((x0, 0, x0, END), fill=P["bark"])
    d.line((x1, 0, x1, END), fill=P["bark"])
    d.rectangle((x0, END + 1, x1, END + 3), fill=P["bark"])
    d.line((x0 + 1, END + 1, x1 - 1, END + 1), fill=P["oak"])
    # the last posts under the front, ripples where they meet the water
    for x in (x0 + 1, x1 - 2):
        d.rectangle((x, END + 4, x + 1, END + 9), fill=P["bark"])
        d.point((x - 1, END + 10), fill=P["ice"])
        d.point((x + 2, END + 10), fill=P["ice"])
    d.line((x0 + 5, END + 11, x0 + 8, END + 11), fill=P["ice"])
    return im


if __name__ == "__main__":
    out = os.path.join(os.path.dirname(__file__), "..", "..", "assets", "textures", "hearthvale", "wharf.png")
    wharf().save(out)
    print(out)
