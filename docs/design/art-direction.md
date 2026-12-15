# Art direction

Status: **draft for checkpoint 2**, sprites updated 2026-12-12. Questions for Henry are at the end.

The look stays what it was in 2010–2022: chunky hand-placed pixels, flat colour, a cartoon cast. What changes
is that every pixel now comes from one fixed palette, and every sprite follows the size rules below, so art
from three eras and several people reads as one game.

## 1. Palette: Wyrmwood 32

![The palette](../images/palette.png)

32 colours in 8 ramps. Every pixel in the game is one of these, including the interface and text.

| Ramp | Colours | Used for |
|---|---|---|
| ink | ink, shadow, slate, stone, ash, bone | Outlines, stone, metal, interface, the Corridor and the Spire |
| leaf | pine, moss, leaf, grass, spring | Grass, trees, crops |
| wood | bark, oak, timber, straw, sand | Wood, dirt paths, leather, darker skin |
| ember | wine, brick, flame, amber, gold | Teepees, roofs, fire, lamps, gold, blond hair |
| skin | skin | Lightest skin tone; shades into straw and timber |
| sky | night, dusk, sky, ice, mist | Sky, water, Curator skin, night |
| tech | vat, glow | Curator machines only, plus the Old Mine drone as the first hint |
| rot | bruise, wyrm, orchid | The Wyrmwood, magic, the Surface's sky |

Rules:

- **Tech colours are a clue.** Teal (`vat`, `glow`) never appears in Act 1 except on things the Curators
  made: the drone in the Old Mine, the iron door's lights, and the odd hidden detail. A player who notices
  that is on the right track (pillar 2).
- **Areas are set by ramps, not new colours.** Each area uses a few ramps (see §4). Darkness, dusk and fire
  are made by swapping colours along a ramp (a lookup table per area), never by tinting or blending, so the
  screen stays on palette.
- **Outlines.** Characters, enemies, items and anything you can tap get a 1 px `ink` outline. Terrain and
  buildings don't; they use the darkest colour of their own ramp at the edges. This makes tappable things
  stand out on a small screen.
- **Light comes from the top left.** At most 4 tones per material.
- **Dithering** only on large areas (sky, fog, cliffs, glow), with a regular 2×2 or 4×4 pattern. No
  anti-aliasing and no noise.
- Files for drawing tools: [`art/palette/`](../../art/palette) has `.gpl` (Aseprite, GIMP), `.hex`
  (Lospec) and a 32×1 PNG.

## 2. Sprites so far

Top row of each pair: before. Bottom row: what the game uses now.

![Before and after](../images/recoloured.png)

- **Henry's house and elf** are kept and cleaned up by hand rules: on the palette, the elf in 16×32 frames
  with shaded hair and a ground shadow, the house padded to 80×64 with a stone footing and a door step.
