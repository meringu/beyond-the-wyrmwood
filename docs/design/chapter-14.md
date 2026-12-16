# Chapter 14: The Surface

Area 14 in [brief §8](brief.md#8-world-map-and-areas). About 5 minutes. It starts at the hatch over the Archive's lift and ends at the Spire's open door.

![The Surface](../images/surface-map.png)

| Step | Where | What the player does |
|---|---|---|
| 1 | The hatch | Climbs out: the first real sky, as a full-screen picture. Mum holds Dad's log up to see it |
| 2 | South | Looks at the dome from outside, the burnt town a black patch in it (optional) |
| 3 | North-west, off the trail | A pile of stones with two handprints and an arrow pointing at the hills (optional; the hidden ending needs it) |
| 4 | The trail | Two optional fights with frost things |
| 5 | Before the Spire | The big frost thing (boss), then Vess's badge on the door |

**The big frost thing**: 320 health, defence 3, weak to a plain strike. BLIZZARD hits both of you, ICE CRUSH one, REFREEZE mends 26 unless it is staggered or rewritten first. Beaten, it digs itself down into the frost.

**Decisions.** The map is in daylight-grey frost, not dark: the sky is shown once, as a picture. Seven's flask has frozen and is still a full rest. Blacking out from here on wakes you at the hatch. No PixelLab: the dome, the stones, the Spire and the sky are drawn by `tools/art/surface.py`.

Built in `levels.py` `surface()`, `story.rs` `surface`, `rules.rs` `frost_pair`, `frost_pack`, `frost_big`, `src/runner/ch14.rs`.
