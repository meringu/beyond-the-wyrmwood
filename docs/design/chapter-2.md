# Chapter 2: Hearthvale Fields

The first trip out of town ([brief §5](brief.md#5-story-by-act), area 2 in [§8](brief.md#8-world-map-and-areas)). Pip
fights beside you now. You fetch the vet for Bess, rescue his cat from a scarecrow that wakes up and pick sage for
Mum's dinner, gaining your first levels on the way. About 20–30 minutes.

![Hearthvale Fields as the game draws it](../images/fields-map.png)

## The walk through

| Step | Where | What the player does | Goal line |
|---|---|---|---|
| 1 | East gate (town) | Pip joins (the end of chapter 1), says Mum wants **herbs for dinner** (three bunches of wild sage from the Fields) and that Farmer Dunn has been shouting about Bess all morning | Ask Farmer Dunn about Bess (by the paddock) |
| 2 | The paddock | Dunn: Bess has gone off her hay. She stares at the sky and *hums*. Fetch the vet, who lives out in the Fields | Find the vet in the Fields (east road) |
| 3 | The Fields | The road east out of town opens. Crows and field rats roam the grass; walk round them or into them. Sage grows in three places | (the same) |
| 4 | Vet Hollis's cottage | He can't think without his cat. **Whiskers** (four ears) chased the crows into the crop field and hasn't come back | Find Whiskers in the crop field |
| 5 | The crop field | Whiskers is on the scarecrow's hat. The scarecrow turns its head. **Boss:** the Scarecrow, who calls crows and spins up a Straw Storm that hits you both | (the same) |
| 6 | The crop field | Straw everywhere. Wound round the pole inside: thin copper wire, warm to the touch. Whiskers drops into your arms | Bring Whiskers back to the vet |
| 7 | Vet's cottage | Humming? Four eyes, humming? *Perfectly normal.* He says it very quickly. He hands over a tonic | Give Bess the tonic (the paddock in town) |
| 8 | The paddock | Bess drinks it and stops humming; all four eyes blink in turn, left to right. Dunn pays 25 gold | Take the sage to Mum (the inn), if not done yet |
| 9 | The inn | Mum takes the sage: 15 gold and dinner (a full rest). Whichever of steps 8 and 9 comes last ends the chapter | Chapter 3, Boarback Woods, is on its way |

Sage can be picked any time after Pip asks for it; the goal line counts the bunches (1 of 3, 2 of 3). The road on
east to Boarback Woods is closed in chapter 2 and says so.

Oddities this chapter adds to Act 1's list: the humming cow whose eyes blink in sequence, the vet's "perfectly
normal" (said too fast, again), the copper wire in the scarecrow, the herd that all turn their heads at once, and
the vet's notes ("Specimen B. Ocular count: 4. Within tolerance").

## The map

Hearthvale Fields is 60×36 tiles (960×576 px) like the town, laid out by the same rules (people a tile clear of
roads, room to walk between things, every path end at an edge, a door, a gate or another path):

- **The road** runs west to east across the middle, two tiles wide: west back to Hearthvale's east gate, east to
  Boarback Woods (closed).
- **North of it**: Farmer Dunn's barn with hay bales (its doors are shut; a later chapter may open it), the vet's
  cottage on its own short path, and a meadow where sage grows among the trees.
- **South of it**: the crop field (crops, wheat and the scarecrow), and the pasture, fenced, with a gate onto a
  short path, where the four-eyed herd grazes.
- Woods thicken towards the map's edges, as in town.

## Pip in the party

From this chapter Pip fights beside you, and walks behind you on the map.

- **Pip's class covers a role you don't**: Pip is a Rogue (Expose, Twin cut), or a Fighter (Bash, Cleave) if you
  are the Rogue.
- **Turns.** Your side acts first, each hero once, in any order: the hero whose turn it is stands forward with a
  gold marker and the actions below are theirs. Tap the other hero's card to have them go first. When both have
  acted, the foes take their turn.
- **Foes pick a target** and show it: "Pecks Pip: 3". A move with "all" in it hits both of you.
- **Potions** are shared (three between you) and heal whoever is hurt most.
- **Guard** halves the hits on whoever guards.
- **Down, not out.** A hero at 0 health sits the rest of the fight out; the fight is lost only when both are down.
  After a won fight a downed hero gets up with a little health.
- Resting (beds, Mum's stew) heals Pip too.

## Foes you can see

There are no random fights. Foes stand in the grass and wander a little around their spot; walking into one, or
tapping it, starts its fight. Beaten foes stay beaten.

| Fight | Foes | Where | XP | Gold |
|---|---|---|---|---|
| `crows_road` | 2 crows | beside the road, west | 15 | 6 |
| `rats_meadow` | 2 field rats | by the meadow's sage | 15 | 6 |
| `crows_crops` | 3 crows | at the crop field's edge | 20 | 8 |
| `pasture` | a field rat and a crow | by the pasture fence | 18 | 8 |
| `scarecrow` | the Scarecrow alone (it calls crows) | in the crop field | 40 | 20 |

- **Crow**: 15 health, weak to lightning (Spark staggers it more). Pecks for 5, dives for 6, sometimes caws instead.
- **Field rat**: 20 health, defence 1, weak to water, bites for 6 and scurries (guards).
- **Scarecrow**: 64 health, defence 2, weak to lightning (the copper wire inside). Swipes for 8, caws for a crow
  (one at a time), spins up, then STRAW STORM: 11 to each of you. Stagger it while it spins and the storm never
  comes. Its crows fight on when it falls (so do the Rat King's rats): you finish the fight (Henry 2026-12-15:
  the helpers vanishing with the boss was odd). (The playtest lost to it twice on 1 hp; two crows at once made it a coin toss.)

With two heroes doing twice the damage, chapter 2's foes are tougher than the cellar's. Playing sensibly from full
health (`cargo test balance_report -- --ignored`), a Fields fight takes 3 to 5 turns and costs a fifth to a third of
your health. The pasture is optional, so the Scarecrow must also be winnable at level 2, coming in on two thirds
health and two potions from the crop-field crows: then it takes 7 or 8 turns and a potion or two, played sensibly or
the way the playtest plays, from three fifths to three quarters health, with at least 10 health to spare
(`simple_play_beats_the_scarecrow_from_the_crops`). At level 3 from full health it
takes about 6 turns.

## Experience and levels

Every fight gives experience points (XP) to the party: shown on the victory line and on the hero card. Chapter 1's
fights count too (an old save gets its XP back from the fights it has won).

| Level | XP | |
|---|---|---|
| 1 | 0 | |
| 2 | 50 | about the first fight in the Fields |
| 3 | 110 | about the Scarecrow |
| 4 | 190 | chapter 3 |

Each level raises both heroes' health (Fighter +5, Rogue +4, Mage +3) and attack (+1), and heals them fully. The
victory screen says "Level 2! Health +4, attack +1." Choosing between skill upgrades every second level (brief §7)
comes with level 4, in chapter 3.

## How it's built

- `tools/art/levels.py` `fields()`: the map, with the same checks as the town; `tools/art/maps.py` exports it.
  The road out of town and back are exits with the same door name (`east_road`) on both maps; an exit at a map's
  side edge lands the hero a step in from it.
- `src/story.rs`: chapter 2's lines, quests and foes; a road whose story says it's closed turns you back
  (`road_closed`). `Story::goal()` works out the goal line from the quests' flags, so it is always the next
  thing left to do.
- `src/battle/rules.rs`: a party of heroes (you, then Pip), whose turn it is, targets for foes' moves, moves
  that hit all, XP and levels. `src/battle.rs`: two hero cards, the marker, the backdrop per area.
- `src/follow.rs`: Pip walking behind you. `src/map/objects.rs`: foes wander round their spot.
- Art: the vet, his cottage, sage and Whiskers (PixelLab, `art/pixellab/fields`); the fight backdrop
  `battle_fields.png` (`tools/art/backdrops.py`).

## Checks

Everything chapter 1 checks still runs over every map and fight (layout, reach, doors, lines that fit, every move
animated, balance, the playtest). New this chapter:

| Check | Where | Catches |
|---|---|---|
| Every party can win every fight playing sensibly, at the level it will have (the Scarecrow also at level 2, hurt, skipping the pasture); mashing Attack on the Scarecrow loses or costs real health | `cargo test` | balance with two heroes |
| Every foe's move is animated, with a target on screen, for one hero and for two | `cargo test` (`every_move_is_animated`) | a new move or a hit on Pip that plays as text |
| The goal line always names something that can still be done, at every step of both chapters | `cargo test` (`the_goal_line_never_strands_you`) | soft locks between quests |
| Every road between maps leads back the way it came, landing off the exit | `cargo test` (`every_door_leads_to_open_ground`) | door loops at map edges |
| A wandering foe never leaves its patch or walks onto a road or a blocked cell | `cargo test` | foes blocking the road |
| Chapters 1 and 2 can be played through by tapping, as each class, upright and sideways | `node tools/playtest.cjs` (`FROM=fields` starts at the east gate with Pip) | soft locks, lost fights |
