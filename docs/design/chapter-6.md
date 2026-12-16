# Chapter 6: The Wyrmwood

The first chapter of Act 2 ([brief §5](brief.md#5-story-by-act), area 6 in [§8](brief.md#8-world-map-and-areas)). Dad has
asked you to go past the Wyrmwood and not to tell Mum. You take the south road out of town, with Pip, into the forbidden
forest: a trail through bog and rot, wisps, rot wolves and a thorn beast, a tree with a letter cut in it, two rings of
mushrooms to rest in, and at the end of the trail a ring of standing stones with the Thorn Warden in it. Beyond the
stones the trail runs into a tangle of roots; a teal light blinks far off. It is getting dark, so you go home. About 20
minutes. The Iron Door is the next area ([brief §8](brief.md#8-world-map-and-areas), area 7); this chapter ends where its
road will start.

![The Wyrmwood](../images/wyrmwood-map.png)

## The walk through

| Step | Where | What the player does | Goal line |
|---|---|---|---|
| 1 | Home | Dad's last words (from the end of Act 1): "Go past the Wyrmwood." He says again: the road south, past the pond; stay on the trail | Take the south road to the Wyrmwood (past the pond) |
| 2 | Hearthvale, the south road | A road runs south between the pond and the training yard. A sign at its start (`warning_sign`): THE WYRMWOOD. DON'T. Underlined twice in different hands, and "Really, don't." The road was shut before (walking to it said so); it is open now | (same) |
| 3 | The Wyrmwood, the edge | The road gives out at the first trunk and a trail picks up. The light is wrong. Pip: "Stay on the trail." The sign (`signpost`): TURN BACK, WE MEAN IT, Sorry; it points back at the town, nailed up by someone already in the wood | Follow the trail through the Wyrmwood to its end |
| 4 | The trail, first leg | **Wisps** (`wisps_edge`): they drift in the same loop every time (Pip counts it). The tree at the second bend (`carved_tree`): a B cut deep and square, the bark grown thick round it, at the height of Dad's shoulder | (same) |
| 5 | The trail, west bend | **Rot wolves** (`wolves_trail`). **A mushroom ring** (`mushroom_ring`): rest | (same) |
| 6 | The south and east trail | **A thorn beast** in the hollow between the trail's two southern legs (`thorns_hollow`); **wolves and a wisp** by the bog in the south (`wolves_bog`). **The second mushroom ring** (`mushroom_ring_east`), beside the last bend before the circle: rest | (same) |
| 7 | The stone circle | Six standing stones that hum like Farmer Dunn's barn, spaced as if by a ruler; the **Thorn Warden** in the middle (`warden`, `stone_circle`). When it falls it crumples into a heap of dry thorns and the moss takes it down; the stones stop humming and moss grows on every side of them (Pip: the sun sets in the north, he's choosing not to think about it) | More of the story is on its way |
| 8 | The tangle | The trail ends where the wood closes up: two huge trees grown shoulder to shoulder, roots thick as a leg. A teal light, far off, goes out, comes back, goes out again. Pip: not a wisp, "they don't keep time" | (same) |
| 9 | Home | Pip: it's getting dark, home, rest, then think. Back through the south road: Gorrin ("Moss on your boots... did anything blink?"), Dad ("Back in one piece... Keep going. Not a word to your mother") | (same) |

Oddities this chapter adds: the sign nailed up by someone already in the wood; wisps that loop the same loop; the B cut
in a tree far older than you, at Dad's shoulder height (he says he has never been); moss on every side of the stones;
the stones hum like the barn; the wolves leave no paw prints and come in matching pairs; a teal light that keeps time,
far off beyond the tangle; Gorrin, who knows where you have been and asks again what blinked.

## The maps

- **Hearthvale** (changed): a south road, vertical, two vertices wide, between the pond and the training yard (columns
  17-18, from the street to the bottom edge); door `south`; a `warning_sign` beside it. The map's trees and ground
  were laid out again with the new road (the map file changed; saves are unaffected: positions are in pixels).
- **The Wyrmwood** (`wyrmwood`, 60x40, `tools/art/levels.py` `wyrmwood()`): the trail comes in at the north edge (door
  `south`, the same name as the town's) and winds south and east, in legs of two vertices, to the stone circle's
  clearing (the trail's end, `CIRCLE`). Bog (still, violet, blocks walking) in three ellipses, rot (walkable, purple)
  in four; dead red trees, leafy wyrm trees and eyes in the bushes fill the rest (`_woods`, thickening to the edges).
  Two mushroom rings, the circle's six stones, and at its east side the tangle (two wyrm trees and roots, which block).

## Foes you can see

| Fight | Foes | Where | XP | Gold |
|---|---|---|---|---|
| `wisps_edge` | 2 wisps | the first leg | 34 | 12 |
| `wolves_trail` | 2 rot wolves | by the west bend | 40 | 14 |
| `thorns_hollow` | a thorn beast | the hollow | 44 | 16 |
| `wolves_bog` | 2 rot wolves and a wisp | by the south bog | 46 | 16 |
| `warden` | the Thorn Warden (does not wander) | the stone circle | 90 | 60 |

- **Wisp**: 34 health, weak to water. Zaps for 10, flickers out of reach (halves hits), glows brighter (its tell),
  then FLASH: 11 on everyone.
- **Rot wolf**: 46 health, weak to lightning. Bites for 12, circles (halves hits), crouches, POUNCE for 18 on one.
- **Thorn beast**: 130 health, defence 2, weak to water. Gores for 17, rattles its thorns (its tell), THORN VOLLEY 14
  on everyone, gores, curls up.
- **Thorn Warden**: 270 health, defence 3, weak to water, drawn at 2.5x. Lashes for 12, roots itself (guard), lashes, its
  roots sink into the moss (the tell), REGROW: heals 24 (staggering it while the roots sink stops it, as with the golem),
  lashes, thorns bristle, THORN STORM: 11 on everyone, lashes, rears up, ROOT CRUSH: 22 on one.

XP: Act 1 ends at about 700 (level 7, 710 is level 8). The first wisps take you to level 8; the Warden is fought at level 8
(about 864) and leaves you at about 954, just past level 9 (890). Level 10 (1090) is for the next area. Balance
(`FIGHT_LOG=1 cargo test balance_report -- --ignored`, played sensibly from full health at the level a player arrives):
the Warden takes 10-13 turns and leaves Fighter 74, Rogue 76, Mage 33 of ~118; from two thirds health with two potions,
and with no trail fights at all (level 7), every class wins it (`the_wyrmwood_is_winnable`). Four fights in a row without a rest
leave a party too hurt for the next one, so the rings matter: the script rests at both. Mashing Attack on the Warden loses or
costs more than half your health (`bosses_punish_button_mashing`).

The Warden first had a call for a wisp (`Move::Summon`); with it the Mage lost from two thirds health. The summon code
is gone again; wisps stay in their own fights.

## How it's built

- `tools/art/levels.py` `wyrmwood()` and the south road in `hearthvale()`; `python3 tools/art/maps.py wyrmwood hearthvale`
  writes both maps (JSON, ground, `docs/images/*-map.png`) and runs the layout checks (trail walkable, nobody on a
  road, everything reachable, trees thicker towards the edges). Every sprite was already drawn (2026-12-12): trees, bog
  and rot tilesets, wisp, rot wolf, thorn beast, standing stones, mushrooms, roots. No PixelLab credit was spent.
- `tools/art/backdrops.py wyrm`: `battle_wyrm.png`, the fight backdrop (rows of dead and leafy trees across the top, a
  rot patch and stones behind the foes).
- `src/battle/rules.rs`: wisp, rot wolf, thorn beast and the Warden, five fights, rewards, openings, three tests;
  `src/battle.rs`: sprite heights and the backdrop.
- `src/story.rs`: the goal line (two states after Act 1's end), the south road's closed lines, the arrival, the look
  texts, each fight's win lines, the Warden's win (sets `ch6_done`), Dad's and Gorrin's new lines.
- `src/runner/ch6.rs`: the script (a new area adds one file and one line, see [`story-runner.md`](story-runner.md)). Seven
  smoke states: the south road, the Wyrmwood, wisps, a mushroom ring, the Warden's fight, the circle after it, the tangle.

## Checks

Everything chapters 1 to 5 check still runs. New this chapter: the script walks the south road shut (before Act 2, in
chapter 5's script), the sign, each fight with rests, both rings, the Warden's end and the road home; goal lines
for both new states; `the_wyrmwood_is_winnable`, `staggering_the_warden_stops_its_regrowth`; the Warden in
`bosses_punish_button_mashing`; every new line is in the `MOVES` table where it says something moves or shines.

## Open calls

- **Level 8's upgrade.** Level 8 arrives with the first wisps and nothing comes with it but stats. Each class has two
  upgrades, both learned by level 6; a third pair (or another kind of choice) is a battle-system job and was left out
  of this chapter (it would change shared code: `Upgrade`, the skills, `Skill`'s tests).
- **The trail's end is a tangle**, not a door: the next area has to open it (the Warden's thorns have grown shut, or the
  trees part) and bring the road on east. The far teal light is the Iron Door's lights: nothing on the map is there yet.
- **The B in the tree** says an earlier Bram has been here (iteration 37 or before); Dad says he has never been. It is
  the Act 3 payoff ("some Bram is in every one"); an early hint, not a contradiction.
- **Two mushroom rings** make the trail forgiving: four fights in a row would leave the party too hurt for the Warden (the story runner lost there before the second ring was added).
- **The Warden has no remains**: it crumples to thorns and the moss takes it. No new sprite was drawn for a pile.
