# Chapter 3: Boarback Woods

Boar hunting ([brief §5](brief.md#5-story-by-act), area 3 in [§8](brief.md#8-world-map-and-areas)). Mum needs ten boar
rumps for the Harvest Feast. You and Pip go into the woods past the Fields, meet Rook the hunter, hunt the boars
you can see among the trees and take on the Boar Chief in its den. Pip keeps score. You reach level 4 and choose
your first skill upgrade. About 20–30 minutes.

![Boarback Woods as the game draws it](../images/woods-map.png)

## The walk through

| Step | Where | What the player does | Goal line |
|---|---|---|---|
| 1 | The inn (end of chapter 2) | Mum: the Harvest Feast needs **ten boar rumps** and Rook, the hunter in Boarback Woods, owes her a favour | Find Rook's camp in Boarback Woods (east of the Fields) |
| 2 | The Fields | The road east now opens | (the same) |
| 3 | Boarback Woods | A path winds east through the trees; boars root about in the clearings. Pip: "First to five rumps wins" | (the same) |
| 4 | Rook's camp | Rook: boars are easy, *if* you guard when one paws the ground. Ten a season come out of these woods, every season. Same ten, she'd swear. Each boar you beat gives a rump | Hunt boars for rumps (0 of 10) |
| 5 | The woods | Four herds of two boars, wandering their clearings. Each boar beaten is a rump; Pip claims half of them, loudly | Hunt boars for rumps (n of 10) |
| 6 | The den (north-east) | Once you have eight, the last two are the Boar Chief's. **Boss:** the Boar Chief, who snorts for its herd and lowers its tusks for a Stampede that hits you both. Its rump counts as two | Beat the Boar Chief in its den (north-east) |
| 7 | The den | In the straw: a metal tag, "B-07. RESTOCK: SEASONAL". The Chief's tusks have steel caps, bolted on | Take the rumps to Mum (the inn) |
| 8 | The inn | Mum: ten rumps, 30 gold and dinner (a full rest). Pip: "Five each. A draw. I demand a rematch." End of the chapter | Chapter 4, Millrun River, is on its way |

The den is open from the start, but the goal line only sends you there with eight rumps; going early is fine (the
Chief is beatable at level 4) and its two rumps count whenever you get them. The road east from the woods to the
Millrun is closed in chapter 3 and says so.

Oddities this chapter adds to Act 1's list: the ten boars a season, every season; the ear tag "B-07. RESTOCK:
SEASONAL"; the Chief's bolted-on tusk caps; boars that, beaten, lie down in a row; Rook's notch-stick, with
exactly ten notches for every year she can remember.

## The map

Boarback Woods is 60×36 tiles (960×576 px), forest floor, laid out by the same rules as the town and the Fields:

- **The path** comes in at the west edge from the Fields (on the same row as the Fields' road), winds east and
  leaves at the east edge for the Millrun (closed). It is two tiles wide.
- **Rook's camp** sits just north of the path a third of the way in: her tent, a fire pit and a drying rack.
- **A branch north-east** leads to the **den**, a clearing with the Boar Chief, ringed by trees and logs.
- **Four clearings**, two north and two south of the path, each with a herd of two boars that wander round
  their spot.
- Trees (pines and oaks) are thick everywhere off the path and the clearings, thicker than the Fields;
  stumps, logs, ferns and mushrooms fill the gaps.

## Skill upgrades

From level 4, and every second level after (brief §7), you choose one of two upgrades for your class. Pip
chooses too, and says which. The choice comes on the victory screen that gives the level, as two buttons.

| Class | Upgrade | What it does |
|---|---|---|
| Fighter | **Heavy Bash** | Bash hits 3 harder and staggers almost twice as much |
| Fighter | **Wide Cleave** | Cleave hits every foe at full strength (not 2 less) |
| Mage | **Flood** | Splash hits for 4 and soaks for longer |
| Mage | **Chain Spark** | Spark also jumps to every other wet foe, for half |
| Rogue | **Deep Expose** | Expose hits for 4 and lasts longer |
| Rogue | **Keen Twin** | Twin cut's two strikes each hit 2 harder |

Pip takes the second one of Pip's class (Keen Twin, or Wide Cleave), so it helps against herds. Your choice is
saved with the game and shown on your hero card's skill button ("Bash+").

## Foes you can see

As in the Fields: no random fights, foes wander their clearing, walking into one or tapping it starts its fight,
beaten foes stay beaten.

| Fight | Foes | Where | XP | Gold | Rumps |
|---|---|---|---|---|---|
| `boars_west` | 2 boars | the clearing south of the path, west | 25 | 8 | 2 |
| `boars_camp` | 2 boars | north of the path, past the camp | 25 | 8 | 2 |
| `boars_hollow` | 2 boars | the hollow south of the path, east | 28 | 10 | 2 |
| `boars_ridge` | 2 boars | the ridge north of the path, east | 28 | 10 | 2 |
| `boar_chief` | the Boar Chief alone (it calls boars) | the den, north-east | 60 | 30 | 2 |

- **Boar**: 22 health, defence 1, no weakness. Gores for 7, paws the ground (its tell), then CHARGES one of you for
  12. Guard the charge, or stagger it (Bash, Spark on a wet boar) while it paws.
- **Boar Chief**: 120 health, defence 2. Gores for 9, snorts for its herd (a young boar: 14 health, nips for 4,
  never charges; one at a time), lowers its tusks, then STAMPEDE: 12 to each of you. When it falls, the young
  boars scatter. (Full boars as helpers made the fight a coin toss for a Mage: each one charged for 12.)

XP: chapter 2 ends at about 151 XP (level 3). The first two herds take you to level 4 (190) and the upgrade; the
Chief takes you towards level 5 (290). Playing sensibly from full health a herd takes 3 to 5 turns and costs a
quarter to a third of your health. The Chief must be winnable at level 4 from two thirds health with two potions,
played sensibly or the way the playtest plays: 7 to 11 turns with either upgrade
(`the_woods_are_winnable_with_either_upgrade`).

## How it's built

- `tools/art/levels.py` `woods()`: the map, with the town's checks; `tools/art/maps.py` exports it. The Fields'
  east exit (`woods`) and the woods' west exit share a door name.
- `src/story.rs`: chapter 3's lines, the rumps (counted from the fights won), the goal line, Rook, the den's tag.
- `src/battle/rules.rs`: boars, the Chief, the upgrades (story flags `up_<name>`), Pip's pick.
- Art: Rook (PixelLab character), the fight backdrop `battle_woods.png` (`tools/art/backdrops.py`); boars, the
  Chief, trees, stumps, logs, ferns and mushrooms are already drawn (`assets/textures/woods`).

## Checks

Everything chapters 1 and 2 check still runs over every map and fight. New this chapter:

| Check | Where | Catches |
|---|---|---|
| Every class, with and without each upgrade, wins every woods fight playing sensibly; the Chief also at level 4, hurt; mashing Attack on the Chief loses or costs real health | `cargo test` | balance |
| Every upgrade changes what its skill does, and Pip picks one | `cargo test` (`every_upgrade_does_something`) | an upgrade that is only a name |
| The rumps count matches the fights won, and the goal line never strands you, through chapter 3 | `cargo test` (`the_goal_line_never_strands_you`) | soft locks |
| Every road between maps leads back, landing off the exit; foes stay in their clearing | `cargo test` | as chapter 2, now three outdoor maps |
| Chapters 1 to 3 can be played through by tapping, upright and sideways (`FROM=woods` starts at the Fields' east road, chapter 2 done) | `node tools/playtest.cjs` | soft locks, lost fights |
