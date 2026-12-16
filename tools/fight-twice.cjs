// Two fights in a row, the way a player gets them: a new game from the title, the training dummy (started from a
// talk, its win lines after it), then the rats job and the cellar's first rat (tapped on the map). Fails on a
// freeze (a fight screen with no fight on it for 10 s, a tap that starts nothing), a page error or a panic.
// Sideways, then upright. Henry 2026-12-16: "I fought the training dummy fine, but froze again on the second
// fight? The rat."
//
// A SLOW MANUAL CHECK, not part of routine runs: about 25 minutes per orientation under the software GPU (the rat
// froze at 1540 s sideways before the fix). The same bug is covered in seconds by battle.rs's tests
// (a_fight_after_a_fight_stays_open, fights_back_to_back_each_open_once); run this only when how fights start or
// end in play changes.
//
//   heavy trunk build --release --dist /tmp/bw-dist
//   heavy node tools/fight-twice.cjs /tmp/bw-dist [out-dir] [class 1-3]
//
// It is tools/playtest.cjs's full playthrough (FULL=1), stopped after the first rat (STOP=rats_1).
const { spawnSync } = require("child_process");
const path = require("path");

const dist = process.argv[2] || "/tmp/bw-dist";
const out = process.argv[3] || "/tmp/fight-twice";
const cls = process.argv[4] || "2";
let failed = false;
for (const [label, upright] of [["sideways", ""], ["upright", "1"]]) {
  const t = Date.now();
  const env = { ...process.env, FULL: "1", STOP: "rats_1", FROM: "", UPRIGHT: upright };
  if (!upright) delete env.UPRIGHT;
  const r = spawnSync("node", [path.join(__dirname, "playtest.cjs"), dist, `${out}/${label}`, cls], { env, stdio: "inherit" });
  const secs = ((Date.now() - t) / 1000).toFixed(0);
  console.log(`fight-twice ${label}: ${r.status === 0 ? "ok" : "FAILED"} in ${secs} s`);
  if (r.status !== 0) failed = true;
}
process.exit(failed ? 1 : 0);
