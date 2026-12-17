# Chapter 7: The Iron Door

Area 7 in [brief §8](brief.md#8-world-map-and-areas), the second chapter of Act 2 ([brief §5](brief.md#5-story-by-act)).
With the Thorn Warden down, the thorns that shut the trail east of the stone circle go grey and open. The trail runs
on into a night clearing with a grey door set into a cliff, lights blinking teal. You look at it; it grinds open; you
and Pip hide in a bush and hear three Curators say Hearthvale is "compromised" and will be purged, by fire, at first
light. About 5 minutes. No fights. It ends with the door shut and the goal "Hurry home through the Wyrmwood (the south trail)";
Hearthvale burning is the next area ([chapter 8](chapter-8.md)).

![The Iron Door](../images/irondoor-map.png)

## The walk through

| Step | Where | What the player does | Goal line |
|---|---|---|---|
| 1 | The stone circle | The Warden's win lines: the thorns across the trail have gone grey (Pip: that's the way on; we could go home and think first). The `tangle` thing says the same; before the Warden falls the trail's end is shut (`tangle` road: "Not through that") | Follow the trail on, east past the stones |
| 2 | The Iron Door, arrival | Teal light in a dark clearing; a grey door, taller than the mill, no handle, no hinges, lights going out and coming back. Pip: it's the light from the tangle; "a door in a hill at the end of a forest that says DON'T" | Look at the grey door in the cliff |
| 3 | The door (`iron_door`) | It hums like the stones. Something clunks inside; the lights go quick; the door begins to grind. Pip: "The bush. Now." (the bush before this just says you don't need it yet) | Hide in the bush |
| 4 | The bush (`hiding_bush`) | You crouch (`Step::Place`: the hero's feet go to `HIDE_AT`, south-east of the bush, and Pip's to `PIP_HIDES_AT` beside it, so the bush is between them and the Curators; the second tap places them again if you wandered off); the door grinds open and three Curators step out (the Curator and two Curator Guards appear on the map). Pip: stay down and quiet | Stay down and listen (the bush) |
| 5 | The bush again | The Curator: "Iteration thirty-eight is compromised. Proceed with purging." The Guard: "The count was sixty-four." "Sixty-four is not sixty-four." "At first light, by the south road. Nothing left standing. Nothing kept. Fire is quickest, and the smoke stays in the dome." They march past the bush towards the Wyrmwood and the town; the door shuts and its lights return to their slow blink. Pip: get back before them | More of the story is on its way |

Oddities this chapter adds: a door in a hill with no handle; lights that keep time; the "thirty-eighth" (the B in the
tree on the trail was an earlier one); "sixty-four is not sixty-four" (Gorrin's count); the smoke "stays in the dome".

## The map

**The Iron Door** (`irondoor`, 40x28, `tools/art/levels.py` `irondoor()`): the trail comes in at the west edge (door
`tangle`, the same name on the Wyrmwood's east edge) and runs east, then north to the door in the cliff. The north edge
is the cliff (`hill`, solid). Night is the dark sheet (as in the mine): clear round the door's lights and six glowing
mushrooms along the trail and beside the bush, dim beyond. The Curators (`curator`, `guard_1`, `guard_2`) are people on
the map, present only from `curators_out` until `ch7_done`; `Level.staged` keeps them out of the "off the road" layout
check (they stand on the trail in front of the door on purpose).

The Wyrmwood changed: the tangle (two wyrm trees and roots) is gone; the trail runs on east to the map edge between two
knots of thorns, with the door `tangle`. `tangle` is a closed road until the Warden is beaten (`ch6_done`).

## How it's built

- Flags: `door_seen` (arrival), `door_watched` (looked at the door), `curators_out`, `ch7_done`.
- `src/story.rs`: the goal line (four states after `ch6_done`), the arrival, the road `tangle`, the look texts, the
  Curators' people (`present`, `talk`), the two Warden-win lines changed, the new `MOVES` entries.
- `src/map.rs` test: a dark map needs a lantern or the iron door as its light.
- `src/runner/ch7.rs`: the script (the tangle open, arrival, a reload, the bush before and after the door, the Curators
  out and a reload that finds them still there, the scene, the door after, the road both ways). Smoke states: the
  tangle (now open), the clearing, the door, the bush, the Curators out, the door afterwards.
- Every sprite was already drawn (2026-12-12): the door, the bush and the Curators and guards, 8 directions. No
  PixelLab credit was spent.

## Checks

All earlier checks still run. New: both sides of `curators_out` (`present` before, during, after), the road both ways
and a save round trip on the new map, goal lines for all four new states (`the_goal_line_never_strands_you`), every
speaker (`Curator`, `Curator Guard`) is on the map when they speak.

## Open calls

- **No fighting in this area.** The Curators are only seen; the straggler fight comes when you return to the door.
  Level 8's upgrade is still open (chapter 6's call).
- **The Curators vanish** when they leave (one Recast); no walk cycles exist yet to march them off the map.
- **The night is the mine's dark sheet.** The clearing is dim round the edges, clear round the lights; a real dusk
  tint would need a second kind of sheet.
- **The scene is two taps** (the door opens and they step out; then they speak) so a reload mid-scene keeps them.
