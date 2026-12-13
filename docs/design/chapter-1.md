# Chapter 1: Hearthvale

The prologue and the in-town half of Act 1 ([brief §5](brief.md#5-story-by-act)): you wake up, get a name and a
class, beat up the training dummy, clear the inn's cellar of rats and leave town with Pip. About 15–25 minutes.

![Hearthvale as the game draws it](../images/hearthvale-map.png)

## The walk through

| Step | Where | What the player does | Goal line |
|---|---|---|---|
| 1 | Home | Dad wakes you: today Elder Wenna names you | See Elder Wenna at her lodge (south-east) |
| 2 | Wenna's lodge | She forgets who you are; you pick the name she nearly remembers, answer five silly questions, and choose a class (the bones suggest one) | Beat the training dummy (west of the paddock) |
| 3 | Training yard | The tutorial fight: the dummy shows its next move, and tips explain Focus, Guard, stagger and potions | Read the quest board in the square |
| 4 | The square | The quest board: Rat in the Cellar, plus jobs for later chapters | Ask Mum about the rats (the inn) |
| 5 | The inn | Hilde (Mum) offers 30 gold; the trapdoor behind the bar leads down | Clear the rats from the inn's cellar |
| 6 | The cellar | Three fights you can see coming: two rats, three rats, then, after a breather that restores health and potions, the Rat King (in a crown) and a friend | Tell Mum the cellar is clear |
| 7 | The inn | 30 gold; Pip went to the east road | Meet Pip at the east end of the street |
| 8 | East gate | Pip joins ("for the rivalry"); end of chapter 1 | Chapter 2, the Fields, is on its way |

On the side: the smith (three arms) sells an iron sword (+2 attack, 25 gold) and a padded vest (+8 health,
20 gold); chests at home and at Pip's house hold 10 gold each; beds and Mum's stew restore health and potions. Act 1's
oddities start here: Bess the four-eyed cow, the mayor's census that always counts 64, the fire that makes no sound,
apples all the same size, the missing volume 2 of *Ordinary Human Customs* (it's on the mayor's desk).

The roads out of town are closed in chapter 1, and say why when you reach their ends: the mine road (a guard), the
Fields (a guard, until Pip joins), the Millrun (the bridge is out).

## Town layout

Henry's feedback on the first map (2026-12-13): everything was jammed in one spot, the street was too crowded to walk
along, and tapping along it routed the hero over the grass. The new town is 60×36 tiles (960×576 px), laid out by
use:

- **The street** runs west to east through the whole map, two tiles wide, with nothing standing on it.
- **North of it**, set back three tiles with their own short paths: home, the inn, the mayor's hall facing the
  **square** (well, quest board, lamps; the mine road leaves it northwards), Pip's house and the smithy.
- **South of it**: the pond and jetty, the training yard, Bess's paddock with a gate, and Elder Wenna's camp (two
  teepees, a fire pit, her round lodge at the end of its own path).
- People stand beside the roads, never on them. Woods thicken towards the map's edge.

## Rooms

Every door leads somewhere: home, the inn (and its cellar), the mayor's hall, Pip's house, the smithy and the
lodge. Rooms are drawn in code (`Room` in `tools/art/levels.py`): a back wall with a face (logs, plaster and beams,
stone or hide), side and front walls seen from above, a floor (planks, flagstones, beaten earth), and a doorway in
the front wall with a mat. Furniture is PixelLab pixen art (`art/pixellab/interiors`, one seed picked per item),
snapped to the palette by `tools/art/build.py`. A room smaller than the screen sits in the middle of it.

## How it's built

- `tools/art/levels.py`: the town and rooms (objects, people, doors, things to look at) and their checks;
  `tools/art/maps.py` exports them to `assets/maps/` and `docs/images/<level>-map.png`, and stops on any problem.
- `src/map.rs`: loads one map at a time; a door swaps it and saves. `src/interact.rs`: a tap on a person, thing,
  door or foe walks the hero there and acts on arrival; walking into a door or foe works too.
- `src/story.rs`: the saved story (flags, name, class, gold, health, potions, gear, the goal line) and every line of
  chapter 1. `src/talk.rs`: the dialogue box (typed out, a tap to hurry or go on, buttons for choices).
- `src/battle.rs` and `src/battle/rules.rs`: fights (see below). `src/font.rs` and `tools/art/font.py`: the pixel
  font, drawn glyph by glyph (capitals 7 px).
- `tools/playtest.cjs`: plays the whole chapter in a phone-sized browser and saves screenshots.

## Fights

Turn-based, one hero for now (Pip fights from chapter 2). Each foe shows its next move above its head, with the
damage it would do; big moves are red. On your turn: **Attack** (+1 Focus), two **skills** (spend Focus),
**Guard** (+1 Focus, halves hits this turn) or a **Potion** (heals 14; three at most, refilled by resting). Hits fill a
foe's orange stagger bar; a full bar makes it lose its next move, a charged big move included.

| Class | Health | Skills |
|---|---|---|
| Fighter | 34 | Bash (2): a heavy blow that staggers. Cleave (2): hits every foe |
| Mage | 28 | Splash (1): soaks every foe. Spark (2): lightning, double on a wet foe |
| Rogue | 30 | Expose (1): the foe takes half again from hits. Twin cut (2): two strikes |

Rats are weak to water. Losing isn't game over: you wake up at home, rested, and the foe is still there.

Fighters are drawn at twice their map size so they read on a phone; the Rat King is half as big again and wears
the crown he wears on the map. Every foe's next move sits above it, health and stagger bars under its feet.

![A cellar fight on a phone](../images/fight-cellar.png)

## Checks

Each piece of feedback became a check that runs over everything:

| Check | Where | Catches |
|---|---|---|
| People stand a tile clear of any road | `layout_problems` in `levels.py` | a crowded street |
| Every road vertex has open ground beside it | same | things blocking a road |
| Blocking things keep a 16 px gap, buildings 48 px | same | jammed layouts, pinch points |
| Every door, person, thing and exit can be reached from the start | same, and `cargo test` | dead ends |
| Walking along the street stays on it | `cargo test` (`walking_along_the_street_stays_on_it`) | routes cutting over the grass |
| Arriving through a door lands on open ground, off the door back | `cargo test` | door loops |
| Every line fits the dialogue box | `cargo test` | text overflow |
| Every class can win every fight playing sensibly; button-mashing the Rat King fails | `cargo test` | balance |
| The whole chapter can be played through by tapping, as each class | `node tools/playtest.cjs` (`FROM=cellar` for the fights alone) | soft locks, keys that do nothing, lost fights |
| No Curator teal in Act 1 art except what the Curators made | `python3 tools/art/qc.py --tech` | the palette's tech rule (fixed 16 sprites) |
