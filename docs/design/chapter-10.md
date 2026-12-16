# Chapter 10: The Observation Ring

Area 10 in [brief §8](brief.md#8-world-map-and-areas), the first of Act 3 ([brief §5](brief.md#5-story-by-act)): "Observation Ring:
you look down on the dome and see the whole lie at once." About 6 minutes, three fights. It starts at the corridor's
sealed door and ends at a hatch in the floor opening on warm light and, far off, a cow; the goal then reads "More of the story
is on its way (down the hatch)", which is where the Undercroft picks up.

![The Observation Ring](../images/ring-map.png)

## The walk through

| Step | Where | What the player does | Goal line |
|---|---|---|---|
| 1 | The corridor | The sealed door now stands open (drawn open over the shut one, `sealed_door_open`) and the way through is the exit at its foot | Go through the sealed door (the east end) |
| 2 | The ring | A long dark walkway: wall and consoles and planters on one side, glass on the other; drones hang over it | Look through the window (the glass in the floor) |
| 3 | The window | A full-screen cut-in of the whole dome from above (`ring/flash_dome.png`): the woods, the Fields, the Millrun, the Wyrmwood, and a black scar where the town was. Pip: the sun sets in the wrong place, the grey wall in the mine was the bowl's | Read the consoles along the wall (the north wall) |
| 4 | The walkway | Two optional pairs of security drones (`drones_west`, `drones_east`, the ring's trash fights) | the same |
| 5 | The consoles | In any order. 1: the schedule, and someone has typed the hero's name in the margin. 2: the Threshold Test explained (to learn what made humans leave the cave, and whether it can be kept from spreading; thirty-seven crossed, thirty-seven reset; Template B crossed first every time). 3: the reset queue (Hilde, held below in the Vats). The third one read sounds the alarm: the light goes red and the sentry drone drops in front of the hatch | Get past the drone at the hatch (the east end) |
| 6 | The hatch | The sentry fight (the ring's boss, level 10); the drone lies on its side where it falls (`sentry_down`) | Look at the hatch (the east end) |
| 7 | The hatch | You heave it up: a ladder, warm orange light, hay and hot metal, a cow a long way off (`hatch_open` drawn over the shut hatch) | More of the story is on its way (down the hatch) |

## Decisions

- **The Threshold Test is explained here, on a console, not by a person.** It is the Curators' own wording, flat and polite,
  and Pip reads it for the player ("they're not curious, they're frightened"). The Undercroft's Discards add the human side.
- **The alarm is the gate.** Reading all three consoles sets `alarm` and the sentry appears (`Story::foes` filters it until
  then, as with the straggler), so the area's boss is earned by what the player read, not by walking east.
- **A seed for Seven, unnamed.** Console 1 has the hero's name typed in the margin; the coin telescope's eyepiece is warm and
  its stand worn smooth. Nobody is named: Seven is the Undercroft's.
- **Hilde is named on console 3 and the Vats are named too** (`mentions`: `Vats` is `Absent`, the lower decks come later).
  The goal chain stays linear: the hatch is the way down.
- **Level 8's upgrade pair stays open.** Every class has two skills with one upgrade each; a third tier needs new skills, which is
  a battle-system job, not a small change. Left as a call.
- **Fights.** `FIGHTS` is 34 long: `drones_west` and `drones_east` (two security drones each, 52 hp, weak to water, a stun bolt that
  shows a turn ahead) and the `sentry` (250 hp, defence 3, weak to water, LOCK-ON BEAM and SWEEP FIRE). Balance report (sensible
  play): the Mage wins the sentry at level 10 with 74 hp left and one potion; the Fighter and Rogue with about 95. Skipping the
  walkway's fights, the Mage still wins coming in at two thirds health with two potions. New ring backdrop (`battle_ring.png`).

## How it's built

- `tools/art/ring.py` (never `build.py ring`, which would call PixelLab): the window's dome strip and the whole-dome flash, both made
  from the real maps' ground and objects reduced and snapped to the palette; the hatch (shut and open), the fallen drone, and
  the corridor's open door. `tools/art/levels.py`: `ring()` (56 by 18 tiles, `ring_wall` tiles, a window of `ring_top` cells with
  the dome drawn over them; `scenes.IN_WATER` lists `dome_view` so it may stand on blocked cells), the corridor's new exit
  `ring_door` and its door overlay. `tools/art/backdrops.py`: `ring()`.
- `src/story.rs`: the goal chain, `arrive("ring")`, `ring()` looks, `console_alarm`, the won lines, `present`
  (`sealed_door_open`, `sentry_down`, `hatch_open`), `foes` (sentry only after the alarm), `road_closed("ring_door")`, `lost` (the ring is
  kept). `src/battle/rules.rs`: the three fights, `DRONE` and `SENTRY` moves. `src/battle.rs`: ring backdrop, a bigger sentry, and a
  test that only the battle plugin sets `Mode::Battle` (fights could not start from play after a second set re-entered Battle).
- `src/runner/ch10.rs`: the script from `corridor-end`, checkpoints `ring`, `window`, `drones-west`, `consoles`, `alarm`,
  `sentry-down`, `ring-end`.
- Smoke states: the open door, the arrival, the window (with taps mid-talk), a drone fight, a console, the alarm, the sentry fight, the
  fallen sentry, the hatch, the end.

## Checks

All earlier checks still run. New: the goal chain through the ring (a player who only reads it ends at the hatch), `ring_door` shut
before the squares and open both ways after, `sentry_down` only after the win and kept through a reload, the sentry only after
the alarm, `hatch_open` only after the look, `sealed_door_open` from `ch9_done`, a save at every ring checkpoint loads back there,
every fight winnable by every class (sensibly and as the playtest plays), the sentry punishes button-mashing.

## Open calls

- **Level 8's upgrade pair is still not given** (carried over): lean, a battle-system pass.
- **The window is the whole lie in one cut-in, then a short look** (lean: keep; the dome strip under the glass is always on show).
- **Drones are easy trash fights** (lean: keep; the sentry is the test).
- **The ring is a straight walkway, not a curve** (lean: keep, the map is a strip of it).
- **The Vats and Hilde's hold are named before they exist** (lean: keep; `Absent` until the Undercroft's chapters).

## After Henry's play (2026-12-16)

- The dome was stitched from separate maps and the seams showed. It is now the burnt town's own map with one valley drawn on round it, ash
  fading into green (`ring.py` `land()`).
- The window, the telescope and the consoles missed taps: see "Taps, everywhere" in [chapter 12](chapter-12.md). The telescope now shows
  the dome as the window does, whatever its OUT OF ORDER card says.
