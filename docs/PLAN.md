# Plan: from prototype to full game

The game is **Beyond the Wyrmwood**, at https://beyond-the-wyrmwood.henare.dev.

Goal: a complete RPG of about 4 hours that plays well on a phone and in a desktop browser, built on this Bevy
codebase.

**How we work (from 2026-12-13):** the game is built chapter by chapter (our build order only: from 2026-12-15 the game itself never mentions chapters, Henry's call; the story flows on from one area to the next, checked by `every_line_fits_the_box`), one area per chapter in the
[brief's order](design/brief.md#8-world-map-and-areas), and it is playable from the start: every push to `main` publishes
to the site, so each chapter grows a game you can already play on a phone. There are no sign-off gates; art is
reworked whenever playing shows it needs it. Every piece of feedback becomes a check (in `tools/art/qc.py`,
`tools/art/scenes.py` or the game's tests) that covers what already exists as well as what comes next. Each new area reads and updates [`design/continuity.md`](design/continuity.md) first: what the game has said so far (who knows
what, what is where, running oddities), so that whatever a line mentions exists where it says (Henry 2026-12-15).

**Testing (from 2026-12-15):** the story is played headlessly by the story runner in `cargo test` (`src/runner.rs`,
seconds): one script per area (`src/runner/ch1.rs` to `ch15.rs`) walks
doors, talks, looks and fights as each class and asserts each beat, while the runner checks on every step that the
goal line names something there and reachable, whoever speaks is there, every name a line uses exists, every road
goes both ways, nobody on screen vanishes when turned, beaten bosses stay or are said to leave, and a save anywhere
loads back the same. The browser test is a smoke test (`tools/playtest.cjs`, about 20 minutes for 27 states, 34 from chapter 6, was an hour per orientation): it loads named states
(`tools/smoke-states.json`, saves written by the runner) and screenshots each upright and sideways. The
whole game is also played by taps in `cargo test` (`src/live.rs`: the real app without a window, 40 minutes of play in about
10 seconds, each class, both ways up), which replaces the old hour-long browser playthrough. A new area adds one script
and its smoke states: [`design/story-runner.md`](design/story-runner.md).

| Track | Status |
|---|---|
| Brief | [`design/brief.md`](design/brief.md), approved 2026-12-12 |
| Art direction | [`design/art-direction.md`](design/art-direction.md): palette, rules, a mock per area (§6–14) |
| Art | Areas 1–14 drawn (`tools/art/build.py <area>` rebuilds one area only); to do: the Spire, walk cycles, combat frames, items, portraits, interface. Drawn as chapters need them |
| Chapter 1: Hearthvale | Done 2026-12-13: [`design/chapter-1.md`](design/chapter-1.md). The town laid out again with room to walk, six rooms and a cellar behind its doors, talking, the prologue, Rat in the Cellar, fights, a shop, Pip joins |
| Feedback round 2026-12-14 | Done: tighter blocking, taps on people, fight animation, a sideways notice you can dismiss, a title screen (below) |
| Chapter 2: Hearthvale Fields | Playable 2026-12-14: [`design/chapter-2.md`](design/chapter-2.md). The Fields map, Pip fighting beside you and walking behind you, foes you can see wandering the grass, XP and levels, Herbs for Dinner, Lost Cat, Bess and the vet, the Scarecrow |
| Chapter 3: Boarback Woods | Playable 2026-12-14 (playtest passes upright and sideways): [`design/chapter-3.md`](design/chapter-3.md). The woods map, Rook's camp, Ten Boar Rumps, boars you can see, the Boar Chief, the first skill upgrade at level 4 |
| Chapter 4: Millrun River | Playable 2026-12-15 (playtest passes upright and sideways): [`design/chapter-4.md`](design/chapter-4.md). The river map and the mill, Oswin, the letter for Tamsin, crabs and eels, Old Snapper on the bridge, level 6 and the second upgrade, the road home east into town from the west |
| Chapter 5: The Old Mine | Built 2026-12-15: [`design/chapter-5.md`](design/chapter-5.md). The mine road, the mine and the deep mine (dark over everyone but round the lanterns), the north-road guard who reads the permit, Cobb and his pick, slimes and bats, the rust golem that is a maintenance drone (a foe that repairs itself), the grey wall, the feast, the duel with Pip, Bram's request: the end of Act 1. Open calls: level 8 (early chapter 6) has no third upgrade pair yet; the duel can be lost and the story goes on; the hero carries no light in the mine. Continuity pass over chapters 1–5 the same day (the trapdoor's place, the guard, the feast's crowd and bard, Pip at Dad's private talk); Henry's mine round the same day: saves load where made, the west road opens once the Millrun is seen, the feast staged in the inn, the golem a machine once beaten and the grey wall a door, bosses stay or leave in words, the mill wheel turns and the river ripples after Snapper (each with a check); a saved game loads back into the same world at every stage (test), the playtest reloads after Snapper and walks west. Playtested sideways (mine and river segments pass); upright only to the golem (the run hit a playtest-route bug, since fixed, not re-run). More open calls: the grey door hints at the dome's edge already in Act 1; the feast brings its guests into the inn. PixelLab: about $0.04 (Cobb, the pick); about $6.68 left |
| Chapter 6: The Wyrmwood | Built 2026-12-16: [`design/chapter-6.md`](design/chapter-6.md). Act 2 begins: a south road out of Hearthvale (shut with a sign before Dad's request), the Wyrmwood map (a trail through bog and rot, wisps, rot wolves, a thorn beast, a tree with a B cut in it, two mushroom rings to rest in, the stone circle and the Thorn Warden, a tangle of roots where the trail ends with a teal light far off beyond it), five fights and the hardest boss so far, Gorrin and Dad's new lines. Story-runner script `src/runner/ch6.rs` (every class plays it through, saves round-trip), 7 smoke states. Open calls: level 8 still has no upgrade (a battle-system job); the trail ends in a tangle, not a door (the Iron Door's chapter opens it); the B in the tree hints at earlier Brams. PixelLab: $0 spent (every sprite was drawn on 2026-12-12); about $6.68 left |
| Chapter 7: The Iron Door | Built 2026-12-16: [`design/chapter-7.md`](design/chapter-7.md). The trail east of the stone circle opens when the Thorn Warden falls (its thorns go grey); the Iron Door map (a night clearing lit only by the door's teal lights and glowing mushrooms, a grey door in a cliff, a hiding bush); looking at the door brings the Curators out, a second tap at the bush hears them ("proceed with purging", the south road at first light) and they march off towards town. No fights. Story-runner script `src/runner/ch7.rs` (every class, saves round-trip), 5 smoke states (+ the tangle state changed). Open calls: no fight or XP in this area; the Curators vanish when they leave instead of walking off; the area ends as soon as they go (Hearthvale burning is the next chapter). PixelLab: $0 spent (the door, bush and Curators were drawn earlier); about $6.68 left |
| Chapter 8: Hearthvale Burning | Built 2026-12-16: [`design/chapter-8.md`](design/chapter-8.md). Hurry home through the Wyrmwood (the sky ahead is the wrong colour), then Hearthvale at first light: the same street, burnt (ruined cottages, fire on the roofs, a drone over the square, an empty paddock), Dad's last words (Hilde taken alive "for reset", Captain Vess, the grey door) and his death, the Mayor's hall left whole with Gorrin gone and his margin note on the desk. The purge takes the town's rooms, the Fields, the woods, the river and the mine out of the story (`Story::destination`, `lost`, `settle`; old saves in them wake in the burnt street); the east, west and north roads are walls of fire. No fights. Story-runner script `src/runner/ch8.rs` (every class, saves round-trip, a test for Dad's other answer), 6 smoke states. Open calls: the Fields etc. are gone for good; Dad lies in a rotated standing picture; no fight here. PixelLab: $0 spent (palette swaps of earlier art); $6.68 left |
| Chapter 9: The Long Corridor | Built 2026-12-16: [`design/chapter-9.md`](design/chapter-9.md). Act 2 ends. The goal sends you back up the trail to the Iron Door; one Curator was left to lock up (a fight, level 9, a rod that hums before a PURGE BOLT; he lies where he falls), his hand on the post's plate opens the door (drawn open), and beyond it one long white hall with three paler squares in the floor: each plays a full-screen flash of how you were made (a new talk step, `Step::Flash`): waking in a tank, the templates and sixteen years loaded, the thirty-seven tanks before and "Threshold Test failed". The sealed door at the end opens on the dark and the dome far below; goal "More of the story is on its way (beyond the sealed door)". Story-runner script `src/runner/ch9.rs` (every class, saves round-trip), 10 new smoke states. Open calls: no level-8 upgrade pair yet; the squares must be visited in order; the act ends on a look at the sealed door (chapter 10 starts from `corridor-end`). PixelLab: $0 spent (the flashes are built from the vats' sprites, `tools/art/corridor.py`); $6.68 left |
| Chapter 10: The Observation Ring | Built 2026-12-16: [`design/chapter-10.md`](design/chapter-10.md). Act 3 begins: the corridor's sealed door is now an exit onto a long dark walkway with a window in the floor; looking down plays a full-screen cut-in of the whole dome (the lie at once, burnt Hearthvale a black scar at its middle); three consoles explain the Threshold Test, show Hilde held for reset in the Vats and, the third, sound the alarm; two optional pairs of security drones and the sentry drone that drops in front of the hatch (it lies where it falls); the hatch opens on warm light and a cow. Story-runner script `src/runner/ch10.rs` (every class, saves round-trip), 10 new smoke states. Open calls: level 8 upgrade pair still not given; the Vats and Hilde named before they exist. PixelLab: $0 spent (the dome and hatch are drawn from the real maps and sprites, `tools/art/ring.py`); $6.68 left |
| Chapter 11: The Undercroft | Built 2026-12-16: [`design/chapter-11.md`](design/chapter-11.md). Down the ring's hatch (now a way down) into the Discards' camp: a dark tunnel lit by warm bulbs and an oil-drum fire, Tally's stall (scrap blade, tarp coat), the four-eyed cows, Elder Nine who explains the Threshold Test from the other side, Wick's lost calf (side quest, failed clones in the north tunnel), Seven who comes with you and opens the Vats' hatch on his hand. PixelLab $0 spent (all art existing or drawn in code), balance $6.678. Open calls: Seven is a story companion only (no third fighter); level 8 pair still open |
| Chapter 12: The Vats | Built 2026-12-16: [`design/chapter-12.md`](design/chapter-12.md). Down Seven's hatch among the lit tanks: a shutter held by two coolant valves, a fight at each, then row nine, where the next you is asleep; Mum's reset is stopped and the Thirty-Seven climbs out of the drain (boss). Mum is free, short of some memories, and comes along; the lift opens towards the Archive. Also: every tap target reworked (pictures, open doors). PixelLab: $0 spent. Open calls: Seven not a fighter, level 8 pair, the glitch |
| Chapter 13: The Archive | Built 2026-12-16: [`design/chapter-13.md`](design/chapter-13.md). Up the lift to shelves of glowing cubes, one per day of every Hearthvale: three logs of earlier Brams (the level 8 perk pair, then **Rewrite**), two more in crates, Captain Vess before the lift to the surface (boss), and Dad's own log, which Mum carries on. PixelLab: $0 spent. Open calls: Vess walks away alive; Rewrite is free and once a fight |
| Chapter 14: The Surface | Built 2026-12-16: [`design/chapter-14.md`](design/chapter-14.md). Out of the hatch under a violet sky with two moons, past frost things to the Spire; the dome from outside; a pile of stones the first humans left; the big frost thing (boss). PixelLab: $0 spent |
| Chapter 15: The Spire | Built 2026-12-16: [`design/chapter-15.md`](design/chapter-15.md). The Director in three pages, three endings with their pictures, credits and back to the title. PixelLab: $0 spent. The story is complete |

## Phone base (chapter 1, done 2026-12-13)

- **Screen** (`src/screen.rs`): about 240 virtual pixels on the short side, scaled by the nearest whole number
  of real pixels, with more of the world shown along the long side; sideways or upright (from 2026-12-14). Physics follows real time, so slow phones walk at full speed.
- **Walking** (`src/nav.rs`, `src/player.rs`): tap or hold anywhere to walk there. The hero follows the shortest
  path over a 4 px grid, cutting corners where the line is clear. A cell is blocked where the hero's feet would
  overlap an object's footprint, so a bed blocks what it covers and no more (until 2026-12-14 the grid was 16 px
  and rounded every footprint up to whole tiles: Henry, "hit boxes a bit large, e.g. the bed"). Tapping a
  building walks to the nearest free spot; tapping a person or a thing walks to the nearest spot within talking
  distance on your side of them, even across a counter. Arrow keys and WASD still work. (The ring that marked
  where a walk ends is gone: Henry 2026-12-14, not needed now that taps land.)
- **Saving** (`src/save.rs`): three slots in the browser's local storage (a `saves/` folder on desktop builds);
  the game plays slot 0, which the title screen continues or starts over (the other slots are unused for now). Autosaves every 5 s while walking until areas and fights
  give it proper moments.
- **Web** (`index.html`, `web/`): installable (manifest, icon) and playable offline (a service worker keeps the
  last copy of every file). It plays held either way up (until 2026-12-14 it asked to be turned sideways).
  A full-screen button (top right, whenever the page isn't full screen: switching apps leaves it) uses the Fullscreen API and locks landscape where allowed (Android); iPhone
  Safari has no Fullscreen API, so there it explains Add to Home Screen. Hidden once full screen or installed.
- **Checks:** `cargo test` (screen fit at common sizes, pathfinding, save round trip) now runs in CI.

## Feedback round (2026-12-14)

- **Title screen** (`src/title.rs`, backdrop by `tools/art/title.py`): Hearthvale at night, the Wyrmwood on the
  hills and a faint ring across the sky; stars twinkle and wisps drift. Continue (when there is a saved game)
  and New game; a new game over a saved one asks first. Enter picks the first button.

  ![The title backdrop at 2x](images/title-backdrop.png)
- **Quest finds twinkle** (`Story::wanted`, `src/map/objects.rs` `twinkle`): something a quest sends you to
  find (the sage) has a small star blinking over it while you need it, so it can't pass for scenery (Henry
  2026-12-14). Check: `quest_finds_twinkle_while_wanted`.
- **Pip walks** (`src/follow.rs`): a PixelLab walk cycle, 6 frames in 8 directions, packed by
  `tools/art/walks.py`; Pip drops back rather than stop on someone's feet (Henry 2026-12-14: Pip slid, and stood
  on the vet). Checks: `the_walk_sheets_have_every_direction`, `pip_never_stops_on_someone`.
