# Chapter 4: Millrun River

The last stretch of the valley before the Old Mine ([brief §5](brief.md#5-story-by-act), area 4 in
[§8](brief.md#8-world-map-and-areas)). Mum needs flour for the feast and has a letter for someone who isn't there.
You and Pip go east through the woods to the Millrun, find the river stopped dead, clear crabs and eels off the
miller's bank and shift Old Snapper off the bridge. Then you walk home east, and come into Hearthvale from the
west. You reach level 6 and learn your other upgrade. About 20–30 minutes.

![Millrun River as the game draws it](../images/river-map.png)

## The walk through

| Step | Where | What the player does | Goal line |
|---|---|---|---|
| 1 | The inn (end of chapter 3) | Mum: no flour has come from the mill this week, and a letter has come for "Tamsin Reed, at the mill". There's no Tamsin. The west road's bridge is out, so go round through the woods | Take the letter to the mill (east, past Rook's camp) |
| 2 | Town, the Fields, the woods | The west road is still closed ("the bridge is out again"); Pip says to go round. The woods' path east to the Millrun opens | (the same) |
| 3 | Millrun River | The river is perfectly still. Old Snapper, a crab the size of a boar, sits on the bridge | (the same) |
| 4 | The mill | Oswin, the miller: three days ago the river stopped, mid-flow, and the wheel with it. He has lived alone forty years; no Tamsin. He pockets the letter. Snapper's brood are all over his bank | Clear the crabs off Oswin's bank (0 of 3) |
| 5 | The west bank | Three fights: crabs by the river, eels in the reeds north of the mill, a crab and an eel by the shallows. The third takes you to level 6: you learn your other upgrade, and so does Pip | Clear the crabs off Oswin's bank (n of 3) |
| 6 | The bridge | **Boss:** Old Snapper, who clacks for young crabs, shuts its shell and raises its great claw for a CRUSH of 20 on one of you. When it goes down the river starts flowing again, all at once, like a tap | Tell Oswin the bridge is clear (the mill) |
| 7 | The mill | Oswin opened the letter: "Happy sixteenth, Tamsin. Your naming day. Love, Dad." He's nobody's dad. Two sacks of flour. The road over the bridge runs east, to Hearthvale. Pip: we've walked east all day | Take the flour to Mum (the inn) |
| 8 | East bank, east road | Eels by the pond (optional). The road east comes out at Hearthvale's west gate. Pip: "East, east, east, and home from the west. It's a big valley. It probably curves." | (the same) |
| 9 | The inn | Mum: two sacks, 40 gold and dinner. "Tamsin Reed. I nearly said I knew her." End of the chapter | Chapter 5, the Old Mine, is on its way |

Old Snapper can be fought before the bank is clear (a player who goes straight for the bridge at level 5 can win
it); the goal line only sends you there after. The town's west road opens once Snapper is beaten: the valley's
roads now run in a ring (town, Fields, woods, river, town).

Oddities this chapter adds to Act 1's list: the river that stopped mid-flow and starts again the moment Snapper
falls, like a tap; the letter to Tamsin, a daughter at her naming day, sixteen, that nobody remembers; pencil
height marks up the mill wall with a T by them, the top one your height; a small bed in the mill, made up, never
slept in; flour sacks all stamped 38; flour from a hopper with no grain in it; the wheel that turns the river, not
the other way round; the bridge's planks numbered 1 to 40, number 38 newer than the rest; the rowboat's painted
knot; reeds that sway together with no wind; and walking east all day to come home from the west.

## The map

Millrun River is 60×36 tiles (960×576 px), grass, laid out by the same rules as the town, the Fields and the woods:

- **The path** comes in at the west edge from the woods (on the woods' row) and runs east to the bridge.
- **The Millrun** runs north to south across the whole map. **The mill** stands on the west bank by the bridge, its
  walls on the bank and its wheel in the river; its door has its own short path down to the road.
- **The bridge** spans the river, one cell deep, so nobody slips past Old Snapper sitting on it.
- **The road** runs on east from the bridge to the east edge, on the town street's row: it leads to Hearthvale's
  west gate (`west` on both maps).
- **The shallows** spread west from the river south of the mill; **the pond** on the east bank has a jetty on a
  path from the road, and a rowboat.
- Trees at the edges, reeds along the banks, lily pads on the water, a few flowers.

**The mill** inside (`mill`, 14×10): flagstones, stone walls, the millstones, sacks, a table, a small bed (rest) and
the height marks on the back wall. Oswin stands by the stones.

## Level 6: the other upgrade

Level 6 (410 XP) comes with the third bank fight. You learn your class's other upgrade, so from then on both your
skills are upgraded ("Bash+", "Cleave+"); Pip learns Pip's other one too. The fight's help lists an upgraded skill
by its upgrade's line instead of the plain one, so it stays the same length.

The brief asks for a choice between two upgrades every second level. There are only two per class so far, so level
6 has nothing left to choose; a third pair (or another kind of choice) is for when there are more levels to give.

## Foes you can see

As in the Fields and the woods: no random fights, foes wander their spot, walking into one or tapping it starts its
fight, beaten foes stay beaten. Old Snapper doesn't wander: it sits on the bridge.

| Fight | Foes | Where | XP | Gold |
|---|---|---|---|---|
| `crabs_bank` | 2 river crabs | the west bank, south of the road | 32 | 10 |
| `eels_reeds` | 2 eels | the reeds north of the mill | 32 | 10 |
| `crabs_shallows` | a crab and an eel | by the shallows, south-west | 34 | 12 |
| `snapper` | Old Snapper (it calls young crabs) | on the bridge | 75 | 40 |
| `eels_pond` | 2 eels (optional) | by the pond on the east bank | 34 | 12 |

- **River crab**: 26 health, **defence 3**, no weakness. Pinches for 8, hides in its shell (halves hits), pinches.
  Small hits barely scratch it: Bash, Spark and Exposed hits do; Twin cut's two small strikes less so.
- **Eel**: 24 health, no defence, weak to lightning. Bites for 7, coils up (its tell), then CONSTRICT for 15 on one
  of you. Guard it, or stagger it while it coils.
- **Old Snapper**: 150 health, defence 3. Pinches for 11, clacks for its brood (a young crab: 14 health, defence 2,
  nips for 5; one at a time), shuts its shell (halves hits: don't waste a big skill on it), raises its great claw,
  then CRUSH: 20 on one of you. Guard the one it aims at, or stagger it while the claw is up. Its young crabs fight on
  when it falls.

XP: chapter 3 ends at 317 (level 5). The three bank fights take you to 415, level 6, before the bridge; Snapper takes
you to about 490, the eels by the pond past 520. Old Snapper must be winnable at level 6 from two thirds health
with two potions, played sensibly or the way the playtest plays, and at level 5 from full health with only one
upgrade, for a player who goes straight for the bridge (`the_river_is_winnable`).

## How it's built

- `tools/art/levels.py` `river()` and `mill()`: the maps, with the town's checks; `tools/art/maps.py` exports them.
  The woods' east exit and the river's west exit share the door `river`; the river's east exit and the town's west
  road share `west`. The bridge and the lily pads are flat (drawn into the ground); the bridge's deck is walkable
  over the water (`decks`).
- `src/story.rs`: chapter 4's lines, the bank count, the goal line, Oswin, the river's and the mill's things, the
  loop's lines on coming into town through the west gate (`arrive` now knows the door).
- `src/battle/rules.rs`: crabs, eels, Old Snapper and its young crabs; a hero's upgrades are a list now
  (`Fighter::up`, `Story::upgrades`, `Story::pip_upgrades`).
- Art (about $0.05 of PixelLab credit): Oswin (character, 8 directions) and Old Snapper (pixen, 48×40, the second
  of two seeds), in `art/pixellab/river`; the millstones are drawn in code (`tools/art/build.py` `millstone`: PixelLab
  ran them off the canvas twice); the fight backdrop `battle_river.png` (`tools/art/backdrops.py`): the far bank, the
  river with the mill on it, reeds. The mill, bridge, jetty, rowboat, reeds, lily pads, crab and eel were already
  drawn (2026-12-12).

![Inside the mill](../images/mill-map.png)

![The river fight backdrop](../images/battle-river.png)

## Checks

Everything chapters 1 to 3 check still runs over every map and fight. New this chapter:

| Check | Where | Catches |
|---|---|---|
| Lily pads and boats sit on the water all round, not half on the bank | `tools/art/scenes.py` (every map and mock) | floating things on grass |
| Every class wins every river fight at the level it will have, playing sensibly and like the playtest; Snapper also at level 6 hurt, and at level 5 with one upgrade straight from chapter 3; mashing Attack on Snapper loses or costs real health; its young crabs fight on when it falls | `cargo test` (`the_river_is_winnable`, `bosses_punish_button_mashing`, `helpers_fight_on_when_their_boss_falls`) | balance |
| Pip has both upgrades by level 6, and every upgrade still changes its skill | `cargo test` (`every_upgrade_does_something`) | a level with nothing in it |
| The goal line never strands you, through chapter 4, and every line of it fits the box | `cargo test` | soft locks, clipped text |
| Every road between maps leads back, landing off the exit, now with the ring of roads | `cargo test` | door loops |
| Chapter 4 can be played through by tapping, upright and sideways (`FROM=river` starts in the inn with the letter) | `node tools/playtest.cjs` | soft locks, lost fights |
