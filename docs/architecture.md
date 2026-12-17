# Architecture

A Bevy game in Rust, built for the web with [trunk](https://trunkrs.dev). No server: the game is files on GitHub Pages, and the save stays in
the player's browser.

## The code

| File | What it holds |
|---|---|
| `src/main.rs` | The app, its plugins, and the mode the game is in (title, walking, talking, fighting, credits) |
| `src/story.rs` | The whole story: what's said, looked at and fought, the flags, the goal line, levels and items |
| `src/map.rs`, `src/map/` | Loading one map at a time (`data.rs` reads it, `objects.rs` puts it on screen) |
| `src/player.rs`, `nav.rs`, `follow.rs` | Walking the hero, the walking grid, and Pip behind you |
| `src/interact.rs` | What a tap or the action key is aimed at |
| `src/keys.rs` | The keys, and whether a finger, mouse or keyboard was used last |
| `src/talk.rs` | Talks and choices |
| `src/battle.rs`, `src/battle/rules.rs` | Fights: the screen, and the rules apart from it |
| `src/screen.rs`, `ui.rs`, `font.rs`, `z.rs` | The virtual screen, the interface, the pixel font, what is in front of what |
| `src/title.rs`, `credits.rs`, `music.rs` | The title, the end, the theme |
| `src/save.rs`, `preload.rs`, `build.rs` | The save, and loading everything up front |
| `src/runner.rs`, `src/runner/`, `src/live.rs`, `src/debug.rs` | Tests |
| `assets/` | Everything the game loads. `textures` and `maps` are made by `tools/art/make.py` ([art.md](art.md)) |
| `web/`, `index.html` | The page, its icons, and the worker that keeps it playable offline |

## Decisions

### The screen

The short side of the window shows about 240 virtual pixels (15 tiles), scaled by the whole number that comes closest, and the long side
shows as much of the world as fits. Whole numbers keep every pixel square and the same size. Working from the short side makes them the same size
whichever way a phone is held: sideways a Pixel 7 shows 566×236, upright 236×566. Aiming for much more than 240 makes a phone's picture too
small. What is left over, less than one scale step, is an ink border.

The camera moves in whole screen pixels, so the world doesn't shimmer as you walk. The interface is drawn in the same virtual pixels, hung off the
camera.

### What is in front

Depth comes from the feet: lower on the screen is nearer (`z::depth`). People, things and pictures laid over others all follow it. Two exceptions: smoke and
anything flying is in front of everyone, and the dark on underground maps is over everything in the world, so people are lit as the
ground they stand on is.

### Walking

The grid's cells are 4 px, a quarter of a tile, so a bed blocks about what it looks like. A cell is blocked where the hero's feet would
overlap something solid, and a route only has to keep its middle line on open cells. The hero's collider is a little smaller than that
(`ROUTE_ROOM`), so a planned walk never catches on a corner, and a gap one tile wide is always open. Routes keep clear of doors you didn't tap.

### Taps

You tap pictures, not points: anywhere on a person or a thing, with a few pixels to spare for a finger, means that person or thing. Where two overlap, the one
in front wins. Three things follow:

- A picture laid over another (an open door over a shut one, a light going out) is listed among a map's people, so the story can show and
  hide it, but it isn't someone and never takes a tap (`Story::overlay`).
- An open way is a door: tapping the opening goes through it, wherever its doorstep is.
- Tests tap each thing where it is drawn, on every map, and check what the tap was taken for.

### Pip

Pip walks the trail your feet leave, a step behind, and never through you or anyone you're talking to. Pip keeps your pace so your legs keep time, and trots
when left behind. A scene can stand Pip somewhere, such as behind the bush with you.

### The story

The story is flags and lists of steps. A talk is a list of `Step`s: say a line, set a flag, give something, show a picture, start a fight. `Story` is the whole state,
nothing about the story is kept anywhere else, and it is what gets saved. People, foes and roads on a map ask the story whether they are there or open.

The goal line is worked out from the flags (`Story::goal`) rather than remembered, so it can't disagree with what has happened.

The burnt town is a map of its own. Once the purge has come, every door to Hearthvale leads there (`Story::destination`), and the places it took are
out of the story (`Story::lost`).

Areas are numbered in the code (`ch1` to `ch15`, flags like `ch7_done`). The player never sees the numbers. Flags are in saves, so renaming one
needs a new save version.

### Fights

The rules (`rules.rs`) know nothing of the screen. A turn gives a list of beats, each a line of what happened and everyone's health after it, and the screen plays
them. So fights can be tested, and won, with no screen.

The opening line waits for a tap, because it says what the fight is about. Other lines go by themselves, or sooner on a tap. A tap in the first moment of a
fight is ignored: it was the second half of a double tap on the foe.

### Saves

The game saves on every change of map, after fights, and every few seconds while you walk. One save, with a version number: a save from another version starts
afresh, so there is no code for old saves. The goal line is worked out again on loading, so a reworded one reads as it does now. After an ending the save is still where
it was before the last choice, to go back for another. A save from a newer game than this copy of the page is never written over.

### Loading and offline

`build.rs` lists every picture and sound named in the code or a map, and the title screen loads them all, so nothing pops in later. After one visit the game plays
offline: `web/sw.js` keeps each file it fetches and uses the kept one only without a network. It asks the server every time, so nobody plays an older game than
their save was made with.

### Maps from code

Maps are written in Python (`tools/art/levels.py`), not drawn in an editor, so roads, walls and room to walk are checked when they are made and a new look reaches every map at
once.

## Testing

`cargo test` plays the whole story several times, in seconds. A change that breaks any of it says where.

1. **The story runner** (`src/runner.rs`): the story from New game to the endings, as each class, with no screen. It runs the code the game runs
   (`Story::apply`, `rules::finish`, the maps' doors and walking grid).
2. **Played by taps, and by keys** (`src/live.rs`): the same scripts drive the real app, all but the window, graphics card and sound, with time stepped by
   hand. It finds what the first can't: pictures over pictures, a foe in the way, a tap that leaks from a talk into a walk.
3. **The smoke test** (`tools/smoke.cjs`): loads saved moments in a phone-sized browser and takes screenshots. For looks, not logic.

```
cargo test                                          # everything
cargo test by_taps                                  # only the game by taps (by_keys: the keyboard); FROM=<checkpoint>, TRACE=1 with -- --nocapture
SCRIPT=1 cargo test the_story_plays_through -- --nocapture   # prints every line of the game in order, to read

trunk build --release --dist /tmp/bw-dist           # then, after cargo test has written the saves:
ONLY=golem-beaten node tools/smoke.cjs /tmp/bw-dist /tmp/smoke 2
```

A failure by taps says the area, the class, what the script was doing, the map and goal, and what the last tap was taken for. It can't hang: an action has 240
seconds of game time and six taps, a fight 80 turns. Through a software GPU a smoke state takes about 45 seconds, so run the few you need.

### What is checked on every step

| What | How |
|---|---|
| The goal line names something there and reachable | Every goal line must match a row of some area's `goals` (by its start), and what the row names (a person present, a thing, a foe left, a door, a map) must be on a map you can reach by open roads now. The goal line must also be what `Story::goal` works out, or a reload would change it. |
| Whoever speaks is there | Every line's speaker is on the map now (`speakers` table: the name on the line, and the people on the maps it can be), or is Pip walking with you. |
| Every name a line uses exists | `every_name_a_line_uses_exists`: every capitalised name inside a line in `src/story.rs` must be in some area's `mentions`, as a person on a map, a map, a thing, a fight, a flag, an ordinary `Word`, or `Absent` on purpose with the reason. |
| Roads both ways | Every door walked through has its door back on the other side, open, and the hero can walk to it from where they arrive (a door to Hearthvale leads to the burnt town once the purge has come: `Story::destination`; places the purge took out of the story, `Story::lost`, need not stay reachable). At every checkpoint: every map reached so far is still reachable, home is reachable from each, and every open door on every reachable map has a walkable door back. |
| Nobody vanishes | Everyone present on the map has a picture, and a picture from each of the eight sides a tap can turn them to. Every foe has a picture. |
| Bosses stay or go | Each boss is a row in some area's `bosses`: either `remains` (a person on the map, present exactly from the win on: the Boar Chief in its den, the drone) or `leaves` (words the win must say: "slides into the water"). A beaten boss never still stands on its map. `every_boss_stays_or_goes` fails for a boss (a foe that doesn't wander) with no row. |
| Saves round-trip | On arriving on every map, at every checkpoint and every `reload()`: the save loads back as the same story, on the same map, on free ground near where it was saved. |
| Fights are winnable | Every fight in a script is played sensibly (`Fight::sensible`: guard the big moves, drink when low, the class's combo) as each of the three classes, carrying health and potions from the fight before. A lost fight fails the run (except the duel with Pip, which is friendly). |

### Adding an area

Write `src/runner/chN.rs` with an `AREA` (copy a neighbour), and add it to `AREAS` in `src/runner.rs`. Its `play` starts where the one
before ended and goes through the area as a player would who only reads the goal line.

Every method returns the run, so beats chain: `r.talk("oswin").said("river stopped").goal("Clear the crabs ...");`

Doing:

| Call | Does |
|---|---|
| `go(door)` | Walk to a door (a road's end, a ladder) on this map and through it. Fails if it's closed or can't be walked to. Plays the arrival lines. |
| `travel(map)` | Walk to a map by open roads, door by door (`go` each). |
| `bump(door)` | Walk into a closed door: hear why, step back. Fails if it's open. (Closed roads can do things: the north guard reads the permit.) |
| `talk(who)` | Walk up to someone on this map (a person id from the map file) and talk to them. They must be present. |
| `look(thing)` | Walk up to a thing on this map and look at it (a look can start a fight: the dummy, the duel). |
| `fight(foe)` | Walk into a foe on this map and win. |
| `pick(&[labels])` | Answer the next choices: each label is the start of an option (`"{class}"` is the run's class). Unanswered choices take the first option (as the shop does: buy the first thing). |
| `reload()` | Save, reload, Continue: the same game on the same map (the map's arrival words play, as on Continue). |
| `checkpoint(name)` | Name this moment: runs can start here (`Run::at(name, class)`), the smoke test can load it. Names are unique across the story. |

Asserting:

| Call | Asserts |
|---|---|
| `goal(text)` | The goal line reads exactly this. Check it after every beat that changes it. |
| `said(part)` | A line heard in the last action contains this. |
| `has(&[flags])` / `lacks(&[flags])` | Story flags set / not yet set. |
| `on(map)` | The hero is on this map. |
| `present(map, who, bool)` | Someone stands on a map, or doesn't (the feast's guests, a boss's remains, a pickup). |
| `foe(id, bool)` | A foe still stands on this map, or doesn't. |
| `moving(map, what, bool)` / `flowing(map, bool)` | A map's animation (`animations` in its file) moves or stands still; a river runs or lies still. Assert both sides of every story flag that switches one. |
| `pip(bool)` | Pip walks with you here, or doesn't. |
| `expect(what, \|story\| ...)` | Anything else, about the story. |

Also: `Run::at("golem-beaten", Class::Mage)` starts a run at a checkpoint (to try something from there in a test of
your own), `Run::load(json, class)` from a save.

A script covers:

- **Every beat the area has**: each person talked to at each stage that changes what they say, each thing looked at,
  each fight, each door and road (open and, where the story shuts it, `bump`ed shut), each pickup.
- **The goal line after every beat** that changes it (`goal`), and a row in `goals` for every new goal line.
- **Every new map**: arrive on it (`go`), which also round-trips a save there, and a `checkpoint` on it for the smoke
  test.
- **Every story flag that changes the world**: assert both sides (`present`, `moving`, `flowing`, `foe`, `pip`,
  `bump`), before and after.
- **Every boss**: a `bosses` row; after the win, its remains talked to or looked at, then `reload()`, and still there
  (`present`); or the leaving words (`said`).
- **A `reload()`** at least once in each new map, and right after anything a reload could lose (a road opened, a
  boss beaten, a scene staged).
- **New speakers and names**: a `speakers` row for everyone who speaks; a `mentions` row for every capitalised name
  the area's lines use (the test lists any that are missing).
- **Checkpoints** at the start of the area, on each new map, before and after each boss, and at the end (the next
  area starts from the last one).

### Smoke states

`tools/smoke-states.json` lists the moments: `{"name": "golem-beaten", "checkpoint": "golem-beaten", "do": "talk:drone"}`.

- `checkpoint`: one a script reaches. `cargo test` writes its save, as each class, to `target/smoke-saves/<Class>/<name>.json`.
- `do`: `talk:<person>`, `look:<thing>` or `fight:<foe>` on that map, with no walking (`src/debug.rs`, on when the address ends in `#test`).
- `shots`: `[1, 4]` also takes a screenshot after the 1st and 4th tap of the talk.

A test fails until every map has a state, every boss a state that fights it, and every boss's remains a state that talks to them.

## Publishing

A push to `main` runs Clippy and the tests, and builds and publishes the game to GitHub Pages (`.github/workflows`).
