# Plan: from prototype to full game

The game is **Beyond the Wyrmwood**, at https://beyond-the-wyrmwood.henare.dev.

Goal: a complete RPG of about 4 hours that plays well on a phone and in a desktop browser, built on this Bevy
codebase. Each step ends at a checkpoint where Henry reviews the work before the next step starts.

| # | Step | Output | Status |
|---|------|--------|--------|
| 1 | Game design brief | [`design/brief.md`](design/brief.md) | Done: approved 2026-12-12 |
| 2 | Art direction | [`design/art-direction.md`](design/art-direction.md): the palette, current sprites recoloured to it, a mood image per area, size rules | **Waiting for checkpoint 2** |
| 3 | Full art | Tilesets, characters, enemies, items and interface in batches, with a mock screen per area | Areas 1–14 drawn (art direction §6–14); next: the Spire, then animation, items, portraits and interface |
| 4 | First level | Phone-ready base (touch, scaling, saving), paths, doors, dialogue, quests and combat, all in Hearthvale | Not started |
| 5 | Rest of the game | One act at a time, each with a playable build | Not started |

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
