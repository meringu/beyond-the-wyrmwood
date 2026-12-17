"""Makes every picture and map in the game from the sources in art/: python3 tools/art/make.py (under a minute).

Everything in assets/textures and assets/maps comes out of this, the same every time, so a picture is changed by
changing what draws it and running this again. It ends with the checks (qc.py, and the maps' own) and fails if one does.

The order matters: some pictures are drawn from others (docs/art.md, "The pipeline").
"""
import archive, backdrops, build, corridor, font, maps, qc, retouch, ring, surface, title, undercroft, vats, walks, wharf


def main():
    build.core()
    retouch.wyrm_hill()
    wharf.main()           # before the towns: the burnt town's is made from it
    build.areas()
    walks.main()
    font.main()
    for part in (ring.small, undercroft, vats, corridor, archive):
        part() if callable(part) else part.main()
    retouch.main()
    surface.main()
    vats.tanks()           # again, now the people asleep in them have been retouched
    corridor.flashes()     # and the pictures that show those tanks
    title.main()
    retouch.main()
    ring.views()           # the valley through the glass: every tree and the burnt town are final by now
    backdrops.main()
    retouch.pin_holes()
    maps.main()
    qc.main()


if __name__ == "__main__":
    main()
