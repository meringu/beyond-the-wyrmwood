# Chapter 13: The Archive

Area 13 in [brief §8](brief.md#8-world-map-and-areas). About 8 minutes: three logs, two optional fights, two optional logs and the area's
boss. It starts at the lift in row nine and ends at the lift to the surface, with Dad's log in Mum's apron pocket.

![The Archive](../images/archive-map.png)

## The walk through

| Step | Where | What the player does |
|---|---|---|
| 1 | Row nine | Take the lift (`archive_lift`, open once Mum is free and has been talked to) |
| 2 | The west end | Seven says what the cubes are: one day each, in one of the towns. Vess is in sight at the far end and does nothing |
| 3 | `log_1`, Hearthvale 1 | The first Bram takes one step into the forest. Choose a perk; Pip gets the other |
| 4 | `log_2`, Hearthvale 19 | He gets to the middle of the Wyrmwood and cuts the B you saw in the dead tree |
| 5 | `log_3`, Hearthvale 37 | He reaches the grey door, can't open it, and says to send the child next time. After the third log (in any order) you learn **Rewrite** |
| 6 | Crates (optional) | `log_4`: Elder Nine gets away with a calf. `log_5`: you and Pip, racing to the sign, sixteen towns ago |
| 7 | The lift | Captain Vess says why they burn the towns, then fights |
| 8 | Dad's shelf | The gold log. Dad speaks to whoever is watching, and to Mum (a full-screen picture) |
| 9 | The lift | Vess's badge opens it. The end for now |

Seven shares soup (a full rest) at any point.

## What is new in fights

- **Perks**: *Quick Start* (2 more Focus at the start) or *Tough Skin* (1 less damage from every hit). This is the level 8 choice that was open since chapter 6.
- **Rewrite**: a button once learnt. Your turn only, once a fight, free: the foe you aim at loses the move it is showing.
- **Captain Vess**: 310 health, defence 2, weak to Shock. ROD UP announces ROD DOWN, and PURGE announces PURGE on both of you, so both can be guarded, staggered or rewritten.

## Decisions

- **Vess isn't cruel.** He is polite, lets you read, and means what he says. Beaten, he leaves his badge and walks off between the shelves.
- **The five logs matter later**: a player who has played them all has the case for the hidden ending.
- **Dad's log is Dad's only new speech since he died**, so it is short and plain, and it has a joke in it.
- **No PixelLab.** The sentries, shelves and Vess were drawn in batch 6; `tools/art/archive.py` draws Dad's shelf and the picture of him.

## How it's built

- `tools/art/levels.py` `archive()` (44 by 24 tiles, dark; every lit shelf is a light).
- `src/story.rs`: `archive`, `perk_choice`, `logs_played`, `vess`. `src/battle/rules.rs`: `Perk`, `Action::Rewrite`, `sentries_west`, `sentries_east`, `vess`.
- `src/runner/ch13.rs`. A fight that starts in the middle of a talk now makes its own checkpoint, `before-<fight>`.