- **Everything else is new**, drawn by [PixelLab](https://www.pixellab.ai) and snapped to the palette: the
  teepees, oak tree, rock, a mine entrance (replacing the rock house), the eyeball at 32×32, and the sword
  and potion icons. The 2012 bow and coins stay, because PixelLab's 16 px attempts were worse.
- **Ground** is two 16 px Wang tilesets from PixelLab: grass with dirt paths, and water with grassy banks.
  Each tile's corners are in a JSON file next to the sheet, so paths and shores join up automatically. This
  replaces the 2012 path, fence, water, cobblestone and cliff tiles.

How it's made, so it can be redone or extended:

- `tools/art/pixellab.py` calls PixelLab with a request file; the requests used are in
  [`art/pixellab/requests`](../../art/pixellab/requests) and the raw results in `art/pixellab/`.
  Objects come from its **pixen** model (cleanest shapes), small icons from **bitforge** with the palette
  forced. The token is in Vault at `secret/pixellab`.
- `python3 tools/art/build.py <area>` rebuilds that area's files in `assets/textures/` from `art/` and touches nothing else (no area: it refuses): nearest palette colour
  for sprites, and a ramp-aware snap for tiles, which keeps small highlights such as water ripples.

Open points:

- The single teepee, tree and rock are now redrawn at the elf's scale (32×40, 32×48, 16×16). The double
  teepee, mine entrance and eyeball are still the larger, busier versions: their small redraws came out as
  mush, so they need another try.
- The house and elf still need a proper cleanup; the house also needs to shrink to the new scale.
- Grass is one tile repeated, so the pattern shows. Step 3 adds variants.

## 3. Size rules

The short side of the screen shows about **240 virtual pixels** (15 rows of 16), scaled up by the whole number
that comes closest (×3, ×4, ×5), and the long side shows as much of the world as fits, so pixels are the same size
whichever way a phone is held: a Pixel 7 shows 566×236 sideways and 236×566 upright, an iPhone 15 511×235. The only
border is the leftover of less than one scale step, in `ink`. Pixels are never scaled by fractions, rotated or mixed
with pixels of another size. The game does this in `src/screen.rs`. (2026-12-13: a width cap of 600 left ink bars on
phones, and 270+ rows felt zoomed out; 2026-12-14: held upright the old rule showed tiny pixels.) On a narrow screen
the interface wraps: the objective line, the talk box and the fight log grow taller, fights stack the foes above the
hero and the actions in rows.

![A mock screen at 480×270 on the 16 px grid, shown at ×2](../images/screen-mock.png)

The mock is built from the game's real files at their real sizes, with the ground laid out by the
tilesets' corner rules. Before this change the doors were shorter than the hero and the eyeball was as big
as a house.

**Same pixel scale everywhere.** Everything is drawn at the elf's density: a 16×32 person, so a tree is
about 32×48 and a teepee 32×40. Fewer pixels keeps things plain; most of the busy look came from objects
drawn at twice the detail of the characters.

| Thing | Size | Notes |
|---|---|---|
| Grid | 16 px | Maps, collisions and paths snap to it. 15 rows tall on screen. |
| Ground tiles | 16×16 | Drawn as LDtk auto-tile sets. The 32 px tiles become 2×2 blocks. |
| People | 16×32 frame | Body about 24 px tall, feet on the bottom row. Curators fill the full 32: they are tall. 4 directions × 4 walking frames. |
| Doors | 16×24 or 32×24 | Taller than people, always. |
| Houses | 48–64 wide, 40–56 tall | Footprint a multiple of 16. Henry's house (80×64) is too big and too detailed for this scale and needs a redraw. |
| Trees | 32 wide, 48 tall | Trunk base one tile. |
| Items and icons | 16×16 | The 2012 icons are already this size. |
| Small enemies | 16×16 to 24×24 | Rats, cats, slimes. |
| Medium enemies | 32×32 | Boars, the eyeball (redrawn from 49×64). |
| Large enemies | 48×48 | Golems, Curator guards in armour. |
| Bosses | 96×96 or more | Fill a third of the screen height. |
| Touch targets | at least 36×36 | 36 virtual px is about 48 phone points at ×4 (the brief's minimum). Small things get an invisible larger hit area. |
| Text | 8 px pixel font, plus a 16 px one for titles | Both in `bone` on `shadow` panels. Chosen in step 3. |

![Size classes at ×3](../images/sizes.png)

**Combat** uses the same pixel size as the map, never a zoomed-in view. Heroes stand on the right in their
16×32 sprites with extra action frames (attack, cast, hurt, guard); enemies stand on the left at their size
class. Intents (§6 of the brief) appear as 16×16 icons with a number above each enemy.

## 4. Mood per area

One image per area, painted only in the palette. They set colour, light and the main shapes, not layouts.

![Mood images for all 15 areas](../images/moods.png)

| # | Area | Ramps | Mood |
|---|---|---|---|
| 1 | Hearthvale | leaf, wood, ember, sky | Bright noon. Warm wood, red teepees, blue sky. Everything a little too tidy. |
| 2 | Hearthvale Fields | wood, leaf, sky | Gold crops in bands, a big sky, four-eyed cows. |
| 3 | Boarback Woods | leaf, wood | Green shade with patches of sun. |
| 4 | Millrun River | sky, leaf, wood | Blue water with white glints, the mill wheel. |
| 5 | Old Mine | ink, wood, ember, tech | Dark with amber lanterns. The drone's glow is the first tech colour. |
| 6 | The Wyrmwood | rot, dark leaf, ink | Greens slide into purple. Fog bands, eyes in the dark. |
| 7 | The Iron Door | dark sky, ink, tech | Night clearing, a grey door with glowing lights, blue-skinned figures. |
| 8 | Hearthvale Burning | ember, ink | Area 1 in ember and ink only. No sky blue. |
| 9 | The Long Corridor | light ink, light sky | White and grey, one vanishing point. The break between the two halves of the game. |
| 10 | Observation Ring | ink, sky, tech | A dark ring, and the whole green dome below. |
| 11 | The Undercroft | ink, wood, ember | Warm lamps under cold pipes, teepees made of scrap. |
| 12 | The Vats | tech, dark sky, ink | Teal tanks with shapes floating inside. |
| 13 | Archive of Iterations | sky, tech, ink | Endless shelves of glowing logs. Blue and cold. |
| 14 | The Surface | rot, light sky, light ink | A violet sky, two moons, pale ground. Cold, strange and beautiful. |
| 15 | The Spire | light ink, tech, sky | Bright white halls; the Director is the only dark shape. |

The game's colour runs warm to cold: Act 1 is warm and green, Act 2 goes purple, then red, then white, Act 3
is dark blue and teal, and Act 4 is violet and white. The Undercroft is the one warm place after the purge.

## 5. Checkpoint 2 questions

1. **Palette:** keep Wyrmwood 32 as is, or change any colours? (A ramp can be added later, but each one
   added makes the whole game a little less unified.)
2. **Tech teal as a clue:** keep teal out of Act 1 apart from Curator-made things?
3. **Scale:** 16 px grid, people in 16×32 frames, 270 px tall screen, as in the mock. Alright?
4. **Outlines** on tappable things only?
5. **Moods:** any area that feels wrong?
6. **Teepees:** the new PixelLab ones, the old ones recoloured, or another try?

## 6. Hearthvale set (batch 1)

New designs for area 1 rather than copies of the old sprites, all at the 16×32 character scale.

![A mock Hearthvale screen at ×2](../images/hearthvale-mock.png)

![Characters: south, west, east, north](../images/hearthvale-characters.png)

![Buildings and props at ×3](../images/hearthvale-props.png)

How they were made (about $0.60 of PixelLab credit for the whole set):

- **Buildings and props:** pixen from text, small canvases (16–64 px). Buildings use the "side" view with a
  prompt for a straight-on front, and the best of two seeds; the spec records each one's view and seed
  ([`art/pixellab/hearthvale/spec.json`](../../art/pixellab/hearthvale/spec.json)). Run
  `python3 tools/art/batch.py <spec>` to make anything missing.
- **Characters:** PixelLab's character model from a description, 32×32, 8 directions
  ([`characters.json`](../../art/pixellab/hearthvale/characters.json), `tools/art/characters.py`). Walk
  cycles come after the designs are approved.
- `python3 tools/art/build.py` snaps everything to the palette into `assets/textures/hearthvale/`.

Checks, run on every batch:

- `python3 tools/art/qc.py <batch folder>` flags sprites cropped at the canvas edge, drawings that don't
  fill their canvas, and busy ones (more than 24 colours after snapping). Cropped ones are regenerated with
  another seed.
- The build trims every sprite to its drawing and stands it on a canvas whose sides are multiples of 16.
- The mock screens refuse objects standing in water, blocking a path or with overlapping bases, paths that
  stop with nowhere to go, and terrains that meet without a transition (`tools/art/scenes.py`; see §7).
- Plain ground is mostly plain (Henry: "the vast majority should be plain green, and only the odd tuft").
  Every `*_variants.png` strip is saved plainest first, and a cell uses tile 0 for 85% of cells and one of the
  detailed tiles otherwise, by the same hash in the mocks (`tools/art/ground.py`) and the game
  (`src/map/tiles.rs`, whose test checks the share).

Perspective: pixen draws small houses from a corner whatever the prompt says. Wide canvases (64×48) with a
"long front wall faces the viewer" prompt give straight-on cottages; bigger buildings use the side view.
Every building in the set is now straight-on.

Not yet: a cobblestone square and walk animations. (Fences came with batch 2.)

## 7. Paths and transitions

A path always leads somewhere, and two kinds of ground never meet edge to edge. These rules hold for the mock
screens now and for the game's map code in step 4:

- **Every path end** is on the map edge, at an entrance (a door, a gate, either end of a bridge, the land end
  of a jetty) or on another path. No stubs that stop in the grass, and no path running into the side of a
  building. A side path is 1 tile wide, a road 2.
- **Paths are routes**, not painted areas: a list of points joined by straight runs. The map is painted from
  the routes, so an end can be checked against the entrances.
- **Terrains meet only through a tileset that joins them** (grass/dirt, grass/water, grass/crops, forest/dirt,
  water/sand). Where there is none (dirt into water, crops into dirt), leave at least one vertex of the shared
  terrain between them, or put an object there that makes the join: a bridge over water, a jetty into it.
- **Fences auto-join** from a 16-tile sheet (`assets/textures/fields/fence.png`, index = N·1 + E·2 + S·4 +
  W·8 for neighbours that are fence or gate), so every run ends on a post and corners and gates connect.
- A building's base may sit up to 6 px onto a road edge (a doorstep); anything else on a path must be
  walkable (bridge, jetty, gate).

`python3 tools/art/scenes.py` builds every mock and exits non-zero on any break of these rules.

## 8. Areas 2–4 (batch 2)

Fields, Boarback Woods and Millrun River, same method as Hearthvale (about $0.25 of credit). New ground:
grass/crops, forest floor/dirt and water/sand tilesets, made with the grass, dirt and water of the first
sets so they match (`art/pixellab/tilesets/specs.json`, `tools/art/tileset.py`). The woods use forest floor
throughout: a grass/forest-floor set came out as one green twice, and each area is its own map anyway.

![Hearthvale Fields at ×2](../images/fields-mock.png)

![Boarback Woods at ×2](../images/woods-mock.png)

![Millrun River at ×2](../images/river-mock.png)

Hearthvale's mock follows the path rule now too: the west branch ends at a jetty on the pond, the east one at
the elder's lodge door, and the street was rearranged so the quest board doesn't stand in the north road.

![Hearthvale at ×2, paths fixed](../images/hearthvale-mock.png)

Fixes in this batch: the mill came with a ground slab, cut off in the build (`trim` in its spec); the barn's
gambrel ridge and the boar chief's twig crown touch the top of their canvases by a pixel or two (kept, the
redraws were worse); the hay bale was drawn twice too big and halved; fences are drawn in code.

## 9. Ground under buildings, and where things meet the ground

PixelLab often draws a patch of ground under a building even when told not to. Batch 3 started by
cleaning that up in the earlier sets:

- **Mill:** the grass slab, a bush and a bench are cut away (`keep` boxes in its spec: the walls and the
  wheel). Its walls stand 5 px above the bottom of the sprite and the wheel hangs below them, so the
  mock now puts the walls on the bank and the wheel in the river, with its bottom 3 rows under the water
  and a foam line on top.
- **Inn:** the grass slab and a bush are gone. **Elder's lodge:** the dirt patch under the door is gone.
  **Well:** redrawn, since the old one stood in a ring of sand that couldn't be cut out cleanly.

![Millrun River at ×2, the wheel in the water](../images/river-mock.png)

How it's checked now:

- `tools/art/qc.py` flags drawn-in ground: bottom rows that are mostly grass, dirt or sand colours, or
  wider than the body above them. Run it on the raw batch and on `assets/textures/<area>`.
- A sprite can say where it meets the ground (`BASES` in `tools/art/scenes.py`): which columns, how far
  up and on what. The mill's walls must be on land and its wheel's waterline on drawn water. That check
  reads the drawn ground pixels, not the tile grid, so a wheel over the bank's edge fails.
- `keep`, `erase` and `shadow` in a spec cut drawn-in ground, clutter and drop shadows out in the build.

## 10. Old Mine and the Wyrmwood (batch 3)

About $0.30 of credit. Three mocks this time: the mine from outside, inside, and the Wyrmwood.

![Outside the Old Mine at ×2](../images/mine-outside-mock.png)

The north road from Hearthvale ends at the tunnel. The entrance sits at the foot of a rocky hill (a new
grass/hill tileset, made from the same grass and the mine's rock so it matches), not alone in a field.

![Inside the Old Mine at ×2](../images/mine-mock.png)

- **Ground:** dirt floor and rock walls from one tileset; the wall tops stay dark.
- **Light:** the mock steps every colour down its ramp away from the lanterns and the drone's scrap, so
  the dark stays in the palette. The step-4 game can do the same with a palette-swap shader.
- **Rails** are drawn in code from a 16-tile auto-join sheet, like the fences. A rail that runs off the
  map joins the edge; every other dead end gets a buffer stop, so a line of track never just stops. Rails
  on rock fail the check.
- **Supports and lanterns** are drawn in code too: PixelLab's came out as a torii gate and a street lamp.

![The Wyrmwood at ×2](../images/wyrmwood-mock.png)

- **Ground:** dark moss floor with a faint slate trail, still violet bog (nothing stands in it but wisps)
  and purple rot patches, each joined to the floor by its own tileset. These snap to a chosen set of
  colours rather than by ramp, because the muted purples landed on grey.
- The bog tileset's corner labels are the other way round from the others. Check each new set against
  its plain tile; `build.py` notes the exceptions.
- Wisps and standing stones are recoloured in the build (violet, darker stone); the violet mushrooms are
  the woods mushrooms with new caps.

![Old Mine and Wyrmwood props and foes at ×3](../images/mine-wyrmwood-props.png)

Not yet: fog bands over the Wyrmwood, and walk cycles for any character.

## 11. The Iron Door and Hearthvale Burning (batch 4)

About $0.12 of credit. Most of area 8 is area 1 recoloured, so it costs almost nothing and stays in step with
any change to Hearthvale.

![The Iron Door at night, ×2](../images/irondoor-mock.png)

- **Ground:** the grass and hill tilesets from outside the mine, darkened for night with the same
  ramp-step lighting as the mine. Only the door's teal lights and the guards' rods light anything.
- **The door** sits in the rock cliff like the mine entrance, with the trail from the Wyrmwood running up
  to it. You and Pip crouch behind the bush; only your heads show.
- **Curators:** a robed one (blue skin, red eyes, white robe) and an armoured guard with a glowing rod,
  8 directions each, plus the guard as a side-view enemy for the straggler fight.

![Hearthvale Burning, ×2](../images/burning-mock.png)

- **Same layout as area 1**, so the player knows the street at once. Every sprite and tile goes through one
  colour map (`BURN` in `tools/art/build.py`): greens and woods go to the ink ramp, water to ink with
  wine glints, ember stays, so the lit windows read as fire inside. Teepee and stall cloth is charred too.
- **New:** a ruined cottage (in place of both cottages), flames large and small, smoke, charred beams and
  the Curator purge drone. Smoke and drones fly, so they may sit over paths.
- The mayor's hall gets no flames in the mock. That's a clue on purpose, since Gorrin is a Curator.

![Iron Door and Burning props at ×3](../images/irondoor-burning-props.png)

Not yet: Bram lying wounded (needs a pose, with the walk cycles), animated flames and smoke.

## 12. The Long Corridor and the Observation Ring (batch 5)

About $0.08 of credit. The first two rooms inside the ship share one set of walls, white in the corridor and
dark on the ring.

![The Long Corridor, ×2](../images/corridor-mock.png)

- **Ground:** the wall tileset is drawn in code (`ship()` in `tools/art/build.py`), not by PixelLab, whose
  rims came out wobbly like rock. Floor panels with a seam every 16 px, a flat grey wall top, a straight rim.
  Wall fronts are 16×32 columns with a light strip, stood along every north wall.
- **Nothing else in it** on purpose: one white hall to a sealed door, after eight areas full of things.
  The flashes of your birth will be full-screen cut-ins, drawn with the Vats.

![The Observation Ring, ×2](../images/ring-mock.png)

- **The same walls in the dark** (ink, steel-blue rim, teal light strip).
- **The window** is a hole in the floor framed by wall top. Under the glass is the dome from above: the
  Woods, burning Hearthvale, the Fields, the Wyrmwood, the mine and the river, each area's own mock at a
  quarter size, one step darker, with glints across. It updates itself when any of those areas change.
- **Props:** consoles and too-tidy planters along the wall, benches facing the window, a coin telescope, and
  the security drone (the ring's enemy).

![Corridor and ring tiles and props at ×3](../images/corridor-ring-props.png)

Not yet: the birth flashes, and the ring's curve (the mock is a straight stretch of it).

## 13. The Undercroft and the Vats (batch 6)

About $0.25 of credit (16 sprites, some retried, and four characters). Both rooms use walls drawn in code, like
the ship's: `under_wall` (concrete floor, dark top, rusty rim) and `vat_wall` (dark floor, ink top, teal rim).

![The Undercroft, ×2](../images/undercroft-mock.png)

- **The Discards' camp** in a wide maintenance tunnel, with a side tunnel north. Teepees rebuilt from sheet
  metal and tarps (Hearthvale's teepees, made from junk), the trader's stall, an oil-drum fire, hay crates and
  the four-eyed cows. Warm bulbs on poles are the only light.
- **Floor:** concrete panels with grit and the odd crack. **Wall fronts** carry a rusty pipe instead of a
  light strip, with valve wheels along it.
- **Characters:** Seven (a short Curator technician in grey overalls with a tablet) and three Discards: the
  trader in a scrap coat, the four-eyed elder with a pipe for a stick, and a kid in goggles. The other three
  Discards will be palette swaps.

![The Vats, ×2](../images/vats-room-mock.png)

- **Tanks** line the wall, each with a sleeper floating in it. The liquid is repainted in code (`vats()` in
  `build.py`): teal with a light strip and bubbles, and a small dark figure whose hair is the colour of the
  villager it copies (Bram, the farmer, you). Hilde's tank stands forward by the terminal. One tank is cracked.
- **Glow conduits** run along the floor as 16 px runs and light it; the rest of the room is dark.
- **Enemies:** a failed clone, a three-eyed clone blob, and the boss, a heap of fused iterations with
  different-coloured hair.

![Undercroft and Vats tiles, props and enemies at ×3](../images/undercroft-vats-props.png)

Not yet: the other three Discards, and the Undercroft's teepees are smaller than Hearthvale's (one tile
narrower); say if they should match.

## 14. Archive of Iterations and the Surface (batch 7)

About $0.25 of credit (27 sprites with retries, Vess, two tilesets) plus $0.03 for a test walk cycle.

![Archive of Iterations, ×2](../images/archive-mock.png)

- **Shelves of logs**, one per earlier Hearthvale: a row along the wall split into aisles by light pillars,
  and a free-standing row with a gap to the log reader in the middle. A few shelves have gone dark. The
  shelves are drawn in code (`shelves()` in `tools/art/build.py`): PixelLab's came out cropped or
  isometric. Walls are a fifth set in `SHIP` (`arch_wall`: dark floor, ink top, ice-blue rim and strip).
- **New:** the log reader, a terminal, crates of cubes, the iteration log and oddity marker icons (16×16),
  two archive sentries, Captain Vess in his guard uniform (8 directions) and Vess unmasked as the boss.

![The Surface, ×2](../images/surface-mock.png)

- **Out through a hatch** in the half-buried hull onto pale frozen ground. Two new tilesets: frost and a
  trodden trail, and frost and an ice sheet (blocked, like water). The ice gets glints and hairline cracks
  in code so it doesn't read as a flat fill.
- **Props:** lavender boulders, banded rock spires, ice-crystal plants (two sizes), violet frost ferns, and
  two frost things (a six-legged fluffball and an ice-plate brute).

![Archive and Surface tiles, props and enemies at ×3](../images/archive-surface-props.png)

Not yet: the Surface's sky (it shows in cut-ins and the title, not on the map), and Vess's south walk.

### Animation test

PixelLab's template walk on Vess: 6 frames per direction, about $0.03 for four directions, clean enough to use
as is (`art/pixellab/archive/animations_vess_walk.png`, rows east, north, west).