- **The elf is drawn like Pip** (Henry 2026-12-14: "redo elf into a 3d character like pip"): the hero is now the
  8-direction PixelLab elf (`hero_<direction>.png`) with its own walk cycle (`hero_walk.png`), on the map and in
  fights, drawn by the same code as Pip (`follow::show`). The old flat 4-direction `player.png` is only used by the
  art mocks.
- **Fights move** (`src/battle.rs`, "animation"): attackers wind up, run at their target and strike; the blow
  flashes the target white, knocks it back, throws sparks and pops the number. Water arcs and splashes, Spark
  comes down as a bolt, Guard raises a shield, potions heal in rising green, a winding-up foe trembles and glows,
  a staggered one sways under circling stars, a beaten foe blinks out, a summoned rat scurries in. All in whole
  pixels, nothing scaled or turned. Check: `every_move_is_animated` fails if a move with a blow, a heal or a
  foe's turn has no animation.
- **People** (`src/interact.rs`): a tap anywhere on a person's sprite, with a few pixels to spare for a finger,
  walks to them; when two overlap, the nearer middle wins. Things to look at are hit on their object's sprite.
  Checks: `walking_up_to_someone_stops_on_the_near_side`, `someone_behind_a_counter_is_talked_to_across_it`,
  `blocking_keeps_to_the_object`, and every person, thing and door on every map within reach from its spawn.
  Walks keep clear of doors they aren't going through (`walking_past_a_door_does_not_step_on_it`): with the
  finer grid, a walk along a street could brush a door and go in.
