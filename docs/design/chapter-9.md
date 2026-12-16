# Chapter 9: The Long Corridor

Area 9 in [brief §8](brief.md#8-world-map-and-areas), the last chapter of Act 2 ([brief §5](brief.md#5-story-by-act)): "Back at
the door: a morose walk, then the fight with the straggler Curator, then his hand on the scanner" and "The corridor: a
long, featureless walk with flashes of your artificial birth, ending the act." About 6 minutes, one fight. It starts at
the end of the burnt street and ends at a sealed door opening on the dark; the goal line then reads "More of the story
is on its way (beyond the sealed door)", which is where Act 3 (the Observation Ring) picks up.

![The Long Corridor](../images/corridor-map.png)

## The walk through

| Step | Where | What the player does | Goal line |
|---|---|---|---|
| 1 | The burnt street | Dad is gone; the goal sends you back to the door | Go back to the Iron Door (the south trail, then east) |
| 2 | The Wyrmwood | The morose walk up the trail: nobody runs now, the mushroom rings and the B in the tree are where they were; Pip keeps looking back for a town that isn't there | the same |
| 3 | The Iron Door | One Curator was left to lock up: he stands in front of the door, rod in hand, back to the trail. The door is shut and its post (a grey post with a teal plate) is by it | Get past the Curator at the door (the Iron Door) |
| 4 | The Iron Door | Tapping him or the door starts the fight (the straggler, the level-9 boss of the walk: a rod that hums before a PURGE BOLT, a sweep that hits everyone; weak to lightning). He sits down against the cliff where he fell (`straggler_down`) | Open the grey door (the post beside it) |
| 5 | The post | You lay his hand on the plate. It reads it; the door grinds aside onto a dark way in, drawn open over the shut door (`door_open`) | Go through the grey door (the Iron Door) |
| 6 | The corridor | One long white hall, no shadows, nothing in it but three pale squares in the floor, each ringed and numbered 1, 2, 3 (a marker laid over each, `plate_1..3` animations), and a sealed door at the east end. Pip: they want them stepped on in order | Step on the pale squares, one at a time (start with the 1) |
| 7 | The pale squares | Each comes back as a memory (the first says so: "it comes back to you ... this is how you were made"), a full-screen cut-in behind the words: waking in a tank (flash 1); the templates, Dad's shoulders and Mum's hands, and you in the middle (flash 2); the thirty-seven tanks before yours, and yours with its light on (flash 3). The next square's marker pulses (`Story::animated`, following `flash_1..3`); done squares and ones not yet due lie dim. A square stepped on out of order says the bright one is the 1 (or 2), back along the hall | Step on the next square (the 2), Step on the last square (the 3) |
| 8 | The sealed door | It opens as you reach it, on the dark, and far below, small and round and green, the dome. Pip names it. The goal reads "More of the story is on its way (beyond the sealed door)" | Go to the sealed door (the east end), then More of the story is on its way (beyond the sealed door) |

## Decisions

- **The Threshold Test is named here and explained in Act 3.** The third flash has the voice say "Threshold Test
  failed. Subject crossed the forest. Reset pending", and "Iterations one to thirty-seven: compromised, purged, reset".
  What the test is for (the Curators want to find the trait that made humans leave the cave, and are afraid of it) is the
  Observation Ring's and the Undercroft's to tell ([brief §3](brief.md#3-setting-and-lore-proposed-filling-the-gaps-in-the-original)).
  The corridor only says what you are: grown, iteration 38, from templates B and H (Dad and Mum), with sixteen years of
  memories loaded. Hilde's and Bram's "templates" echo the B cut in the dead tree and "some of me has been here every time".
- **The sealed door ends the act, it is not an area transition.** Chapter 10 (the Observation Ring) turns the sealed
  door's look into an exit east and puts the ring beyond it; until then it opens on "the dark", and a second look says
  there is more to come.
- **Level 8's upgrade pair is not given here.** No upgrade has a third tier yet; that is a battle-system pass (an open
  call carried from chapters 6 and 7). The straggler is tuned for level 9 with two upgrades each.
- **The flashes are cut-ins, not a map change.** `Step::Flash(picture)` shows a picture over the world behind the talk
  box until the next flash or the end of the talk (`talk.rs`, laid out again when the phone turns). They are built from the
  vats' sprites (`tools/art/corridor.py`), no new PixelLab art.

## How it's built

- `tools/art/levels.py`: `corridor()` (60 by 13 tiles, the ship's white `lab_wall` tileset, wall faces drawn into the ground,
  three `floor_plate` squares, the sealed door; `walls` keep the hero off the wall's face), and the Iron Door's additions
  (the `scanner` post and its light, the `straggler` foe, `straggler_down` and `door_open` as people shown by the story, a
  second exit `grey_door`, `arrivals`: a level can say where the hero steps out of a door, since the spot below the grey door is where
  the Curators stand in the earlier scene). `tools/art/maps.py` writes `assets/maps/corridor.json` and updates the Iron Door.
- `tools/art/corridor.py`: draws the lying Curator, the open door, the scanner post, the floor plate and the three flashes from
  sprites that already exist. Run alone (never `build.py corridor`, which would call PixelLab).
- `src/story.rs`: the goal chain, the arrivals (the trail back, the Curator at the door, the corridor), `road_closed("grey_door")`,
  the looks (door, post, three squares, sealed door), the won lines, `Step::Flash`, `lost` (the corridor is not lost),
  `present` (`straggler_down`, `door_open`), `foes` (the straggler only after Dad).
- `src/battle/rules.rs`: the `straggler` fight (`FIGHTS` is 31 long), `STRAGGLER` moves, its reward (50 gold, 110 XP); `battle.rs`: the
  Iron Door fights on the Wyrmwood's backdrop.
- `src/runner/ch9.rs`: the script from `burning-end`, checkpoints `trail-back`, `straggler`, `straggler-down`, `door-opened`,
  `corridor`, `flash-one`, `flash-two`, `flash-three`, `corridor-end`; Chapter 8's script now ends with the goal back to the
  door, and its both-ways walk to the Wyrmwood happens before Dad.
- Smoke states: the trail back, the Curator at the door, his fight, his remains, the open door, the corridor, the three flashes,
  the sealed door.

## Checks

All earlier checks still run. New: the goal chain (every goal row has a target that exists and can be reached), both ways
through the grey door (the arrival on the Iron Door's side is on free ground, off every door), the Curator stays where he fell
through a talk and a reload (`straggler_down` present from the win on, never before), the foe is only there after Dad, the door
shows open only after the plate, a save in the corridor loads back there at every flash, every flash picture exists
(`every_line_fits_the_box` walks the steps), and the straggler is winnable by every class coming hurt (two thirds health, two
potions), sensibly or as the playtest plays, and punishes button-mashing.

## Open calls

- **The straggler fight comes with no upgrade pair for level 8** (carried over): lean, a battle-system pass later.
- **The Curator lies down; his hand is used without his say** (a person lying down is his picture turned on its side, as with
  Dad). Lean: keep, the brief says "his hand on the scanner".
- **The corridor has no walk cycle of its own and a flash needs a tap or two each**: the squares must be visited in order (a
  premature square says so). Lean: keep.
- **The act ends on a look at the sealed door, not a scene change**: lean, chapter 10 starts from `corridor-end`.
