# Chapter 12: The Vats

Area 12 in [brief §8](brief.md#8-world-map-and-areas). About 8 minutes: three fights on the way (one optional) and the area's boss. It
starts at the hatch Seven opened in the Undercroft's north tunnel and ends at the lift behind row nine, with Mum out of her tank and
coming along; the goal then reads "More of the story is on its way", and the Archive picks up from the lift.

![The Vats](../images/vats-map.png)
![Row nine](../images/row_nine-map.png)

## The walk through

| Step | Where | What the player does |
|---|---|---|
| 1 | The Undercroft | Down the Vats' hatch, now a way down (`vats_ladder`) |
| 2 | The Vats | Arrive among eight rows of lit tanks; two drones on patrol (optional); the terminal says row 9 is growing iteration 39 and that Subject H's reset is running |
| 3 | The shutter (east wing) | ACCESS WITHDRAWN: the hatch logged Seven's hand. The shutter is held by coolant pressure, and there is a valve in each wing |
| 4 | Both wings | A fight in front of each valve (`vats_west`: failed clones; `vats_east`: blobs and a clone), then shut the valve. With both shut the shutter goes up |
| 5 | Row nine | The bright tank holds the next you; beside it the next Pip and the next Dad, asleep; Mum is third from the bright one |
| 6 | Mum's tank | Seven stops the reset and lets the water out; the Thirty-Seven climbs out of the drain it runs into (boss) |
| 7 | Mum | She falls out of the tank; she has lost the inn, the feast and the stew, and still has you. She tells you what Vess said about Dad |
| 8 | The lift | Opens on VATS, ARCHIVE, SURFACE. The end for now |

Seven carries soup from Elder Nine: talking to them is a full rest, at any point before Mum is out.

## The Thirty-Seven

Everyone who was reset was poured down one drain. 310 health, defence 3, weak to Shock. It lets a loose clone go (one at a time), then EVERY
VOICE on both of you, ALL HANDS on one, and GATHER, which mends 26 unless it is staggered while it reaches. When it falls it goes back
down the drain, and the water runs clear.

## Decisions

- **Two valves, not a key.** The shutter is shut because Seven opened the hatch, so last area's choice costs something here.
- **Iteration 39 is already growing.** The brief has thirty-seven before you; you are the thirty-eighth.
- **Mum keeps family, loses recipes.** The reset's list stops one line above FAMILY. She comes along in the story, not in fights.
- **Blacking out** from the Undercroft on wakes you in the Discards' camp, no longer on the burnt street.
- **Levels go to 12** (1310 and 1550 experience).
- **No PixelLab.** The tanks, people and the mass were drawn in batch 6; `tools/art/vats.py` draws the lit and drained tanks, shutter,
  valves, lift, drain and row numbers in code; `backdrops.py vats` the fight backdrop.

## How it's built

- `tools/art/levels.py` `vats()` (44 by 26 tiles) and `row_nine()` (36 by 17). Both are dark, and every lit tank is a light.
- `src/story.rs`: goals, looks `vats` and `row_nine`, `shutter`, `valve`, `seven_below`, `hilde_out`, presence, overlays, `lost`.
- `src/battle/rules.rs`: `vats_drones`, `vats_west`, `vats_east`, `thirty_seven`.
- `src/runner/ch12.rs`: the script from `undercroft-end`, checkpoints `vats`, `shutter`, `valve-west`, `shutter-up`, `row-nine`,
  `thirty-seven`, `thirty-seven-gone`, `hilde-free`, `hilde`, `vats-end`.

## Taps, everywhere

Henry's play of the ring found the window, the telescope, the terminals and the hatch all missing taps. The rules are now general
(`src/interact.rs`, `src/map/objects.rs`) and hold for every map:

- **What you see is what you tap.** Everything to look at takes taps over its whole picture, including things drawn into the ground (the
  window, plates, hatches, drains) and every copy of a thing. Where pictures overlap, the one tapped nearest its middle wins.
- **An open way is a door, not a look.** A hatch, shutter or door is looked at while its road is shut; once open, every tap goes through.
- **A door you are standing on opens when tapped.** It used to open only on stepping onto it, so a hatch that opened under your feet was dead.

Checks: `a_tap_on_a_picture_picks_what_it_shows` (nine taps over every picture, at every checkpoint, each ending near enough to act),
`everything_to_look_at_has_a_picture_to_tap`, `a_tap_on_an_open_door_goes_through` (every open door, stepped onto and tapped from its
spot), and the story runner refuses to look at something a tap would walk through.

## Open calls

- **Seven is still not a third fighter, and level 8's upgrade pair is still not given** (lean: the battle-system pass).
- **The brief's "glitch" rewrite of a fight's rules is not built** (lean: the same pass).
- **The lift opens and leads nowhere yet** (lean: keep; the Archive starts there).

## Test results

`heavy cargo test`: 103 pass, clippy clean. Browser smoke, sideways and upright: the 12 new states, the ring's window, a console and the
hatch, all pass in 849 s. From it: Mum moved into the light, and a foe's caption now always stays on an upright phone's screen
(`every_caption_fits_an_upright_phone`). The tightest fight is the Mage against the Thirty-Seven, won with 11 to 24 health left. PixelLab: $0 spent.