- **The elf** lost the dark line drawn under his feet (`tools/art/build.py` `elf`): it read as a floating black
  line. Check: `python3 tools/art/qc.py --floating` over every built texture.
- **Text shadows** are drawn behind their text (`src/font.rs`): at the same depth the shadow sometimes covered the
  letters, which made the objective line hard to read.
- **Doorways** out of rooms (`tools/art/levels.py` `Room.doorway`): a wooden frame, a stone sill, the path and
  grass outside, daylight on the floor and a woven mat, in place of a white block and a red bar.
- **The full-screen button** comes back whenever the page leaves full screen (switching apps on a phone does);
  the purse, the fight log and the fight's help button keep clear of the top-right corner for it
  (`ui::FULLSCREEN_BUTTON`).
- **Loading**: every image and sound the game can use (about 120 files, 0.8 MB; listed by `build.rs` from the
  code and the map files) loads behind the title screen, with a bar; the buttons wait for it, so nothing pops in.
- **Download size**: Bevy trimmed to the features the game uses (no scenes, picking, Bevy text, gamepads,
  post-processing or gizmos; physics without its debug drawing). 7.4 MB to 5.75 MB gzipped.
- **The wharf** at the town's pond (`tools/art/wharf.py`): a plank walk from the end of the path out over the
  water, with posts, ripples and its shadow on the water, walked on to its end (`the_wharf_walks_out_over_the_pond`).
  It replaced a small jetty sprite that sat on the grass short of the water. Check: `scenes.py` flags a jetty, wharf
  or bridge whose far end isn't over water. It flags the burning town's jetty (a later chapter's mock): fix when
  that chapter is built.
- **Walking**: the hero's walking collider is the room routes leave round things (`nav::ROUTE_ROOM`), so a planned
  walk never catches on a corner and stops short (`routes_keep_the_feet_off_whatever_they_pass`).

## Chapter 1 (done 2026-12-13)

See [`design/chapter-1.md`](design/chapter-1.md): the walk through, the town's layout rules, rooms, fights and the
checks that keep them right. The first town map (one layout shared with the mock screen) was replaced: it was too
crowded to walk along the street.

## Sources

- Original brief: "Game brief [WIP].docx" (2012) in the shared RPG Drive folder. Its text is quoted in
  [`design/original-brief.md`](design/original-brief.md).
- The 2010 MonoGame version (`meringu/RPG2010`) has auto-joining paths and fences, doors between maps, NPCs,
  followers and pathfinding.
- The shared Drive folder also has 2012 art that never reached either repo. Step 2 brought in the hero,
  eyeball, rock, rock house, water, cobblestone, cliffs and item icons (originals in `art/2012`). The path
  and fence tiles stay on Drive; step 3 redraws them as LDtk auto-tiles.

## Current art

![Current art at 3x: 2022 above, 2010 below](images/current-art.png)
