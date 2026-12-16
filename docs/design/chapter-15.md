# Chapter 15: The Spire, and the endings

Area 15 in [brief §8](brief.md#8-world-map-and-areas), and the end of the game. About 8 minutes, plus the credits.

![The Spire](../images/spire-map.png)

| Step | Where | What the player does |
|---|---|---|
| 1 | The door | One long white hall; the Director at the far end, the only dark thing in it |
| 2 | The hall | Today's schedule says you say yes. A glass case holds human boots, left as spares by an open door (the hidden ending needs them). Two optional fights |
| 3 | The Director | Says why the towns were burned, and offers you Hearthvale back |
| 4 | No | The fight |
| 5 | The step | Beaten, the Director asks what happens now: you choose the ending |

## The Director

400 health, defence 3, weak to Shock, in three pages (`Fight::turn_page`, at two thirds and one third health). First it reads its moves from
the schedule. Then it writes as it goes, and can UNDO damage. Then the page is blank, and it only wants you to STAY.

## The endings

| Ending | How | Picture |
|---|---|---|
| **The dome opens** | "Open the dome." | Everyone walking out over the frost, another Dad with them |
| **Home** | "Take us home.", before the fight or after it | The kitchen on the first morning; the credits roll over the title screen, iteration 39 |
| **They went that way** (hidden) | "They never died out. Look.": offered once all five logs, the stones and the boots have been found | People and Curators walking on, the way the arrow points |

Each ends with the credits (`src/credits.rs`), which count the endings seen and hint at the rest, then the title. The save stays in the hall, so
Continue lets you choose again, or walk back for what you missed.

## Decisions

- **Continue after an ending goes back to the Director**, not to a finished game.
- **The hidden ending is an argument, not an item**: the first humans were never lost, they left, and the Director has had that answer thirty-eight times.
- **Vess comes back once**, in the hidden ending, as the first Curator to walk on.
- **The credits** (Henry 2026-12-16): a game by Henry, based on a story by Alex, music by Logan, first names only; then PixelLab for the pictures and Bevy.
- No PixelLab used: the Director, pillars, boots, schedule and endings are drawn by `tools/art/surface.py`.

Built in `levels.py` `spire()`, `story.rs` (`director`, `decide`, `open_dome`, `go_home`, `make_the_case`), `src/runner/ch15.rs` (and the test `the_other_endings`).
