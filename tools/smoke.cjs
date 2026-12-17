// The browser smoke test: loads saved states (tools/smoke-states.json: each area, each boss, key scenes), screenshots
// each with the phone sideways and upright, does the state's "do" (talk to someone, look at something, start a fight) and
// screenshots that too. It fails on a crash, a page error, or a view that doesn't fill the window. The story itself is
// played headlessly in `cargo test`, which also writes the saves this loads (docs/architecture.md, "Testing").
//
//   cargo test                                 writes target/smoke-saves/<Class>/<state>.json
//   trunk build --release --dist /tmp/bw-dist
//   node tools/smoke.cjs /tmp/bw-dist [out-dir] [class 1-3]
//
//   ONLY=golem-beaten,feast   just these states
//   SAVES=dir                 saves from elsewhere
//   DSF=3                     a 3x phone screen (2x is the default, and about three times quicker under a software GPU)
//   TIMES=1                   log how long each turn and screenshot takes
//   RELOAD=1                  reload the page for every state (slower: normally only the first one does)
//
// A state may have "shots": [1, 3]: screenshots after the 1st and 3rd tap of its talk, for what shows mid-talk.
//
// The page is opened with #test: the game then writes its state to local storage and takes orders from it (src/debug.rs).
const { chromium } = require("playwright");
const http = require("http");
const fs = require("fs");
const path = require("path");

const dist = process.argv[2] || "/tmp/bw-dist";
const out = process.argv[3] || "/tmp/smoke";
const heroClass = ["Fighter", "Mage", "Rogue"][Number(process.argv[4] || "2") - 1];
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
async function smoke({ page, state, until, key, talkThrough }) {
  const t0 = Date.now();
  const states = JSON.parse(fs.readFileSync(path.join(__dirname, "smoke-states.json")));
  const saves = process.env.SAVES || path.join(__dirname, "../target/smoke-saves", heroClass);
  const only = process.env.ONLY ? process.env.ONLY.split(",") : null;
  const sideways = { width: 844, height: 390 };
  const upright = { width: 390, height: 844 };
  const errors = [];  // a panic stops the wasm, so the game would only look frozen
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
    if (!fs.existsSync(file)) throw new Error(`no save ${file}: run \`cargo test\` first`);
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
        // after talking: everyone still there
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
  const browser = await chromium.launch();
  const context = await browser.newContext({ viewport: { width: 844, height: 390 }, deviceScaleFactor: Number(process.env.DSF || 2), hasTouch: true });
  await context.addInitScript(() => { delete ResizeObserverEntry.prototype.devicePixelContentBoxSize; });
  const page = await context.newPage();
  await page.goto(`http://localhost:${server.address().port}/#test`);
  await page.evaluate(() => localStorage.clear());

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
  const key = async (k) => { await page.keyboard.down(k); await sleep(90); await page.keyboard.up(k); await sleep(60); };
  const talkThrough = async () => {
    // Space through a talk, taking the first option at each choice
    for (let i = 0; i < 300; i++) {
      const s = await state();
      if (s.mode !== "Talk") return s;
      await key(s.choice ? "Digit1" : "Space");
      await sleep(150);
    }
    throw new Error("talk never ended");
  };

  await smoke({ page, state, until, key, talkThrough });
  await browser.close();
  server.close();
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
