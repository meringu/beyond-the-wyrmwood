# Art

Chunky hand-placed pixels, flat colour, a cartoon cast. Every pixel comes from one fixed palette and every sprite follows the
same size rules, so pictures drawn years and tools apart read as one game.

## Palette: Wyrmwood 32

32 colours in 8 ramps (`tools/art/palette.py`; `src/ui.rs` has the interface's). Interface and text use them too.

| Ramp | Colours, dark to light | Used for |
|---|---|---|
| ink | ink, shadow, slate, stone, ash, bone | Outlines, stone, metal, interface, the Corridor and the Spire |
| leaf | pine, moss, leaf, grass, spring | Grass, trees, crops |
| wood | bark, oak, timber, straw, sand | Wood, dirt paths, leather, darker skin |
| ember | wine, brick, flame, amber, gold | Teepees, roofs, fire, lamps, gold, fair hair |
| skin | skin | The lightest skin; shades into straw and timber |
| sky | night, dusk, sky, ice, mist | Sky, water, Curator skin |
| tech | vat, glow | Curator machines only |
| rot | bruise, wyrm, orchid | The Wyrmwood, magic, the Surface's sky |

- **Teal is a clue.** `vat` and `glow` never appear in the village (areas 1 to 5) except on things the Curators made: the drone in the mine, the
  grey door's lights. A player who notices is on the right track. `qc.py` checks it.
- **Areas are set by ramps, not new colours.** Dusk, night, fire and distance are made by stepping colours along their ramp,
  never by tinting. (The one blend is the dark on underground maps, below.)
- **Outlines.** People, foes, items and anything you can tap have a 1 px `ink` outline. Terrain and buildings use the darkest
  colour of their own ramp.
- Dithering only on large areas, in a regular pattern. No anti-aliasing, no noise.

The game runs warm to cold: green and wood, then purple, red and white, then dark blue and teal, then violet. The Undercroft is the one warm place
after the burning. The Corridor is one white hall with almost nothing in it, on purpose.

## Sizes

| Thing | Size |
|---|---|
| Grid, ground tiles | 16 px |
| People | 32×32 picture, about 26 px tall, feet on the bottom row, 8 directions. Curators are taller |
| Doors | Taller than the people who use them |
| Houses | 48 to 80 wide, 44 to 64 tall |
| Trees | About 32×48, teepees at least 50 tall |
| Small foes, medium, large | 16 to 24, 32, 48 |
| Text | The game's own font (`tools/art/font.py`): capitals 7 px tall |
| Anything to tap | At least 36×36 |

Everything is drawn at the same density and shown at the same scale: nothing is resized, rotated or blended on screen. In fights
people and foes are drawn at twice their map size, or more for a boss, in whole steps.

## The pipeline

```
python3 tools/art/make.py     # under a minute; needs only Python and Pillow
```

It makes every file in `assets/textures` and `assets/maps`, the same every time, from the sources in `art/`, and then checks them. To
change a picture, change what draws it and run it again: an edit to a file in `assets/` is lost.

| Step | Script | What it makes |
|---|---|---|
| Build | `build.py`, `wharf.py` | Raw PixelLab pictures snapped to the palette, trimmed, cleaned of drawn-in ground. Tilesets. Things drawn in code: fences, rails, the ship's walls |
| Walks | `walks.py` | The hero's and Pip's walk cycles, one sheet each |
| Font | `font.py` | The font, drawn glyph by glyph |
| By area | `ring.py`, `undercroft.py`, `vats.py`, `corridor.py`, `archive.py`, `surface.py` | Pictures drawn in code from sprites that exist: open doors, flashes, tanks, the dome |
| Retouch | `retouch.py` | Chosen redraws (`art/pixellab/picked`) and repairs by hand, pixel by pixel. Burnt copies. Pin holes closed |
| Screens | `title.py`, `backdrops.py` | The title's backdrop and logo, the fights' backdrops |
| Maps | `maps.py`, from `levels.py` | Every map: its ground picture, its JSON for the game, and an overview in `docs/maps` |
| Checks | `qc.py` | Below |

**Order matters**, and `make.py` holds it: the sleepers in the tanks are the people as retouched, the pictures that show
tanks come after the tanks, and the valley seen from the ring is drawn from the finished burnt town. `python3 tools/art/maps.py inn` redraws one map alone.

**Raw pictures** are in `art/pixellab`, with the request for each beside it (`spec.json`, `characters.json`, `tilesets/specs.json`). New ones
come from [PixelLab](https://www.pixellab.ai) with `batch.py`, `characters.py` and `tileset.py`, which skip what is already there. They
need a token in `PIXELLAB_TOKEN`. `make.py` never asks PixelLab for anything.

What PixelLab does badly is drawn in code: interiors of the ship, shelves, rails, fences, supports, anything perfectly straight or
that must line up. It also draws ground under buildings whatever the prompt says, which `keep`, `erase`, `trim` and `shadow` in a spec cut away.

### The burnt town

`BURN` in `build.py` is one colour map: greens and woods go to ink, water to black and wine, ember stays, so lit windows read as fire
inside. The burnt town is the same street through that map, so it stays in step with the town. The Mayor's hall is left as it was: that's a clue.

## Maps

`levels.py` describes each map: terrain, roads, objects, people, exits, things to look at, foes. `scene.py` paints and checks it.
`maps.py` writes nothing for the game while any map has a problem.

- **Roads are routes**, lists of points, not painted areas. Every end is at the map's edge, an entrance or another road.
- **Terrains meet only through a tileset that joins them.** Where there is none, the base terrain goes between.
- **Plain ground is mostly plain**: 85% of cells use the plainest tile (`ground.py`).
- **Room to walk.** People stand at least a tile clear of any road; blocking things leave a gap a hero fits through; buildings
  stand three cells apart; everything can be reached from where you start.
- **Things stand where they should.** Nothing stands in water but what floats, a jetty or bridge reaches the water, rails run on
  floor and end in a buffer, a mill's wheel hangs in the river.
- **Underground is dark.** One sheet of dark lies over everything on the map, clear round each lantern, so whoever stands by one is lit
  with the ground. Every light must light the floor round it. Its three steps of alpha are set for the game, which blends in linear light.
- **Flat things** (rugs, hatches, the ring's window) are drawn into the ground, but the JSON says where, so they can be tapped.
- **Things laid over others** (an open door over a shut one) are "people" on the map that the story shows and hides. They have
  two clear rows at the bottom, so they stand 2 px in front of what they cover.

## The checks

`make.py` ends with `qc.py` over every texture:

- **Pin holes**: one to three clear pixels shut in by a drawing, where the ground would show through.
- **Scale**: things people live in or walk under are taller than they are; cats, crates and barrels are smaller.
- **Floating**: a line under a sprite, cut off from it.
- **Teal** in the village.

`python3 tools/art/qc.py art/pixellab/<folder>` checks raw pictures: cropped, too small for the canvas, too busy, ground drawn in.

### By eye

`python3 tools/art/review.py /tmp/sheets` puts every picture on magenta beside the hero. Look at those, then at `docs/maps`.

1. **Cut edges.** Roofs, coats and tails end in an outline, not a straight line at the canvas edge.
2. **No ground** or shadow under a picture.
3. **Scale** beside the hero.
4. **It says what it is.** Cover the name: can you still tell?
5. **It matches the words**: counts (eyes, arms, stones), postures, lights. Search `src/story.rs` for its name.
6. **The same care as its neighbours.** No flat boxes beside shaded rocks.
7. **On the map** nothing floats, fire sits on what burns, walls meet floors, and a door sits in the opening its building was drawn
   with, behind what stands in front of it.
8. **Every state has its picture**: lies, shut, burnt, asleep, broken. The same creature on the map, in its fight and lying beaten is
   recognisably one creature.
9. **Everything you can look at is drawn**, however small.
10. **A full-screen picture** uses the maps' own drawings and shows what its line says: how dark, how many, who.
11. **People who hide** have the thing they hide behind between them and whoever they hide from.
12. **Smoke and flying things** are drawn over everyone.
