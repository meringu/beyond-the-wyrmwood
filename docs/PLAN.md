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
| Chapter 1: Hearthvale | Next. Phone base (touch, scaling, saving), the town map from the mock, paths and doors, talking, a first quest, a first fight with the training dummy |
| Chapters 2–15 | One area each, in order |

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
