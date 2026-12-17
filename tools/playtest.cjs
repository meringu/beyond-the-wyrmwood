// The browser test. By default a SMOKE test (minutes): it loads named saved states (tools/smoke-states.json: each
// area, each boss, key scenes), screenshots each sideways and upright, does the state's "do" (talk to someone, look
// at something, start a fight) and screenshots that, and fails on a crash, a page error or a view that doesn't fill
// the window. The story itself is played headlessly by the story runner in `cargo test` (src/runner.rs), which also
// writes the saves this loads.
//
//   heavy cargo test runner                    writes target/smoke-saves/<Class>/<state>.json
//   heavy trunk build --release --dist /tmp/bw-dist
//   heavy node tools/playtest.cjs /tmp/bw-dist [out-dir] [class 1-3]
//   ONLY=golem-beaten,feast node tools/playtest.cjs ...   just these states
//   SAVES=dir node tools/playtest.cjs ...                 saves from elsewhere (default target/smoke-saves/<Class>)
//   DSF=3 node tools/playtest.cjs ...                     a 3x phone screen (the smoke test's default is 2x, a phone
//                                                         too, and about three times quicker under a software GPU)
//   TIMES=1 node tools/playtest.cjs ...                   log how long each turn and screenshot takes
//   RELOAD=1 node tools/playtest.cjs ...                  reload the page for every state (slower; normally only the
//                                                         first state reloads, the rest load in place through the
//                                                         #test "load" order)
//
// A state may have "shots": [1, 3]: screenshots (both ways up) after the 1st and 3rd tap of its talk, for what shows
// mid-talk (the corridor's flashes are a picture behind the words).
//
// (The whole game is played by taps in `cargo test by_taps`, in seconds: src/live.rs.)
// FULL=1 plays the old way (about an hour): stages 1 to 5 from the title, tapping like a player. Only when shared
// code (walking, the battle screen, Pip, the HUD, the camera) changed, and once at the very end.
//   FULL=1 FROM=cellar node tools/playtest.cjs ...   starts from a save in the inn with the rats job taken
//   FULL=1 FROM=fields node tools/playtest.cjs ...   starts from a save at the east gate, Pip just joined (chapter 2)
//   FULL=1 FROM=woods node tools/playtest.cjs ...    starts from a save in the Fields by the road east, chapter 2 done
//   FULL=1 FROM=den node tools/playtest.cjs ...      starts in the Boar Chief's den, every boar beaten: the walk home
//   FULL=1 FROM=river node tools/playtest.cjs ...    starts in the inn at the start of chapter 4, the letter for the mill given
//   FULL=1 FROM=mine node tools/playtest.cjs ...     starts in the inn at the end of chapter 4 (level 6, both upgrades): chapter 5
//   FULL=1 UPRIGHT=1 node tools/playtest.cjs ...     plays with the phone held upright
//   FULL=1 STOP=rats_1 node tools/playtest.cjs ...   stops after that cellar fight (tools/fight-twice.cjs)
//
// A tap that doesn't start what it should (a talk, a fight) is tried again, as a player would, and logged.
//
// The game is opened with #test, which makes it write where the camera and hero are to local storage, and take
// orders from it (src/debug.rs); taps are aimed from that. Exits non-zero if a state breaks or the story can't be
// finished.
const { chromium } = require("playwright");
const http = require("http");
const fs = require("fs");
const path = require("path");

const dist = process.argv[2] || "/tmp/bw-dist";
const out = process.argv[3] || "/tmp/playtest";
const classKey = process.argv[4] || "2";
fs.mkdirSync(out, { recursive: true });

const types = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm", ".png": "image/png",
  ".json": "application/json", ".ogg": "audio/ogg", ".webmanifest": "application/manifest+json" };
const server = http.createServer((req, res) => {
  let p = decodeURIComponent(req.url.split("?")[0].split("#")[0]);
  if (p.endsWith("/")) p += "index.html";
  const f = path.join(dist, p);
  if (!f.startsWith(dist) || !fs.existsSync(f)) { res.writeHead(404); return res.end(); }
  res.writeHead(200, { "Content-Type": types[path.extname(f)] || "application/octet-stream" });
  fs.createReadStream(f).pipe(res);
});

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

