# Chapter 11: The Undercroft

Area 11 in [brief §8](brief.md#8-world-map-and-areas), the Discards' hub of Act 3: "a shop, side quests and the cows". About 8
minutes, one optional fight. It starts at the ring's hatch (the east end) and ends at a second hatch, at the end of the camp's north
tunnel, which Seven opens on the way down to the Vats; the goal then reads "More of the story is on its way (down the hatch to the
Vats)", which is where the Vats pick up.

![The Undercroft](../images/undercroft-map.png)

## The walk through

| Step | Where | What the player does | Goal line |
|---|---|---|---|
| 1 | The ring | The hatch, open since the sentry fell, is now the way down (a ladder, `under_hatch`) | Go down the hatch (the east end) |
| 2 | The camp | Arrive: warm bulbs, sheet-metal teepees, four-eyed cows, people with faces you know | Talk to the elder by the fire (the Discards' camp) |
| 3 | The fire | Elder Nine: the Discards are what the Curators put down; the Threshold Test from the other side; Template B; Hilde is in row nine; a Curator in grey feeds the camp | Find the Curator in grey (the camp's east end) |
| 4 | The east lamp | Seven: he typed the name in the margin, he wore the telescope smooth, he names every iteration; the Vats' hatch reads a Curator's hand and logs it; he comes with you | Open the hatch down to the Vats (the end of the north tunnel) |
| 5 | The north tunnel | Look at the hatch with Seven beside it: his hand opens it on cold teal light (`vats_hatch_open` over the shut `vats_hatch`) | More of the story is on its way (down the hatch to the Vats) |

Optional, in any order: **Tally's stall** (a shop: scrap blade +3 attack for 60 gold, tarp coat +12 health for 50, bought as at Smith
Harl's), **the cows** (three to look at; Pip: "Vet Hollis said four eyes was perfectly normal"), a teepee, the fire, the hay, and
**Wick's calf**: Wick asks you to find Clover, lost up the north tunnel; the `strays` fight (two failed clones and a clone blob) is
in the way, then Clover follows you out (`calf_found`: she moves from the tunnel to the camp) and Wick pays 40 gold.

## Decisions

- **The ring's hatch is an exit now.** Chapter 10's "More of the story is on its way (down the hatch)" became "Go down the hatch": the
  exit `under_hatch` sits on the hatch (its look spot above it), shut until `hatch_open` (`Story::road_closed`).
- **Seven joins in the story, not in fights.** After he speaks, `seven` leaves the east lamp and `seven_door` stands in the tunnel by the
  hatch; the party in fights stays you and Pip. Making Seven a third fighter is a battle-system change (call).
- **The shop is the Hearthvale shop.** `Story::trader` is `Story::smith` again: a choice of `Step::Buy`, now with gear that names who
  sells it (`scrap`, `coat`); `max_hp` and `attack` count them.
- **The Undercroft is dark.** Like the mine: a dark sheet over everything, clear round each lamp (named `lantern`, so the existing check
  covers them) and the oil drum's fire, so whoever stands in a light is lit. The warm place after the purge is warm only where it is lit.
- **No new art by PixelLab.** Seven, the three Discards, the teepees, the stall, the cows and the clones were drawn in batch 6; the
  Vats' hatch (`tools/art/undercroft.py`) and the fight backdrop (`backdrops.py under`) are drawn in code.
- **The Threshold Test is told twice.** The ring's console is the Curators' view (frightened, not curious); the elder's is the Discards': a
  town raised, the forest forbidden, whoever crossed reset, and Template B first every time.
- **Fights.** `FIGHTS` is 35 long: `strays` (failed clone 62 hp weak to strikes, clone blob 70 hp weak to water, a second clone; a WAIL
  that shows a turn ahead) is an optional trash fight; it is not a boss, so it wanders its spot in the north tunnel.

## How it's built

- `tools/art/levels.py` `undercroft()` (40 by 24 tiles, dark, a north tunnel five cells wide) and the ring's new exit (`ring()`);
  `tools/art/undercroft.py` (the Vats' hatch, shut and open); `tools/art/backdrops.py` `under()`.
- `src/story.rs`: the goal chain, `arrive("undercroft")`, `undercroft()` looks, `elder`, `trader`, `kid`, `seven`, the calf and Seven's
  stand-ins in `talk`, `present` (`seven`, `seven_door`, `calf`, `calf_home`, `vats_hatch_open`), `road_closed("under_hatch")`, `lost` (the
  Undercroft is kept), `Step::Buy` (Tally's lines), gear. `src/battle/rules.rs`: `strays`. `src/battle.rs`: the Undercroft backdrop.
- `src/runner/ch11.rs`: the script from `ring-end`, checkpoints `undercroft`, `elder`, `strays`, `seven`, `undercroft-end`.

## Checks

All earlier checks still run. New: the goal chain from the ring's hatch to the Vats' hatch (a player who only reads it ends there), `under_hatch`
shut until the hatch is open and open both ways after, Seven at his lamp until he speaks and at the hatch after, the calf in the tunnel until found and with
the cows after, the Vats' hatch open only after Seven's hand and still open after a reload, a save at every checkpoint loads back,
and every class wins the strays at the level the story has by then.

## Test results

`heavy cargo test`: 95 pass (runner about 2 s of 12 s), clippy clean. Browser smoke (ONLY the 9 new states + ring-hatch): all pass, 544 s (sideways and upright). PixelLab: $0 spent, balance $6.678 (first and last).

## Open calls

- **Seven is not a third fighter** (lean: keep until a battle-system pass; he is in the story from here on).
- **The Vats' hatch is drawn from the ring's** (lean: keep, its teal ring and cold light tell them apart).
- **Level 8's upgrade pair is still not given** (carried over).
- **Gold is plenty by now, so the shop's prices are guesses** (lean: keep, watch what the player has at the Undercroft).
