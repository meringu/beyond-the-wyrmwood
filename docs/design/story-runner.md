# The story runner and the smoke test

How the game's story is tested, and what a new area adds. Three parts:

1. **The story runner** (`src/runner.rs`, in `cargo test`, a few seconds): plays the whole story headlessly, as each
   class, from a new game to the end, with no renderer. It drives the same code the game runs (`Story::apply` for
   every step of a talk, `battle::rules::finish` for the end of every fight, the maps' doors and walking grid) and
   checks, on every step, what must always hold.
2. **The game played by taps** (`src/live.rs`, also in `cargo test`, about 10 seconds each): the same scripts drive
   the real app, every plugin but the window, the graphics card and the sound, from New game to the last ending.
3. **The smoke test** (`tools/playtest.cjs`, about 20 minutes for the 27 states of chapters 1–5, 34 with chapter 6 under the pod's
   software GPU, about 45 s a state; `ONLY=` a few states for a new area's look): loads named saved states in a phone-sized browser,
   screenshots each sideways and upright, does one thing there (talk, look, fight), and fails on a crash, a page
   error or a view that doesn't fill the window. The saves come from the runner.

The old browser playthrough (`FULL=1`, about an hour, chapters 1 to 5 only) is replaced by the second part; only
`tools/fight-twice.cjs` still uses it.

## The game played by taps

`the_game_is_finished_by_taps_*` in `src/runner.rs`: the Fighter and the Rogue sideways, the Mage upright. Time is stepped
by hand (20 frames a game second), so 40 minutes of play take about 10 seconds. A finger goes down at a point of the
window on the picture of the person, thing, door or foe the script names; the hero walks there; the talk is tapped through
line by line, choices and fight buttons are tapped where they are drawn, and `reload()` opens the app afresh on its save.
It finds what the runner can't, because the runner only works the story out: pictures over pictures, a foe standing in the
way, a tap that leaks from a talk into a walk.

- **It can't hang.** An action has 240 seconds of game time and six taps on its target; a fight has 80 turns.
- **A failure is two lines**: the area, class, what the script was doing, the map and goal, what went wrong, then where the
  hero stood and what the last tap was taken for.
- `cargo test by_taps` runs just these. `FROM=<checkpoint>` starts at a checkpoint (a second or so), `TRACE=1` with
  `-- --nocapture` prints every action.
- A foe in the way is walked round if there is room and fought if there isn't, so a script can't look at something behind a
  foe before the fight: the real game wouldn't let a player do it either.

## What the runner checks by itself, on every step

| What | How |
|---|---|
| The goal line names something there and reachable | Every goal line must match a row of some area's `goals` (by its start), and what the row names (a person present, a thing, a foe left, a door, a map) must be on a map you can reach by open roads now. The goal line must also be what `Story::goal` works out, or a reload would change it. |
| Whoever speaks is there | Every line's speaker is on the map now (`speakers` table: the name on the line, and the people on the maps it can be), or is Pip walking with you. |
| Every name a line uses exists | `every_name_a_line_uses_exists`: every capitalised name inside a line in `src/story.rs` (and `src/story/*.rs`) must be in some area's `mentions`, as a person on a map, a map, a thing, a fight, a flag, an ordinary `Word`, or `Absent` on purpose with the reason. |
| Roads both ways | Every door walked through has its door back on the other side, open, and the hero can walk to it from where they arrive (a door to Hearthvale leads to the burnt town once the purge has come: `Story::destination`; places the purge took out of the story, `Story::lost`, need not stay reachable). At every checkpoint: every map reached so far is still reachable, home is reachable from each, and every open door on every reachable map has a walkable door back. |
| Nobody vanishes | Everyone present on the map has a picture, and a picture from each of the eight sides a tap can turn them to (Henry 2026-12-15: talking to the beaten golem made it disappear). Every foe has a picture. |
| Bosses stay or go | Each boss is a row in some area's `bosses`: either `remains` (a person on the map, present exactly from the win on: the Boar Chief in its den, the drone) or `leaves` (words the win must say: "slides into the water"). A beaten boss never still stands on its map. `every_boss_stays_or_goes` fails for a boss (a foe that doesn't wander) with no row. |
| Saves round-trip | On arriving on every map, at every checkpoint and every `reload()`: the save loads back as the same story, on the same map, on free ground near where it was saved. |
| Fights are winnable | Every fight in a script is played sensibly (`Fight::sensible`: guard the big moves, drink when low, the class's combo) as each of the three classes, carrying health and potions from the fight before. A lost fight fails the run (except the duel with Pip, which is friendly). |

## Adding an area's script

One file, `src/runner/chN.rs`, and one line in `src/runner.rs`. Copy `src/runner/ch5.rs` for the shape.

1. **Write `src/runner/chN.rs`** with `pub const AREA: Area = Area { name: "chN", play, goals, bosses, speakers, mentions }`.
2. **Register it**: add `mod chN;` beside the others in `src/runner.rs` and `&chN::AREA` at the end of `AREAS`.
3. **`play`** starts where the previous area's script ended (the last checkpoint of chN-1: for ch6, `act-one-end`, at
   home after Dad's talk) and walks the area through to its end, the way a player who only reads the goal line
   would. Assert each beat as you go.
4. **Run** `heavy cargo test runner` (seconds). A failure names the area, the class, what the script was doing, the map
   and the goal line.

### The script API (`Run`)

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

### What a script must cover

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

## The smoke states

`tools/smoke-states.json` is a list of states for the browser to load:

```json
{"name": "golem-beaten", "checkpoint": "golem-beaten", "do": "talk:drone"}
```

- `name`: the screenshots' name (unique).
- `checkpoint`: a checkpoint some script reaches; `cargo test runner` writes its save, as each class, to
  `target/smoke-saves/<Class>/<name>.json` (`SMOKE_SAVES` to put them elsewhere).
- `do` (optional): `talk:<person>`, `look:<thing>` or `fight:<foe>` on that map, done through the `#test` order hook
  (`src/debug.rs`) without walking. The first state reloads the page and Continues; the rest load in place (the
  `load` order), which is much quicker. A talk with many lines (Wenna's test) costs a minute or more: prefer a look. A talk is screenshot open and again after it ends (who was talked to must still be
  on screen); a fight is screenshot at its opening.

- `shots` (optional, with a `talk:`/`look:`): `[1, 4]` also screenshots after the 1st and 4th tap through the talk, for
  what shows mid-talk (the corridor's flashes are a picture behind the words, `Step::Flash`).

`smoke_states_come_from_the_scripts` fails until every map has a state, every boss a state that fights it, and every
boss's remains a state that talks to them. Each area adds: its new maps, each boss's fight and its aftermath, and
any key scene (a staged event, an animation the story switches on).

Running it (one heavy job at a time):

```
heavy cargo test runner
heavy trunk build --release --dist /tmp/bw-dist
heavy node tools/playtest.cjs /tmp/bw-dist /tmp/smoke 2     # class 1-3; ONLY=name,name for a few
```

Look at the screenshots of the new states (`/tmp/smoke/NN-<name>-sideways.png`, `-upright.png`, `-talk-...`), both
ways up.