// Load each named state and look at it, sideways and upright.
async function smoke({ page, state, until, key, talkThrough, cls }) {
  const t0 = Date.now();
  const states = JSON.parse(fs.readFileSync(path.join(__dirname, "smoke-states.json")));
  const saves = process.env.SAVES || path.join(__dirname, "../target/smoke-saves", cls);
  const only = process.env.ONLY ? process.env.ONLY.split(",") : null;
  const sideways = { width: 844, height: 390 };
  const upright = { width: 390, height: 844 };
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  page.on("console", (m) => { if (m.type() === "error" && /panic/i.test(m.text())) errors.push(m.text()); });
  // a screenshot each way up, and the game's view must fill the window both ways
  const both = async (name) => {
    for (const [label, vp] of [["sideways", sideways], ["upright", upright]]) {
      const tv = Date.now();
      await page.setViewportSize(vp);
      // the game's view fills the window, once it has caught up with the turn
      const fills = (s) => {
        const [x0, y0, x1, y1] = s.rect;
        return x1 - x0 >= vp.width * 0.95 && y1 - y0 >= vp.height * 0.95 && x0 >= -1 && y0 >= -1 && x1 <= vp.width + 1 && y1 <= vp.height + 1;
      };
      try {
        await until(`the view to fill ${label}`, fills, 15);
      } catch (e) {
        throw new Error(`${name} ${label}: the game's view doesn't fill the ${vp.width}x${vp.height} window (${e.message})`);
      }
      await sleep(400);
      const ts = Date.now();
      await page.screenshot({ path: `${out}/${name}-${label}.png`});
      if (process.env.TIMES) console.log(`  ${name} ${label}: turn ${ts - tv} ms, shot ${Date.now() - ts} ms`);
    }
    await page.setViewportSize(sideways);
    await sleep(300);
  };
  let n = 0;
  for (const st of states) {
    if (only && !only.includes(st.name)) continue;
    const t = Date.now();
    const name = `${String(++n).padStart(2, "0")}-${st.name}`;
    const file = path.join(saves, st.name + ".json");
    if (!fs.existsSync(file)) throw new Error(`no save ${file}: run \`cargo test runner\` first`);
    const save = fs.readFileSync(file, "utf8");
    const want = JSON.parse(save).story;
    const before = await state();
    await page.evaluate((text) => {
      localStorage.setItem("beyond-the-wyrmwood/slot0", text);
      localStorage.removeItem("beyond-the-wyrmwood/do");
    }, save);
    if (before && (before.mode === "Explore" || before.mode === "Battle") && !process.env.RELOAD) {
      // the save loaded in place (src/debug.rs), as Continue would load it: far quicker than reloading the page
      await page.evaluate(() => localStorage.setItem("beyond-the-wyrmwood/do", "load"));
      // it goes home first for a moment, then to the save
      await until("the load to start", (s) => s.map === "home", 30);
      if (want.map === "home") await sleep(2500);
      await until("the save to load", (s) => s.map === want.map && JSON.stringify([...s.flags].sort()) === JSON.stringify([...want.flags].sort()), 30);
    } else {
      // the first state: reload the page and Continue, the way a player comes back
      await page.evaluate(() => localStorage.removeItem("beyond-the-wyrmwood/test"));
      await page.reload();
      await until("the title", (s) => s.mode === "Title", 90);
      for (let i = 0; i < 240 && (await state()).mode === "Title"; i++) { await key("Enter"); await sleep(250); }
    }
    await sleep(300);
    await talkThrough();
    let s = await until("walking about", (s) => s.mode === "Explore", 30);
    if (s.map !== want.map) throw new Error(`${st.name}: loaded on ${s.map}, saved on ${want.map}`);
    if (JSON.stringify([...s.flags].sort()) !== JSON.stringify([...want.flags].sort())) throw new Error(`${st.name}: the flags loaded differ`);
    await both(name);
    if (st.do) {
      const what = st.do.replace(":", "-");
      await page.evaluate((o) => localStorage.setItem("beyond-the-wyrmwood/do", o), st.do);
      s = await until(st.do, (s) => s.mode !== "Explore", 20);
      if (s.mode === "Talk") {
        await sleep(600);
        await both(`${name}-${what}`);
        // "shots": [n, ..]: also a screenshot after the nth tap on (a cut-in behind the words, a staged beat)
        for (let tap = 1; st.shots && tap <= Math.max(...st.shots); tap++) {
          if ((await state()).mode !== "Talk") break;
          await key("Space");
          await sleep(250);
          if (st.shots.includes(tap)) { await sleep(500); await both(`${name}-${what}-tap${tap}`); }
        }
        s = await talkThrough();
      }
      if (s.mode === "Credits") {
        // an ending: its words over its picture, a tap to their end, a tap back to the title (the next state reloads)
        await both(`${name}-${what}-credits`);
        await key("Space");
        await sleep(600);
        await both(`${name}-${what}-credits-end`);
        await key("Space");
        await until("the title after the credits", (s) => s.mode === "Title", 20);
        await both(`${name}-${what}-title`);
      } else if (s.mode === "Battle") {
        // the fight's opening, then leave it: the next state reloads. The battle screen must really be open (a
        // fight with its heroes and foes drawn), both ways up: a fight that cleared itself shows the map instead.
        await until("the battle screen", (s) => s.mode === "Battle" && s.heroes > 0, 20);
        // its opening line waits for a tap
        await sleep(2500);
        if ((await state()).waiting) throw new Error(`${st.name}: the fight's opening line went by without a tap`);
        await page.screenshot({ path: `${out}/${name}-${what}-opening.png` });
        await key("Space");
        await until("the first move", (s) => s.waiting, 20);
        await both(`${name}-${what}-fight`);
        s = await state();
        if (s.mode !== "Battle" || !(s.heroes > 0)) throw new Error(`${st.name}: the battle screen closed itself (mode ${s.mode}, ${s.heroes} heroes)`);
      } else {
        // after talking: everyone still there (Henry 2026-12-15: the golem's wreck vanished when talked to)
        await until("walking about again", (s) => s.mode === "Explore", 20);
        await both(`${name}-${what}-after`);
      }
    }
    if (errors.length) throw new Error(`${st.name}: ${errors.join("; ")}`);
    console.log(`${st.name}: ${((Date.now() - t) / 1000).toFixed(1)} s`);
  }
  console.log(`smoke: ${n} states, sideways and upright, in ${((Date.now() - t0) / 1000).toFixed(0)} s; screenshots in ${out}`);
}

