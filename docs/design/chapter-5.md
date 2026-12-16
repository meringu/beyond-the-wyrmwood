# Chapter 5: The Old Mine

The last chapter of Act 1 ([brief §5](brief.md#5-story-by-act), area 5 in [§8](brief.md#8-world-map-and-areas)). The
Harvest Feast is a day away and the roasting spit has snapped. There's no iron left in the valley, only up the Old
Mine, which has been shut for forty years. You get a permit from the Mayor, go up the north road, dig down the old
shaft with a pick an old miner dropped forty years ago, and find what has been clanking all that time: a rust golem
that turns out to be a broken maintenance drone, standing in front of a huge grey door in the rock. Harl mends the spit
with its metal; the feast; the Harvest Tournament, you against Pip; and Dad, in private, asks you to go past the
Wyrmwood. About 30 minutes.

![The Old Mine, dark but for its lanterns](../images/mine-map.png)

## The walk through

| Step | Where | What the player does | Goal line |
|---|---|---|---|
| 1 | The inn (end of chapter 4) | Mum: the feast is nearly ready, but Harl's roasting spit has snapped | See Smith Harl about the spit (the smithy) |
| 2 | The smithy | Harl: no iron left in the valley. There's iron up the Old Mine, shut forty years ("nobody remembers who shut it"); the guard wants the Mayor's say-so | Ask Mayor Gorrin to open the mine (the hall) |
| 3 | The hall | Gorrin: "How wonderfully... curious of you." He writes in a small black book first, then gives a permit. "Report anything that blinks" | Show the guard your permit (the north road) |
| 3b | The north road | The guard by the road reads the permit twice, once upside down, and lets you by (tap the road or the guard) | Take the mine road north (from the square) |
| 4 | The mine road | Old Cobb, the last miner, has sat by the mouth for forty years waiting for the clanking to stop. The shaft is fallen in; his pick is in the west gallery. Slimes by the old cart | Find Cobb's pick (the mine's west gallery) |
| 5 | The Old Mine | The shaft at the north end is full of rock (it says so if you try). Bats in the west gallery, the pick by the barrels (it twinkles), slimes and a strange piece of grey metal with a blinking teal light in the east gallery | Climb down the old shaft (the mine's north end) |
| 6 | The deep mine | Down the ladder. A warm bedroll by it (rest), bats and a slime in the long tunnel | Find what clanks in the deep mine |
| 7 | The great chamber | **Boss:** the rust golem, in front of a huge grey door standing open a crack. When it falls it kneels where it stood and its rust flakes off: grey metal, a hatch hanging open on cogs and a piston, a plate: MAINTENANCE UNIT M-4. PROPERTY OF THE ARCHIVE. ITERATION 38. You prise off a plate. Through the door's crack: more grey, curving up like the inside of a bowl | Take the metal to Smith Harl (the smithy) |
| 8 | The smithy | "This isn't iron. It isn't anything. ...It'll do." He mends the spit with two hands and holds it with the third. 30 gold, and two new things in the shop | Go to the Harvest Feast (the inn) |
| 9 | The inn | Walking in starts the feast, staged on the map: the long table laid (rump, bread, sage), the mended spit before the fire, the Mayor, Harl, Dunn and Dad sat round the table, where they sat last year (their usual places stand empty). The Mayor counts sixty-four, Dad sings the one song everyone knows, twice. Pip announces the Harvest Tournament | Fight Pip by the training dummy (the yard) |
| 10 | The training yard | **The duel:** you against Pip, one on one. Win or lose, Pip calls it a draw, then passes on Mum's message: Dad went home early and wants a word, in private. Pip waits outside | Talk to Dad, in private (home) |
| 11 | Home | Bram: he went down the mine at your age and saw the grey door. Every night he dreams of an iron door with little lights past the Wyrmwood. He can't go: his feet turn round. Go and find it, don't tell Mum, take Pip, come home. End of Act 1 (the game doesn't say so) | More of the story is on its way |

The mine road is closed until you have the permit (the guard says so, and after Harl, Pip points you to the Mayor);
the shaft is closed until you have the pick. You can find the pick before meeting Cobb; it only twinkles after.

Oddities this chapter adds: the ore in the cart is painted on; the boulders sound hollow; the notice "MINERS
ACCOUNTED FOR: 1"; the cart's rusted wheels oiled recently; candles all one length, never lit; a teal light in the
rock; Cobb, who has sat outside the mine for forty years and feels he sat down this morning; Cobb's pick marked 38;
the bedroll still warm with nobody there; the ladder's 38th rung newer than the rest; the golem's serial plate; the
grey door at the bottom of the mine, and through its crack more grey curving up like the inside of a bowl; Gorrin's black book; a metal that "isn't
anything"; the feast where everyone sits where they sat last year.

## The maps

Three maps, laid out by the same rules as the others (`tools/art/levels.py`, checked by `layout_problems`):

- **The mine road** (`mine_road`, 40×24): the town's north road comes in at the south edge (door `north` on both
  maps) and runs up to the mine's mouth at the foot of a rocky hill. The hill is a cliff: nobody walks on it (a
  level can name terrains that block, `Scene.solid`). Pines, rocks, ore and an old cart; Cobb by the mouth.

  ![The mine road](../images/mine_road-map.png)
- **The Old Mine** (`mine`, 44×30): rock and dirt floor from the mine tileset. The tunnel in from the south (door
  `mine_mouth`), the great hall with rails and a cart, the west gallery (bats, the pick), the east gallery (slimes, ore,
  the scrap), and the north passage up to the fallen-in shaft (door `shaft`). The rails run in from the map edge, branch
  west to the cart and end at a buffer short of the shaft.
- **The deep mine** (`mine_deep`, 36×24): the foot of the ladder (door `shaft`), the bedroll, a long tunnel east and
  the great chamber with the golem, rails and the grey door.

  ![The deep mine](../images/mine_deep-map.png)

Both mine maps are dark but for their lanterns. The dark is one sheet (`assets/maps/<map>/dark.png`, the map JSON's
`dark`) drawn over everything on the map, ground, props, the hero, Pip and foes alike, under the interface: clear
within 72 px of a flame, ink at alpha 165 a step out and 220 beyond and on the rock (the game blends in linear light, which pales ink, so the alphas are high; the map pictures blend the same way), dithered at each edge
(`maps.py` `overlay`). So whoever walks by a lantern is lit, and whoever stands away from one is in the dark
(Henry 2026-12-15: the first version darkened the ground only, so the lanterns lit just the rails). `maps.py`
checks every lantern stands on floor and the sheet is clear around its flame. The rails are drawn into the ground now (`maps.py` draws them, as the
mocks did).

## Foes you can see

| Fight | Foes | Where | XP | Gold |
|---|---|---|---|---|
| `slimes_road` | 2 cave slimes | the mine road, west of the road | 28 | 10 |
| `bats_west` | 2 cave bats | the mine's west gallery | 30 | 12 |
| `slimes_east` | 2 cave slimes | the mine's east gallery | 30 | 12 |
| `bats_deep` | 2 cave bats and a slime | the deep mine's long tunnel | 32 | 14 |
| `golem` | the rust golem | the great chamber (it doesn't wander) | 60 | 50 |
| `pip_duel` | Pip, one on one | the training yard | 0 | 25 |

- **Cave slime**: 40 health, weak to lightning. Slaps for 8, swells up (its tell), then SPLATTER: 10 on everyone.
- **Cave bat**: 28 health, weak to water. Bites for 8, flits up to the roof (halves hits), swoops for 10.
- **Rust golem**: 230 health, defence 3, weak to water (it's rusty). Swings for 14, locks its plates (halves hits),
  then its eye flickers (REPAIR is coming) and it mends 30; swings, vents steam, STEAM BLAST for 13 on everyone;
  swings, winds up its piston, PISTON PUNCH for 26 on one of you. Staggering it while the eye flickers stops the
  repair (a new kind of move, `Move::Repair`: a foe's intent can be to heal itself, shown as "SELF-REPAIR: +30").
- **Pip** (the duel): Pip's own health at your level, defence 1. Jabs for 9, dances about (halves hits), jabs, says
  "watch this", then the SHOW-OFF SPIN for 18. It's friendly: lose and the story goes on (Pip wins, and calls it a
  draw); you don't wake up at home.

XP: chapter 4 ends at about 490–525 (level 6, both upgrades). The mine road and the west gallery take you to level 7
(550); the golem is fought at level 7, at about 640. The chapter ends near 700, short of level 8 (710), so level 8
(and the next upgrade choice) comes early in chapter 6. The golem must be winnable at level 7 coming down hurt (two
thirds health, two potions), played sensibly or the way the playtest plays, and at level 6 from a rest by someone who
skipped every gallery fight (`the_mine_is_winnable`); mashing Attack on it loses or costs more than half your health
(`bosses_punish_button_mashing`). Every class wins the duel from the feast's rest (`the_duel_is_one_on_one_and_winnable`).

Balance at the level a player arrives (`FIGHT_LOG=1 cargo test balance_report -- --ignored`, played sensibly from full):
the golem takes 12–15 turns and leaves the party with 53–58% of its health; from two thirds health with two potions it
leaves about 40 of ~118. The duel leaves a Fighter 50 of 64, a Mage 19 of 46, a Rogue 21 of 54.

## The shop

Once the spit is mended, Harl's metal improves what you already have: a mine-metal edge on the iron sword (+2 attack,
45 gold) and plates on the padded vest (+10 health, 40 gold). The shop never offers more than three things at once.

## How it's built

- `tools/art/levels.py` `mine_road()`, `mine()`, `mine_deep()`; `tools/art/maps.py` exports them (with rails and the
  dark). The town's north road leads to `mine_road` now; `road_closed("north")` opens with the permit,
  `road_closed("shaft")` with the pick.
- `src/story.rs`: chapter 5's lines, the goal line, Cobb, the pick (a pickup that twinkles, like the sage), the drone's
  wreck (it kneels where the golem stood once it's beaten: a set piece you look at, never gone on a touch), the feast, the duel (from the training dummy)
  and Bram's request; `ch5_done` ends Act 1.
- `src/battle/rules.rs`: slimes, bats, the golem and its `Move::Repair`, Pip as a foe (`pip_duel` leaves Pip out of
  your side); `src/battle.rs`: the two backdrops, the new sprites' sizes, and the friendly duel.
- Art (about $0.04 of PixelLab credit): Cobb (character, 8 directions) and the pick (pixen, the second of two seeds),
  in `art/pixellab/mine`. Drawn in code (`tools/art/build.py`, built with `build.py mine`): the shaft, the ladder, the
  bedroll, the grey door (open a crack) and the drone's wreck (the golem with its eye dark, its chest bare grey metal with a hatch open on cogs, a piston and wires, rust flakes at its feet). The golem's moss became rust (`golem_rust`): it read as a rock. The feast's table and the spit (`build.py interiors`). Fight backdrops
  `battle_hill.png` and `battle_mine.png` (`tools/art/backdrops.py hill mine`). The mine's mouth, lanterns, rails, cart,
  ore, rubble, scrap, slime, bat and golem were already drawn (2026-12-12).
- `tools/art/build.py <area>` now rebuilds only that area and leaves every other texture alone (it used to wipe
  `assets/textures` and redraw everything, losing what other scripts make); with no area it refuses.

![The mine's fight backdrop](../images/battle-mine.png)

![The mine road's fight backdrop](../images/battle-hill.png)

## Checks

Everything chapters 1 to 4 check still runs over every map and fight. New this chapter:

| Check | Where | Catches |
|---|---|---|
| Mine art keeps Curator teal to what the Curators made (the golem, its wreck, the scrap, the grey door) | `python3 tools/art/qc.py --tech` (the mine is Act 1 art now) | tech colours in village things (the slime's teal spots became blue) |
| Every class wins every mine fight at the level it will have, and the golem hurt, and the golem at level 6 without the galleries; mashing Attack on the golem loses or costs real health | `cargo test` (`the_mine_is_winnable`, `bosses_punish_button_mashing`) | balance |
| Staggering the golem while its eye flickers stops the repair | `cargo test` (`staggering_the_golem_stops_its_repair`) | a tell that can't be answered |
| The duel is one on one, and every class can win it | `cargo test` (`the_duel_is_one_on_one_and_winnable`) | Pip on both sides |
| The goal line never strands you, through chapter 5, and the mine road and shaft are open when it sends you there | `cargo test` (`the_goal_line_never_strands_you`) | soft locks |
| The shop never offers more than four choices | `cargo test` (`every_line_fits_the_box`) | a choice list off the box |
| Where a line says something is matches the map; everyone who speaks stands on a map | `cargo test` (`where_lines_say_things_are_is_where_they_are`, `everyone_who_speaks_is_someone_on_a_map`); see [continuity.md](continuity.md) | the trapdoor "behind the bar" |
| Dark maps have a dark sheet over everyone, every lantern on floor and lit around it | `cargo test` (`dark_maps_are_lit_by_their_lanterns_and_light_whoever_is_there`), `python3 tools/art/maps.py` | lanterns that light only the ground |
| Chapter 5 can be played through by tapping, upright and sideways (`FROM=mine` starts in the inn at the end of chapter 4) | `node tools/playtest.cjs` | soft locks, lost fights |

## Henry's round on the mine (2026-12-15)

- **Reload in the mine put him in town.** Not reproducible on the current build (a save made in the mine, and one
  made walking in, both load back in the mine). Most likely cause: the page loaded an older copy of the game from
  the browser's cache after a deploy, one that doesn't know the mine, which falls back to the town. The service
  worker now asks the server for every file ("no-cache"), a save naming a map the game doesn't know is never written
  over (`Save::keep`), loading steps you off any door you were saved on, and checks cover every map.
- **West road.** The town's west road opens once you have seen the Millrun (the bridge isn't out: Snapper sits on it,
  which you see from the east bank the first time); every road goes both ways. Henry's case was a reload after the
  loop: the old rule opened the road only once Snapper was beaten, so a game reloaded before that sent him round
  again (or the cached older copy above did). The whole story is one saved record (`Story`: map, place, flags,
  gear, XP), and the world is worked out from it on load; `a_saved_world_loads_back_the_same` saves and loads at
  every stage of the story and checks every road, person, foe, animation, river, Pip and door line comes back the
  same, and the playtest reloads after Snapper and walks the west road to the Millrun and back.
- **The feast** is staged (above). **The golem** reads as rust before and as a machine after, the "wall" is drawn
  and called a door, and every beaten boss stays as a set piece or leaves in words.
- **The wheel** turns, the millstones turn and the Millrun ripples after Snapper; before, all still.

## Open calls

- **Level 8's upgrade.** Level 8 arrives early in chapter 6. Each class has two upgrades and both are learned by
  level 6, so level 8 needs a third pair (or another kind of choice) before chapter 6 ships.
- **The duel can be lost** and the story goes on (Pip "wins and calls it a draw"); no rematch. Pip's health in the duel
  is Pip's own; Pip's party health isn't touched by it.
- **The mine's dark** is a sheet laid over the map, so the hero carries no light: in the far corners of a gallery the
  hero is dim. Readable on a phone in the playtest; a lantern the hero carries would be a later job.
- **The feast** brings Mayor Gorrin into the inn for two narrated lines, though he stands in the hall the rest of the
  time (continuity.md: narrated events may gather people for the scene).
- **The grey door** hints at the edge of the dome in Act 1 (through its crack). The brief keeps the reveal for the
  Observation Ring (Act 3); here it is only a strange door Pip wonders about, and Bram has seen it too. It doesn't
  open further yet; a later chapter can use it or seal it.
