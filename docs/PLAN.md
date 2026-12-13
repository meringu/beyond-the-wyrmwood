# Plan: from prototype to full game

The game is **Beyond the Wyrmwood**, at https://beyond-the-wyrmwood.henare.dev.

Goal: a complete RPG of about 4 hours that plays well on a phone and in a desktop browser, built on this Bevy
codebase.

**How we work (from 2026-12-13):** the game is built chapter by chapter, one area per chapter in the
[brief's order](design/brief.md#8-world-map-and-areas), and it is playable from the start: every push to `main` publishes
to the site, so each chapter grows a game you can already play on a phone. There are no sign-off gates; art is
reworked whenever playing shows it needs it. Every piece of feedback becomes a check (in `tools/art/qc.py`,
`tools/art/scenes.py` or the game's tests) that covers what already exists as well as what comes next.

| Track | Status |
|---|---|
| Brief | [`design/brief.md`](design/brief.md), approved 2026-12-12 |
| Art direction | [`design/art-direction.md`](design/art-direction.md): palette, rules, a mock per area (§6–14) |
| Art | Areas 1–14 drawn; to do: the Spire, walk cycles, combat frames, items, portraits, interface. Drawn as chapters need them |
| Chapter 1: Hearthvale | In progress. Done: phone base, the town map (below). Next: doors into buildings, talking (needs a pixel font), a first quest, a first fight with the training dummy |
| Chapters 2–15 | One area each, in order |

## Phone base (chapter 1, done 2026-12-13)

- **Screen** (`src/screen.rs`): at least 480×270 virtual pixels, scaled by the largest whole number of real
  pixels that fits, with more of the world shown to fill the screen. Physics follows real time, so slow phones walk at full speed.
- **Walking** (`src/nav.rs`, `src/player.rs`): tap or hold anywhere to walk there. The hero follows the shortest
  path over a 16 px grid that the map fills from its objects' footprints, cutting corners where the line is clear.
  Tapping a building walks to the nearest free spot; a small ring marks where the walk ends. Arrow keys and WASD
  still work.
- **Saving** (`src/save.rs`): three slots in the browser's local storage (a `saves/` folder on desktop builds);
  slot 0 until the title screen adds a slot picker. Autosaves every 5 s while walking until areas and fights
  give it proper moments.
- **Web** (`index.html`, `web/`): installable (manifest, icon) and playable offline (a service worker keeps the
  last copy of every file). Held upright on a phone, the page asks to be turned sideways.
- **Checks:** `cargo test` (screen fit at common sizes, pathfinding, save round trip) now runs in CI.

## Town map (chapter 1, done 2026-12-13)

![Hearthvale as the game draws it](images/hearthvale-map.png)

- **One layout for mock and game:** `hearthvale()` in `tools/art/scenes.py` builds the mock screen, and with an
  offset and a bigger size the game's town (48×30 tiles): the mock's street in the middle of a clearing, a round
  pond, and woods that thicken towards the edge. The street runs off the map west and east, the mine road north.
- **Export:** `python3 tools/art/maps.py` runs the mock's checks (paths, water, overlapping bases) and fails on any
  problem, then writes `assets/maps/hearthvale/ground.png` (the ground as one image),
  `assets/maps/hearthvale.json` (objects with the ground they block, door spots, people, blocked water cells,
  the hero's start) and `docs/images/hearthvale-map.png`.
- **Game** (`src/map.rs`, `src/map/`): reads the JSON built into the game. A building blocks its lower half, a
  tree its trunk, a prop its base; water blocks whole cells. Townsfolk stand where the mock has them. Saves from
  the old random map that land off the new one start again at the hero's spot on the street.
- **Checks:** `cargo test` checks the file matches the map size, every sprite it names exists, and the hero
  starts on open ground.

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
