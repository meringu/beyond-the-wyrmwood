# Chapter 8: Hearthvale Burning

Area 8 in [brief §8](brief.md#8-world-map-and-areas), the third chapter of Act 2 ([brief §5](brief.md#5-story-by-act)).
You and Pip run home through the Wyrmwood in the dark, the sky ahead the wrong colour. Hearthvale is on fire at first
light: the same street, burnt. Nobody is left but Dad, lying against what was home. He gives his last words (Hilde taken
alive "for reset", Captain Vess, the grey door) and dies. About 4 minutes. No fights. It ends on "More of the story is
on its way"; going back through the iron door is the next chapter.

![Hearthvale Burning](../images/burning-map.png)

## The walk through

| Step | Where | What the player does | Goal line |
|---|---|---|---|
| 1 | The Iron Door | The Curators are gone and Pip says get back before them; the trail is open both ways | Hurry home through the Wyrmwood (the south trail) |
| 2 | The Wyrmwood, coming back | Arriving from the east: the sky to the south is orange underneath. Pip: "That isn't the sun. The sun goes down in the north. That's south. That's us." | the same |
| 3 | The south road, into the burnt town | First light, the street on fire, a drone over the square, nobody about. Pip: "They said first light. We ran all night, and it's first light." | Find Dad (the west end of the street) |
| 4 | The street | Things to look at (below). The three roads out are walls of smoke and flame | the same |
| 5 | Dad (`bram_last`) | His last words (one choice, "Where did they take her?" or "Stay with me, Dad", the same ending), then he is gone. He stays where he lies, and a second talk only stays with him | More of the story is on its way |

## What the purge took out of the game (the continuity call)

The map reuses area 1's layout, so everyone and everything in Hearthvale is accounted for. `Story::purged` (the flag
`ch7_done`, the Curators' scene at the door) turns Hearthvale's roads and doors into the burnt town's:
`Story::destination("hearthvale")` is `"burning"`, in `interact.rs`, the runner and a loaded save. The old town does not
come back (nothing in Act 3 returns to it).

| Of Hearthvale | After the purge |
|---|---|
| The town map, home, the inn and its cellar, Pip's house, the smithy, Wenna's lodge | Gone from the story (`Story::lost`); the burnt town shows them as ruins with no doors. A save made in any of them wakes in the burnt street (`Story::settle`, in `save.rs`) |
| The Mayor's hall | Whole, the one undamaged building (art-direction: "a clue on purpose, since Gorrin is a Curator"); its door is open; Gorrin is gone; his desk: the book's margin reads SUBJECT CROSSED THE WYRMWOOD. ITERATION 38 COMPROMISED, then PURGE: 64 |
| Dad | Lying against the wall of the ruined home (`bram_last`, the standing picture turned on its side, built by `build.py burnt`) |
| Mum | Taken alive, "for reset" (Dad); the inn is on fire, empty |
| Pip | Walks with you, as ever |
| The guards, Gorrin, Harl, Dunn, Wenna | Not on any map you can reach (`present` false); Dad says the guards took their faces off like hats (Captain Vess named, first mention) |
| The cow, the hay, the flower beds | Gone (empty paddock, bare ground) |
| The Fields, Boarback Woods, the Millrun and the mine | Out of the game: the east, west and north roads are shut with their own lines ("a wall of smoke", "no road to the Millrun any more", "the whole hillside is on fire"); their people are not heard of again |
| The way back | The south trail to the Wyrmwood is open both ways (`south`); the Wyrmwood joins the Iron Door as before |
| Blacking out | You wake in the burnt street with Pip, not at a home that is gone |

## How it's built

- `tools/art/levels.py`: `hearthvale(burnt=True)` (the town's layout with burnt sprites and ground, `_burning`). Both
  cottages are the ruined cottage, the inn and smithy are burnt, fire stands on the roofs, a purge drone hangs over the
  square. The hall is the only door besides the four roads. `tools/art/build.py burnt` also makes the burnt trees,
  gate, wharf and jetty and Dad lying; `scenes.py` accepts the burnt water at the wharf's end; the mock's jetty is now
  the burnt jetty (the flag in the art direction).
- `src/story.rs`: the goal lines, `destination`, `lost`, `settle`, `home_map`, the arrivals (the sky over the Wyrmwood,
  the burnt town, the hall), the shut roads, `bram_last`, the burnt town's looks, the hall's desk.
- `src/runner/ch8.rs`: the script and two tests (Dad's other answer ends the same; the home map). The runner follows
  `Story::destination` for every door; a map the purge took out of the story is not "unreachable".
- Smoke states: the smoke over the trees, the arrival, the hall front, Dad (his talk), the hall's desk, the street afterwards.
- No PixelLab credit spent: every sprite was drawn earlier or is a palette swap.

## Checks

All earlier checks still run. New: the old town, home, the inn, Pip's house, the smithy, the lodge, Wenna, Hilde,
the guards, Gorrin, Harl and Dunn are gone (`present` false, `lost` true); the three shut roads each say why; the hall is
whole, enterable, Gorrin gone, and both ways; both answers to Dad end with `ch8_done`; Dad is still there after a
reload and a second talk; every road into town arrives on open ground in the burnt town too (`map.rs`); a save from
the old town after the purge wakes in the burnt one (`save.rs`); the Curator rows of the speaker tables (the
`whoever_speaks_is_there` test now reaches chapter 7's scenes).

## Open calls

- **The Fields, woods, river and mine are gone with the town** (no Rook, Oswin, Cobb, Dunn, Hollis in Act 3): a
  purge takes "nothing left standing, nothing kept". Lean: keep.
- **Dad lies in a rotated standing picture**; a real lying pose waits for the walk cycles.
- **No fight in this area**; the straggler fight is on the return to the door (next chapter).
- **Hearthvale's rooms are not kept** (home, inn, cellar, Pip's house, smithy, lodge): a visit would need burnt
  interiors. Lean: keep gone.
- **Vess is named by Dad before anyone has met him** (Act 3's boss). Lean: keep.
