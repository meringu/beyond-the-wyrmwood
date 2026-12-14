// Plays chapter 1 in a phone-sized browser, tapping like a player, and saves screenshots on the way.
//
//   trunk build --release --dist /tmp/bw-dist
//   node tools/playtest.cjs /tmp/bw-dist [out-dir] [class 1-3]
//   FROM=cellar node tools/playtest.cjs ...   starts from a save in the inn with the rats job taken
//
// The game is opened with #test, which makes it write where the camera and hero are to local storage
// (src/debug.rs); taps are aimed from that. Exits non-zero if the chapter can't be finished.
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

(async () => {
  await new Promise((r) => server.listen(0, r));
  const port = server.address().port;
  const browser = await chromium.launch();
  const context = await browser.newContext({ viewport: { width: 844, height: 390 }, deviceScaleFactor: 3, hasTouch: true });
  await context.addInitScript(() => { delete ResizeObserverEntry.prototype.devicePixelContentBoxSize; });
  const page = await context.newPage();
  page.on("pageerror", (e) => console.log("page error:", e.message));
  await page.goto(`http://localhost:${port}/#test`);
  await page.evaluate(() => localStorage.clear());
  const from = process.env.FROM || "";
  if (from === "cellar") {
    const cls = ["Fighter", "Mage", "Rogue"][Number(classKey) - 1];
    const hp = { Fighter: 34, Mage: 28, Rogue: 30 }[cls];
    const story = { map: "inn", position: [144, 34], name: "Rowan", class: cls, hp, potions: 3, gold: 5,
      flags: ["intro", "bram_named", "hilde_named", "board", "dummy", "rats_quest"], objective: "Clear the rats from the inn's cellar" };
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
  const approach = async (x, y) => {
    for (let i = 0; i < 40; i++) {
      const s = await state();
      if (onScreen(s, x, y)) return;
      const cx = Math.max(s.cam[0] - s.view[0] / 2 + 30, Math.min(s.cam[0] + s.view[0] / 2 - 30, x));
      const cy = Math.max(s.cam[1] - s.view[1] / 2 + 30, Math.min(s.cam[1] + s.view[1] / 2 - 30, y));
      await rawTap(cx, cy);
      await sleep(1800);
    }
  };
  const tapWorld = async (x, y) => {
    await approach(x, y);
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
  // FRAMES=1: film the first moves of each fight with Chrome's screencast (every frame the page paints), saved as
  // <label>-NNN.jpg, to check the fight animation
  const film = async (label, ms) => {
    const cdp = await context.newCDPSession(page);
    let n = 0;
    const writes = [];
    cdp.on("Page.screencastFrame", (f) => {
      writes.push(fs.promises.writeFile(`${out}/${label}-${String(n++).padStart(3, "0")}.jpg`, Buffer.from(f.data, "base64")));
      cdp.send("Page.screencastFrameAck", { sessionId: f.sessionId }).catch(() => {});
    });
    await cdp.send("Page.startScreencast", { format: "jpeg", quality: 80, maxWidth: 844, maxHeight: 390 });
    await sleep(ms);
    await cdp.send("Page.stopScreencast");
    await Promise.all(writes);
    await cdp.detach();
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
  const walkTo = async (x, y, mapName, seconds = 40) => {
    await tapWorld(x, y);
    if (mapName) return until(`reach ${mapName}`, (s) => s.map === mapName, seconds);
  };
  const person = async (m, name) => (await map(m)).people.find((p) => p.name === name);
  const thing = async (m, name) => (await map(m)).things.find((p) => p.name === name);
  const exit = async (m, door) => (await map(m)).exits.find((e) => e.door === door);
  const talkTo = async (m, name, choices) => {
    const p = await person(m, name);
    await tapWorld(p.x, p.y + 12);
    await until(`talking to ${name}`, (s) => s.mode === "Talk", 40);
    return talkThrough(choices);
  };
  const fight = async (label) => {
    await until("a fight", (s) => s.mode === "Battle", 40);
    await sleep(2500);
    await snap(`${label}-start`);
    // plays like someone who reads the foes' next moves: guard the big ones, otherwise the class's combo
    // (keys: 1 attack, 2 and 3 the skills, 4 guard, 5 potion)
    let soaked = false;
    let moves = 0;
    for (let i = 0; i < 900; i++) {
      const s = await state();
      if (s.mode !== "Battle") return s;
      if (!s.waiting) { await key("Space"); await sleep(200); continue; }
      let k = "Digit1";
      const [hp, max, potions] = s.hero;
      if (hp * 3 < max && potions > 0) k = "Digit5";
      else if (s.danger) k = "Digit4";
      else if (classKey === "1") k = s.focus >= 2 ? "Digit2" : "Digit1";
      else if (classKey === "2") {
        if (!soaked && s.focus >= 1) { k = "Digit2"; soaked = true; }
        else if (soaked && s.focus >= 2) { k = "Digit3"; soaked = false; }
      } else k = s.focus >= 2 ? "Digit3" : "Digit1";
      await key(k);
      ++moves;
      if (moves <= 2 && process.env.FRAMES) await film(`${label}-move${moves}`, 2500);
      if (moves === 3) await snap(`${label}-turn`);
      await sleep(400);
    }
    throw new Error("fight never ended");
  };

  // 0. the title screen: Enter picks the first button (Continue with a save, else New game)
  await until("the title", (s) => s.mode === "Title", 90);
  await sleep(2500);
  await snap("title");
  await key("Enter");

  let s;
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
  await tapWorld(dummy.x, dummy.y);
  await until("the dummy", (s) => s.mode !== "Explore", 60);
  await talkThrough();
  s = await fight("dummy");
  await talkThrough();
  console.log("after the dummy:", (await state()).objective);
  // 5. the board, then Mum
  const board = await thing("hearthvale", "quest_board");
  await tapWorld(board.x, board.y);
  await until("the board", (s) => s.mode === "Talk", 60);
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
  for (const [id, x, y] of [["rats_1", 104, 44], ["rats_2", 184, 64], ["rat_king", 222, 88]]) {
    await tapWorld(x, y + 10);
    s = await fight(id);
    await talkThrough();
    s = await state();
    if (s.map !== "cellar") throw new Error(`lost to ${id}`);
    console.log(`after ${id}:`, s.hp, s.gold);
  }
  // 7. tell Mum, find Pip at the east end
  const ladder = (await map("cellar")).exits[0];
  await walkTo(ladder.x, ladder.y, "inn");
  await talkTo("inn", "hilde");
  const innExit = (await map("inn")).exits.find((e) => e.to === "hearthvale");
  await walkTo(innExit.x, innExit.y, "hearthvale");
  const pip = await person("hearthvale", "pip_gate");
  await tapWorld(pip.x, pip.y + 12);
  await until("Pip", (s) => s.mode === "Talk", 60);
  await snap("pip-gate");
  s = await talkThrough();
  await snap("end");
  console.log("end:", s.objective, s.flags);
  if (!s.flags.includes("pip_joined")) throw new Error("chapter 1 not finished");
  await browser.close();
  server.close();
})().catch(async (e) => {
  console.error(e);
  process.exit(1);
});