(async () => {
  await new Promise((r) => server.listen(0, r));
  const port = server.address().port;
  const browser = await chromium.launch();
  // UPRIGHT=1 holds the phone upright
  const viewport = process.env.UPRIGHT ? { width: 390, height: 844 } : { width: 844, height: 390 };
  const context = await browser.newContext({ viewport, deviceScaleFactor: Number(process.env.DSF || (process.env.FULL ? 3 : 2)), hasTouch: true });
  await context.addInitScript(() => { delete ResizeObserverEntry.prototype.devicePixelContentBoxSize; });
  const page = await context.newPage();
  // a page error or a panic fails the run (the game freezes on a panic: the wasm stops)
  const crashes = [];
  page.on("pageerror", (e) => { console.log("page error:", e.message); crashes.push(e.message); });
  page.on("console", (m) => { if (m.type() === "error" && /panic/i.test(m.text())) { console.log("panic:", m.text()); crashes.push(m.text()); } });
  await page.goto(`http://localhost:${port}/#test`);
  await page.evaluate(() => localStorage.clear());
  const from = process.env.FROM || "";
  const cls = ["Fighter", "Mage", "Rogue"][Number(classKey) - 1];
  const hp = { Fighter: 34, Mage: 28, Rogue: 30 }[cls];
  if (from === "cellar") {
    const story = { map: "inn", position: [144, 34], name: "Rowan", class: cls, hp, potions: 3, gold: 5,
      flags: ["intro", "bram_named", "hilde_named", "board", "dummy", "rats_quest"], objective: "Clear the rats from the inn's cellar" };
    await page.evaluate((t) => localStorage.setItem("beyond-the-wyrmwood/slot0", t), JSON.stringify({ version: 2, story }));
  } else if (from === "fields") {
    // a chapter 1 save from just after Pip joined (version 2: the game brings it up to date)
    const story = { map: "hearthvale", position: [880, 290], name: "Rowan", class: cls, hp, potions: 3, gold: 40,
      flags: ["intro", "bram_named", "hilde_named", "board", "dummy", "rats_quest", "cellar_seen", "rats_1", "rats_2",
        "rat_king", "rats_reported", "pip_joined"], objective: "Ask Farmer Dunn about Bess (by the paddock)" };
    await page.evaluate((t) => localStorage.setItem("beyond-the-wyrmwood/slot0", t), JSON.stringify({ version: 2, story }));
  } else if (from === "den") {
    const story = { map: "woods", position: [776, 506], name: "Rowan", class: cls, hp, potions: 3, gold: 186,
      flags: ["intro", "bram_named", "hilde_named", "board", "dummy", "rats_quest", "cellar_seen", "rats_1", "rats_2",
        "rat_king", "rats_reported", "pip_joined", "herbs_quest", "bess_quest", "fields_seen", "vet_met", "sage_1",
        "sage_2", "sage_3", "crows_road", "rats_meadow", "crows_crops", "pasture", "scarecrow", "whiskers_home",
        "tonic", "bess_cured", "herbs_done", "ch2_done", "woods_seen", "rook_met", "boars_west", "boars_camp",
        "boars_hollow", "boars_ridge", "boar_chief", "up_flood"], objective: "Take the rumps to Mum (the inn)" };
    await page.evaluate((t) => localStorage.setItem("beyond-the-wyrmwood/slot0", t), JSON.stringify({ version: 2, story }));
  } else if (from === "river") {
    // chapter 3 done, Mum has handed over the letter for the mill (level 5, the first upgrade chosen)
    const story = { map: "inn", position: [144, 34], name: "Rowan", class: cls, hp, potions: 3, gold: 216, xp: 317,
      flags: ["intro", "bram_named", "hilde_named", "board", "dummy", "rats_quest", "cellar_seen", "rats_1", "rats_2",
        "rat_king", "rats_reported", "pip_joined", "herbs_quest", "bess_quest", "fields_seen", "vet_met", "sage_1",
        "sage_2", "sage_3", "crows_road", "rats_meadow", "crows_crops", "pasture", "scarecrow", "whiskers_home",
        "tonic", "bess_cured", "herbs_done", "ch2_done", "woods_seen", "rook_met", "boars_west", "boars_camp",
        "boars_hollow", "boars_ridge", "boar_chief", "up_" + { Fighter: "heavy_bash", Mage: "flood", Rogue: "deep_expose" }[cls],
        "ch3_done", "letter"], objective: "Take the letter to the mill (east, past Rook's camp)" };
    await page.evaluate((t) => localStorage.setItem("beyond-the-wyrmwood/slot0", t), JSON.stringify({ version: 2, story }));
  } else if (from === "mine") {
    // chapter 4 done, flour delivered, dinner eaten (level 6, both upgrades); Mum has the next job
    const ups = { Fighter: ["heavy_bash", "wide_cleave"], Mage: ["flood", "chain_spark"], Rogue: ["deep_expose", "keen_twin"] }[cls];
    const story = { map: "inn", position: [144, 34], name: "Rowan", class: cls, hp: { Fighter: 59, Mage: 43, Rogue: 50 }[cls], pip_hp: cls === "Rogue" ? 59 : 50, potions: 3, gold: 330, xp: 524,
      flags: ["intro", "bram_named", "hilde_named", "board", "dummy", "rats_quest", "cellar_seen", "rats_1", "rats_2",
        "rat_king", "rats_reported", "pip_joined", "herbs_quest", "bess_quest", "fields_seen", "vet_met", "sage_1",
        "sage_2", "sage_3", "crows_road", "rats_meadow", "crows_crops", "pasture", "scarecrow", "whiskers_home",
        "tonic", "bess_cured", "herbs_done", "ch2_done", "woods_seen", "rook_met", "boars_west", "boars_camp",
        "boars_hollow", "boars_ridge", "boar_chief", "up_" + ups[0], "up_" + ups[1], "ch3_done", "letter", "river_seen",
        "oswin_met", "crabs_bank", "eels_reeds", "crabs_shallows", "snapper", "flour", "eels_pond", "loop_seen", "ch4_done"],
      objective: "Ask Mum what needs doing (the inn)" };
    await page.evaluate((t) => localStorage.setItem("beyond-the-wyrmwood/slot0", t), JSON.stringify({ version: 2, story }));
  } else if (from === "woods") {
    // chapter 2 done, Mum has asked for the rumps; standing in the Fields by the road east
    const story = { map: "fields", position: [900, 292], name: "Rowan", class: cls, hp, potions: 3, gold: 120,
      flags: ["intro", "bram_named", "hilde_named", "board", "dummy", "rats_quest", "cellar_seen", "rats_1", "rats_2",
        "rat_king", "rats_reported", "pip_joined", "herbs_quest", "bess_quest", "fields_seen", "vet_met", "sage_1",
        "sage_2", "sage_3", "crows_road", "rats_meadow", "crows_crops", "pasture", "scarecrow", "whiskers_home",
        "tonic", "bess_cured", "herbs_done", "ch2_done"], objective: "Find Rook's camp in Boarback Woods (east of the Fields)" };
    await page.evaluate((t) => localStorage.setItem("beyond-the-wyrmwood/slot0", t), JSON.stringify({ version: 2, story }));
  }
  await page.reload();

  const state = async () => JSON.parse((await page.evaluate(() => localStorage.getItem("beyond-the-wyrmwood/test"))) || "null");
  const until = async (what, test, seconds = 60) => {
    for (let i = 0; i < seconds * 5; i++) {
      const s = await state();
      if (s && test(s)) return s;
      await sleep(200);
    }
    const s = await state();
    await page.screenshot({ path: `${out}/stuck.png` });
    throw new Error(`timed out waiting for ${what}: ${JSON.stringify(s)}`);
  };
  let shot = 0;
  const snap = async (name) => { await sleep(300); await page.screenshot({ path: `${out}/${String(++shot).padStart(2, "0")}-${name}.png` }); };
  // a player can only tap what's on screen: aim at the target, or towards it from the screen's edge
  const onScreen = (s, x, y, m = 24) => Math.abs(x - s.cam[0]) < s.view[0] / 2 - m && Math.abs(y - s.cam[1]) < s.view[1] / 2 - m;
  // wait for the hero to stop: the readout is a fifth of a second old, so a tap aimed while the camera moves misses
  const settle = async () => {
    let last = "";
    for (let i = 0; i < 40; i++) {
      const s = await state();
      const now = JSON.stringify([s.feet, s.cam, s.mode]);
      if (now === last) return;
      last = now;
      await sleep(250);
    }
  };
  // `done`: what the walk is for has already happened (on the way to a door, the hero walked through it)
  const approach = async (x, y, done = () => false) => {
    const start = (await state()).map;
    for (let i = 0; i < 40; i++) {
      await settle();
      const s = await state();
      if (done(s)) return true;
      if (s.map !== start && s.mode === "Explore") {
        // walked through a door on the way: a player would step back out
        console.log(`walked into ${s.map} on the way to ${x},${y} in ${start}; going back out`);
        await snap(`strayed-into-${s.map}`);
        const out = JSON.parse(fs.readFileSync(path.join(dist, "assets/maps", s.map + ".json"))).exits.find((e) => e.to === start);
        if (!out) throw new Error(`no way back from ${s.map} to ${start}`);
        await rawTap(out.x, out.y);
        await sleep(1500);
        continue;
      }
      if (onScreen(s, x, y)) return;
      // like a player following the paths: the furthest point on screen along a way there (a straight line from the
      // Boar Chief's den to the woods' west edge runs into trees, and the hero never got there)
      const way = waypoint(s, x, y);
      const cx = way ? way[0] : Math.max(s.cam[0] - s.view[0] / 2 + 30, Math.min(s.cam[0] + s.view[0] / 2 - 30, x));
      const cy = way ? way[1] : Math.max(s.cam[1] - s.view[1] / 2 + 30, Math.min(s.cam[1] + s.view[1] / 2 - 30, y));
      await rawTap(cx, cy);
      await sleep(600);
    }
  };
  // a way over open ground (the map file's blocked cells and the feet of what stands on it), 16 px cells
  const grids = {};
  const openGrid = (name) => {
    if (grids[name]) return grids[name];
    const m = JSON.parse(fs.readFileSync(path.join(dist, "assets/maps", name + ".json")));
    const rows = m.blocked.map((r) => [...r].map((c) => c === "#"));
    for (const o of m.objects) {
      if (!o.foot) continue;
      const [x0, y0, x1, y1] = o.foot;
      for (let cy = Math.floor((y0 + 2) / 16); cy <= Math.floor((y1 - 2) / 16); cy++)
        for (let cx = Math.floor((x0 + 2) / 16); cx <= Math.floor((x1 - 2) / 16); cx++)
          if (rows[cy] && cx >= 0 && cx < rows[cy].length) rows[cy][cx] = true;
    }
    return (grids[name] = rows);
  };
  // where a tap would be taken for something (a door or the building it opens, a thing or its sprite, a person):
  // a waypoint there walks the hero inside or starts a look or a talk
  const tapZones = {};
  const onTarget = (name, px, py) => {
    if (!tapZones[name]) {
      const m = JSON.parse(fs.readFileSync(path.join(dist, "assets/maps", name + ".json")));
      const near = (e) => e.door ? m.objects.find((o) => o.name === e.door)
        : m.objects.find((o) => o.name === e.name && Math.hypot(o.x + o.w / 2 - e.x, o.y + o.h / 2 - e.y) <= 48);
      tapZones[name] = [...m.exits, ...m.things, ...m.people].map((e) => [e, near(e)]);
    }
    return tapZones[name].some(([e, o]) => Math.hypot(e.x - px, e.y - py) <= 20 ||
      (o && px >= o.x - 4 && px <= o.x + o.w + 4 && py >= o.y - 4 && py <= o.y + o.h + 4));
  };
  const waypoint = (s, x, y) => {
    const g = openGrid(s.map);
    const H = g.length, W = g[0].length;
    const cell = (px, py) => [Math.min(W - 1, Math.max(0, Math.floor(px / 16))), Math.min(H - 1, Math.max(0, Math.floor(py / 16)))];
    const [sx, sy] = cell(s.feet[0], s.feet[1]);
    const [tx, ty] = cell(x, y);
    const prev = new Map([[sy * W + sx, -1]]);
    const queue = [[sx, sy]];
    let best = sy * W + sx, bestD = Infinity;
    while (queue.length) {
      const [cx, cy] = queue.shift();
      const d = Math.hypot(cx - tx, cy - ty);
      if (d < bestD) { bestD = d; best = cy * W + cx; }
      if (d === 0) break;
      for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
        const nx = cx + dx, ny = cy + dy;
        if (nx < 0 || ny < 0 || nx >= W || ny >= H || g[ny][nx] || prev.has(ny * W + nx)) continue;
        prev.set(ny * W + nx, cy * W + cx);
        queue.push([nx, ny]);
      }
    }
    // walk back from the end to the furthest point still on screen
    const pathCells = [];
    for (let k = best; k !== -1; k = prev.get(k)) pathCells.push([(k % W) * 16 + 8, Math.floor(k / W) * 16 + 8]);
    pathCells.reverse();
    let pick = null;
    for (const p of pathCells) {
      if (!onScreen(s, p[0], p[1], 30)) { if (pick) break; continue; }
      if (!onTarget(s.map, p[0], p[1])) pick = p;
    }
    return pick && Math.hypot(pick[0] - s.feet[0], pick[1] - s.feet[1]) > 20 ? pick : null;
  };
  const tapWorld = async (x, y, done) => {
    if (await approach(x, y, done)) return;
    await rawTap(x, y);
  };
  const rawTap = async (x, y) => {
    const s = await state();
    const [x0, y0, x1, y1] = s.rect;
    const cx = x0 + ((x - (s.cam[0] - s.view[0] / 2)) / s.view[0]) * (x1 - x0);
    const cy = y0 + (((s.cam[1] + s.view[1] / 2) - y) / s.view[1]) * (y1 - y0);
    await page.mouse.move(cx, cy);
    await page.mouse.down();
    await sleep(120);
    await page.mouse.up();
  };
  const key = async (k) => { await page.keyboard.down(k); await sleep(90); await page.keyboard.up(k); await sleep(60); };
  const map = async (name) => JSON.parse(fs.readFileSync(path.join(dist, "assets/maps", name + ".json")));
  const talkThrough = async (choices = []) => {
    // Space through a talk; at each choice, the next key from `choices` (else the first option)
    for (let i = 0; i < 300; i++) {
      const s = await state();
      if (s.mode !== "Talk") return s;
      await key(s.choice ? choices.shift() || "Digit1" : "Space");
      await sleep(150);
    }
    throw new Error("talk never ended");
  };
  // reload the page and Continue: the game comes back on the same map with the same flags (Henry 2026-12-15)
  const reloadGame = async () => {
    const before = await state();
    await page.reload();
    await until("the title after a reload", (s) => s.mode === "Title", 90);
    await sleep(2500);
    for (let i = 0; i < 60 && (await state()).mode === "Title"; i++) { await key("Enter"); await sleep(500); }
    await talkThrough();
    const after = await until("back in the game", (s) => s.mode === "Explore", 30);
    console.log(`reloaded: ${before.map} ${before.feet} -> ${after.map} ${after.feet}, ${after.flags.length} flags`);
    if (after.map !== before.map || JSON.stringify(after.flags) !== JSON.stringify(before.flags)) throw new Error("the reload lost the game");
    return after;
  };
  const walkTo = async (x, y, mapName, seconds = 40) => {
    await tapWorld(x, y);
    if (mapName) return until(`reach ${mapName}`, (s) => s.map === mapName, seconds);
  };
  const person = async (m, name) => (await map(m)).people.find((p) => p.name === name);
  const thing = async (m, name) => (await map(m)).things.find((p) => p.name === name);
  const exit = async (m, door) => (await map(m)).exits.find((e) => e.door === door);
  // tap until something happens (a talk, a fight, a new map), at most `tries` times
  const tapUntil = async (what, aim, test, tries = 4, seconds = 25) => {
    for (let k = 0; k < tries; k++) {
      const [x, y] = await aim();
      await tapWorld(x, y, test);
      for (let i = 0; i < seconds * 5; i++) {
        const s = await state();
        if (test(s)) return s;
        await sleep(200);
      }
      const miss = await state();
      console.log(`tap on ${what} didn't take; tapping again (aimed at ${x},${y}; feet ${miss.feet}, mode ${miss.mode}, the tap landed at ${miss.tap})`);
      await snap(`missed-${what}`);
    }
    await page.screenshot({ path: `${out}/stuck.png` });
    throw new Error(`tapping ${what} never worked: ${JSON.stringify(await state())}`);
  };
  const talkTo = async (m, name, choices) => {
    const p = await person(m, name);
    await tapUntil(name, async () => [p.x, p.y + 12], (s) => s.mode === "Talk");
    return talkThrough(choices);
  };
  // a foe on the map, where it has wandered to: tap it and fight
  const fightFoe = async (id) => {
    const at = async () => {
      const f = (await state()).foes.find((f) => f[0] === id);
      if (!f) throw new Error(`no foe ${id} here`);
      return [f[1], f[2] + 10];
    };
    await tapUntil(id, at, (s) => s.mode !== "Explore");
    await talkThrough();
    const s = await fight(id);
    await talkThrough();
    const after = await state();
    if (!after.flags.includes(id)) throw new Error(`lost to ${id}: ${JSON.stringify(after)}`);
    console.log(`after ${id}: level ${after.level}, xp ${after.xp}, hp ${after.hp}, gold ${after.gold}`);
    return after;
  };
  const fight = async (label) => {
    await until("a fight", (s) => s.mode === "Battle", 40);
    await sleep(2500);
    await snap(`${label}-start`);
    // plays like someone who reads the foes' next moves: guard the big ones, otherwise the class's combo, for
    // whichever hero is choosing (keys: 1 attack, 2 and 3 the skills, 4 guard, 5 potion)
    let soaked = false;
    let moves = 0;
    // a frozen fight: the battle screen with no fight on it (Henry 2026-12-16: the rat's fight cleared itself and
    // left a screen that took no taps), or the game stopped (a panic)
    let empty = 0;
    for (let i = 0; i < 900; i++) {
      if (crashes.length) throw new Error(`${label}: the game crashed: ${crashes.join("; ")}`);
      const s = await state();
      if (s.mode !== "Battle") return s;
      empty = s.heroes > 0 ? 0 : empty || Date.now();
      if (empty && Date.now() - empty > 10000) {
        await snap(`${label}-frozen`);
        throw new Error(`${label}: frozen: the fight screen has had no fight on it for 10 s: ${JSON.stringify(s)}`);
      }
      if (!s.waiting) { await key("Space"); await sleep(200); continue; }
      let k = "Digit1";
      const [hp, max, potions] = s.hero;
      if (hp * 3 < max && potions > 0) k = "Digit5";
      else if (s.danger) k = "Digit4";
      else if (s.class === "Fighter") k = s.focus >= 2 ? "Digit2" : "Digit1";
      else if (s.class === "Mage") {
        if (!soaked && s.focus >= 1) { k = "Digit2"; soaked = true; }
        else if (soaked && s.focus >= 2) { k = "Digit3"; soaked = false; }
      } else k = s.focus >= 2 ? "Digit3" : "Digit1";
      await key(k);
      if (++moves === 3) await snap(`${label}-turn`);
      await sleep(400);
    }
    throw new Error("fight never ended");
  };

  if (!process.env.FULL) {
    await smoke({ page, state, until, key, talkThrough, cls });
    await browser.close();
    server.close();
    return;
  }

  // 0. the title screen: Enter picks the first button (Continue with a save, else New game)
  await until("the title", (s) => s.mode === "Title", 90);
  await sleep(2500);
  await snap("title");
  // Enter does nothing until everything has loaded
  for (let i = 0; i < 60 && (await state()).mode === "Title"; i++) { await key("Enter"); await sleep(500); }

  let s;
  if (from !== "river" && from !== "mine") {
  if (from === "woods" || from === "den") {
    const start = from === "den" ? "woods" : "fields";
    await until(`the ${start} map`, (s) => s.map === start, 90);
    await sleep(1500);
  } else {
  if (from === "fields") {
    await until("the town", (s) => s.map === "hearthvale", 90);
    await sleep(1500);
  } else {
  if (!from) {
  // 1. a new game opens at home with Dad
  await until("the game", (s) => s.map === "home", 90);
  await sleep(2500);
  await snap("intro");
  s = await talkThrough();
  await snap("home");
  // 2. out into town and down to the lodge
  const homeDoor = await exit("home", "cottage_blue");
  await walkTo(homeDoor.x, homeDoor.y, "hearthvale");
  await sleep(800);
  await snap("town");
  const lodgeDoor = await exit("hearthvale", "elders_lodge");
  await walkTo(lodgeDoor.x, lodgeDoor.y, "lodge", 60);
  // 3. named, tested, a class
  const wenna = await person("lodge", "wenna");
  await tapWorld(wenna.x, wenna.y + 12);
  await until("Wenna", (s) => s.mode === "Talk", 30);
  for (let i = 0; i < 3; i++) await key("Space");
  await snap("wenna-forgets");
  await talkThrough(["Digit1", "Digit1", "Digit2", "Digit3", "Digit2", "Digit2", classKey]);
  s = await state();
  console.log("after Wenna:", s.objective, s.hp);
  // 4. the training dummy
  const lodgeExit = await exit("lodge", "elders_lodge");
  await walkTo(lodgeExit.x, lodgeExit.y, "hearthvale");
  const dummy = await thing("hearthvale", "training_dummy");
  await tapUntil("the dummy", async () => [dummy.x, dummy.y], (s) => s.mode !== "Explore");
  await talkThrough();
  s = await fight("dummy");
  await talkThrough();
  console.log("after the dummy:", (await state()).objective);
  // 5. the board, then Mum
  const board = await thing("hearthvale", "quest_board");
  await tapUntil("the board", async () => [board.x, board.y], (s) => s.mode === "Talk");
  await snap("board");
  await talkThrough();
  const innDoor = await exit("hearthvale", "inn");
  await walkTo(innDoor.x, innDoor.y, "inn", 60);
  await snap("inn");
  await talkTo("inn", "hilde");
  console.log("after Hilde:", (await state()).objective);
  } else {
    await until("the inn", (s) => s.map === "inn", 90);
    await sleep(1500);
  }
  // 6. the cellar
  const hatch = (await map("inn")).exits.find((e) => e.to === "cellar");
  await walkTo(hatch.x, hatch.y, "cellar");
  await sleep(500);
  await talkThrough();
  await snap("cellar");
  for (const id of ["rats_1", "rats_2", "rat_king"]) {
    s = await fightFoe(id);
    if (s.map !== "cellar") throw new Error(`lost to ${id}`);
    // STOP=<foe>: done after that fight (tools/fight-twice.cjs: the dummy, then the first rat)
    if (process.env.STOP === id) {
      if (crashes.length) throw new Error(`the game crashed: ${crashes.join("; ")}`);
      console.log(`stopped after ${id}: both fights played through`);
      await browser.close();
      server.close();
      return;
    }
  }
  // 7. tell Mum, find Pip at the east end
  const ladder = (await map("cellar")).exits[0];
  await walkTo(ladder.x, ladder.y, "inn");
  await talkTo("inn", "hilde");
  const innExit = (await map("inn")).exits.find((e) => e.to === "hearthvale");
  await walkTo(innExit.x, innExit.y, "hearthvale");
  const pip = await person("hearthvale", "pip_gate");
  await tapUntil("Pip", async () => [pip.x, pip.y + 12], (s) => s.mode === "Talk");
  await snap("pip-gate");
  s = await talkThrough();
  await snap("pip-joined");
  console.log("end of stage 1:", s.objective, s.flags);
  if (!s.flags.includes("pip_joined")) throw new Error("stage 1 not finished");
  }

  // ---- chapter 2: the Fields
  // 1. Farmer Dunn and Bess
  await talkTo("hearthvale", "farmer");
  console.log("after Dunn:", (await state()).objective);
  // 2. out along the east road
  const east = await exit("hearthvale", "east_road");
  await tapUntil("the east road", async () => [east.x, east.y], (s) => s.map === "fields", 4, 40);
  await sleep(800);
  await snap("fields");
  await talkThrough();
  await snap("fields-pip");
  // 3. crows by the road, sage in the meadow and its rats
  await fightFoe("crows_road");
  await talkTo("fields", "sage_1");
  await fightFoe("rats_meadow");
  await talkTo("fields", "sage_2");
  // 4. the vet and his cat
  await talkTo("fields", "vet");
  console.log("after the vet:", (await state()).objective);
  await fightFoe("crows_crops");
  await fightFoe("scarecrow");
  await snap("scarecrow-won");
  await talkTo("fields", "vet");
  s = await state();
  console.log("after the cat:", s.objective);
  if (!s.flags.includes("tonic")) throw new Error("no tonic");
  // 5. the last sage, by the pasture and its foes
  await fightFoe("pasture");
  await talkTo("fields", "sage_3");
  // 6. back to town: Bess, then Mum
  const west = await exit("fields", "east_road");
  await tapUntil("the road home", async () => [west.x, west.y], (s) => s.map === "hearthvale", 4, 60);
  await sleep(800);
  const cow = await thing("hearthvale", "cow");
  await tapUntil("Bess", async () => [cow.x, cow.y], (s) => s.mode === "Talk");
  s = await talkThrough();
  console.log("after Bess:", s.objective);
  const inn2 = await exit("hearthvale", "inn");
  await tapUntil("the inn", async () => [inn2.x, inn2.y], (s) => s.map === "inn", 4, 60);
  await talkTo("inn", "hilde");
  await snap("end");
  s = await state();
  console.log("end:", s.objective, `level ${s.level}`, `xp ${s.xp}`, `gold ${s.gold}`);
  if (!s.flags.includes("ch2_done")) throw new Error("stage 2 not finished");
  const innOut = (await map("inn")).exits.find((e) => e.to === "hearthvale");
  await walkTo(innOut.x, innOut.y, "hearthvale");
  const east2 = await exit("hearthvale", "east_road");
  await tapUntil("the east road", async () => [east2.x, east2.y], (s) => s.map === "fields", 4, 40);
  await sleep(800);
  }

  // ---- chapter 3: Boarback Woods
  if (from !== "den") {
  // 1. east through the Fields into the woods, then Rook's camp
  const toWoods = await exit("fields", "woods");
  await tapUntil("the road to the woods", async () => [toWoods.x, toWoods.y], (s) => s.map === "woods", 4, 60);
  await sleep(800);
  await snap("woods");
  await talkThrough();
  await talkTo("woods", "rook");
  console.log("after Rook:", (await state()).objective);
  // 2. the four herds, then the Chief (the first level-4 win asks for an upgrade: the first one)
  for (const id of ["boars_west", "boars_camp", "boars_hollow", "boars_ridge"]) {
    s = await fightFoe(id);
    console.log(`  ${s.objective}`);
  }
  await fightFoe("boar_chief");
  await snap("chief-won");
  s = await state();
  if (!s.flags.some((f) => f.startsWith("up_"))) throw new Error(`no upgrade chosen: ${s.flags}`);
  } else {
    await sleep(1500);
  }
  // 3. home with the rumps
  const back = await exit("woods", "woods");
  await tapUntil("the path back", async () => [back.x, back.y], (s) => s.map === "fields", 4, 60);
  await sleep(800);
  const home2 = await exit("fields", "east_road");
  await tapUntil("the road home", async () => [home2.x, home2.y], (s) => s.map === "hearthvale", 4, 60);
  await sleep(800);
  const inn3 = await exit("hearthvale", "inn");
  await tapUntil("the inn", async () => [inn3.x, inn3.y], (s) => s.map === "inn", 4, 60);
  await talkTo("inn", "hilde");
  await snap("end-3");
  s = await state();
  console.log("end of stage 3:", s.objective, `level ${s.level}`, `xp ${s.xp}`, `gold ${s.gold}`);
  if (!s.flags.includes("ch3_done")) throw new Error("stage 3 not finished");
  } else {
    await until("the inn", (s) => s.map === "inn", 90);
    await sleep(1500);
  }

  // ---- chapter 4: Millrun River
  if (from !== "mine") {
  // 1. out of the inn, east through the Fields and the woods to the Millrun
  const innOut4 = (await map("inn")).exits.find((e) => e.to === "hearthvale");
  await walkTo(innOut4.x, innOut4.y, "hearthvale");
  const west4 = await exit("hearthvale", "west");
  await tapUntil("the west road (closed)", async () => [west4.x, west4.y], (s) => s.mode === "Talk", 4, 60);
  await snap("west-road-closed");
  await talkThrough();
  const east4 = await exit("hearthvale", "east_road");
  await tapUntil("the east road", async () => [east4.x, east4.y], (s) => s.map === "fields", 4, 60);
  await sleep(800);
  const toWoods4 = await exit("fields", "woods");
  await tapUntil("the road to the woods", async () => [toWoods4.x, toWoods4.y], (s) => s.map === "woods", 4, 60);
  await sleep(800);
  const toRiver = await exit("woods", "river");
  await tapUntil("the path to the river", async () => [toRiver.x, toRiver.y], (s) => s.map === "river", 4, 60);
  await sleep(1500);
  await snap("river");
  await talkThrough();
  // 2. Oswin in the mill
  const millDoor = await exit("river", "mill");
  await tapUntil("the mill door", async () => [millDoor.x, millDoor.y], (s) => s.map === "mill", 4, 60);
  await sleep(800);
  await snap("mill");
  await talkTo("mill", "oswin");
  console.log("after Oswin:", (await state()).objective);
  const marks = await thing("mill", "marks");
  await tapUntil("the marks", async () => [marks.x, marks.y], (s) => s.mode === "Talk");
  await snap("mill-marks");
  await talkThrough();
  const millOut = (await map("mill")).exits[0];
  await walkTo(millOut.x, millOut.y, "river");
  await sleep(800);
  // the wheel stopped and the water still, before Snapper (Henry 2026-12-15: what the story says moves, moves)
  const wheel = await thing("river", "wheel");
  const lookAtWheel = async (name) => {
    await tapUntil("the wheel", async () => [wheel.x, wheel.y], (s) => s.mode === "Talk");
    await snap(`${name}-a`);
    await sleep(250);
    await snap(`${name}-b`);
    await talkThrough();
  };
  await lookAtWheel("wheel-still");
  // 3. the bank, then Old Snapper on the bridge (the third bank fight reaches level 6: the other upgrade)
  for (const id of ["eels_reeds", "crabs_bank", "crabs_shallows"]) {
    s = await fightFoe(id);
    console.log(`  ${s.objective}`);
  }
  await fightFoe("snapper");
  await snap("snapper-won");
  await lookAtWheel("wheel-turning");
  s = await state();
  if (s.flags.filter((f) => f.startsWith("up_")).length < 2) throw new Error(`no second upgrade: ${s.flags}`);
  // 4. Oswin's flour, the eels by the pond, then home over the bridge and east
  await tapUntil("the mill door", async () => [millDoor.x, millDoor.y], (s) => s.map === "mill", 4, 60);
  await sleep(800);
  await talkTo("mill", "oswin");
  if (!(await state()).flags.includes("flour")) throw new Error("no flour");
  await walkTo(millOut.x, millOut.y, "river");
  await sleep(800);
  await fightFoe("eels_pond");
  const home4 = await exit("river", "west");
  await tapUntil("the road east to town", async () => [home4.x, home4.y], (s) => s.map === "hearthvale", 4, 60);
  await sleep(800);
  await snap("town-from-the-west");
  await talkThrough();
  // reload after Snapper, then the west road to the Millrun is still open (Henry 2026-12-15: after a reload
  // he had to go round by the woods again), and the wheel still turns
  await reloadGame();
  const westAgain = await exit("hearthvale", "west");
  await tapUntil("the west road after a reload", async () => [westAgain.x, westAgain.y], (s) => s.map === "river", 4, 60);
  await sleep(800);
  await talkThrough();
  await lookAtWheel("wheel-after-reload");
  const backAgain = await exit("river", "west");
  await tapUntil("back to town", async () => [backAgain.x, backAgain.y], (s) => s.map === "hearthvale", 4, 60);
  await sleep(800);
  await talkThrough();
  const inn4 = await exit("hearthvale", "inn");
  await tapUntil("the inn", async () => [inn4.x, inn4.y], (s) => s.map === "inn", 4, 60);
  await talkTo("inn", "hilde");
  await snap("end-4");
  s = await state();
  console.log("end of stage 4:", s.objective, `level ${s.level}`, `xp ${s.xp}`, `gold ${s.gold}`);
  if (!s.flags.includes("ch4_done")) throw new Error("stage 4 not finished");
  } else {
    await until("the inn", (s) => s.map === "inn", 90);
    await sleep(1500);
  }

  // ---- chapter 5: the Old Mine
  // 1. Mum (the spit), Harl (iron in the mine), the Mayor (a permit)
  if (!(await state()).flags.includes("spit")) await talkTo("inn", "hilde");
  console.log("the mine begins:", (await state()).objective);
  const innOut5 = (await map("inn")).exits.find((e) => e.to === "hearthvale");
  await walkTo(innOut5.x, innOut5.y, "hearthvale");
  const smithy5 = await exit("hearthvale", "smithy");
  await tapUntil("the smithy", async () => [smithy5.x, smithy5.y], (s) => s.map === "smithy", 4, 60);
  await talkTo("smithy", "smith");
  console.log("after Harl:", (await state()).objective);
  const smithyOut = (await map("smithy")).exits[0];
  await walkTo(smithyOut.x, smithyOut.y, "hearthvale");
  const north5 = await exit("hearthvale", "north");
  await tapUntil("the mine road (closed)", async () => [north5.x, north5.y], (s) => s.mode === "Talk", 4, 60);
  await snap("mine-road-closed");
  await talkThrough();
  const hall5 = await exit("hearthvale", "mayors_hall");
  await tapUntil("the hall", async () => [hall5.x, hall5.y], (s) => s.map === "hall", 4, 60);
  await talkTo("hall", "gorrin");
  console.log("after Gorrin:", (await state()).objective);
  const hallOut = (await map("hall")).exits[0];
  await walkTo(hallOut.x, hallOut.y, "hearthvale");
  // 2. the guard reads the permit, then up the north road to the mine: Cobb, the slimes by the cart
  await tapUntil("the guard and the permit", async () => [north5.x, north5.y], (s) => s.mode === "Talk", 4, 60);
  await snap("permit-check");
  await talkThrough();
  console.log("after the guard:", (await state()).objective);
  await tapUntil("the mine road", async () => [north5.x, north5.y], (s) => s.map === "mine_road", 4, 60);
  await sleep(1500);
  await snap("mine-road");
  await talkThrough();
  await talkTo("mine_road", "cobb");
  console.log("after Cobb:", (await state()).objective);
  await fightFoe("slimes_road");
  // 3. the mine: the closed shaft, bats and the pick in the west gallery, slimes in the east
  const mouth = await exit("mine_road", "mine_mouth");
  await tapUntil("the mine's mouth", async () => [mouth.x, mouth.y], (s) => s.map === "mine", 4, 60);
  await sleep(1500);
  await snap("mine");
  await talkThrough();
  // reload mid-mine (Henry 2026-12-15: a reload in the mine put him back in town): Continue goes on in the mine
  await reloadGame();
  const shaft = await exit("mine", "shaft");
  await tapUntil("the shaft (closed)", async () => [shaft.x, shaft.y], (s) => s.mode === "Talk", 4, 60);
  await snap("shaft-closed");
  await talkThrough();
  await fightFoe("bats_west");
  await talkTo("mine", "pick");
  await snap("pick");
  const notice = await thing("mine", "notice");
  await tapUntil("the notice", async () => [notice.x, notice.y], (s) => s.mode === "Talk");
  await talkThrough();
  await fightFoe("slimes_east");
  // 4. down the shaft: the deep mine, a rest, the golem
  await tapUntil("the shaft", async () => [shaft.x, shaft.y], (s) => s.map === "mine_deep", 4, 60);
  await sleep(1500);
  await snap("mine-deep");
  await talkThrough();
  await fightFoe("bats_deep");
  const bed = await thing("mine_deep", "bedroll");
  await tapUntil("the bedroll", async () => [bed.x, bed.y], (s) => s.mode === "Talk");
  await talkThrough();
  await fightFoe("golem");
  await snap("golem-won");
  await talkTo("mine_deep", "drone");
  const wall = await thing("mine_deep", "dome_wall");
  await tapUntil("the wall", async () => [wall.x, wall.y], (s) => s.mode === "Talk");
  await snap("dome-wall");
  await talkThrough();
  if (!(await state()).flags.includes("metal")) throw new Error("no metal from the golem");
  // 5. back up and home: Harl mends the spit
  const ladder5 = await exit("mine_deep", "shaft");
  await tapUntil("the ladder", async () => [ladder5.x, ladder5.y], (s) => s.map === "mine", 4, 60);
  await sleep(800);
  const out5 = await exit("mine", "mine_mouth");
  await tapUntil("the way out", async () => [out5.x, out5.y], (s) => s.map === "mine_road", 4, 60);
  await sleep(800);
  const road5 = await exit("mine_road", "north");
  await tapUntil("the road home", async () => [road5.x, road5.y], (s) => s.map === "hearthvale", 4, 60);
  await sleep(800);
  await tapUntil("the smithy", async () => [smithy5.x, smithy5.y], (s) => s.map === "smithy", 4, 60);
  await talkTo("smithy", "smith");
  if (!(await state()).flags.includes("spit_mended")) throw new Error("the spit isn't mended");
  await walkTo(smithyOut.x, smithyOut.y, "hearthvale");
  // 6. the feast, the tournament, Dad in private
  const inn5 = await exit("hearthvale", "inn");
  await tapUntil("the inn", async () => [inn5.x, inn5.y], (s) => s.map === "inn", 4, 60);
  // walking in on the feast starts it: the table laid, the guests sat round it
  await until("the feast", (s) => s.mode === "Talk", 20);
  await snap("feast");
  await talkThrough();
  if (!(await state()).flags.includes("feast")) throw new Error("no feast");
  await snap("after-the-feast");
  await walkTo(innOut5.x, innOut5.y, "hearthvale");
  const dummy5 = await thing("hearthvale", "training_dummy");
  await tapUntil("the dummy", async () => [dummy5.x, dummy5.y], (s) => s.mode !== "Explore");
  await talkThrough();
  await fight("pip_duel");
  await talkThrough();
  s = await state();
  console.log("after the duel:", s.objective, s.flags.includes("duel_lost") ? "(Pip won)" : "(you won)");
  if (!s.flags.includes("pip_duel")) throw new Error("no duel");
  const home5 = await exit("hearthvale", "cottage_blue");
  await tapUntil("home", async () => [home5.x, home5.y], (s) => s.map === "home", 4, 60);
  await talkTo("home", "bram");
  await snap("end-5");
  s = await state();
  console.log("end of stage 5:", s.objective, `level ${s.level}`, `xp ${s.xp}`, `gold ${s.gold}`);
  if (!s.flags.includes("ch5_done")) throw new Error("stage 5 not finished");
  await browser.close();
  server.close();
})().catch(async (e) => {
  console.error(e);
  process.exit(1);
});
