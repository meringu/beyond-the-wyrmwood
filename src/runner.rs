//! The story runner: plays the story headlessly inside `cargo test`, in seconds, with no renderer. A script per
//! area (`src/runner/ch1.rs` ..) walks through doors, talks, looks, fights (playing sensibly, with scripted
//! choices) and reloads, the way a player would, and asserts what each beat should do: the goal line, flags, who
//! stands where, what moves. On every step the runner also checks what must always hold (`Run::check`):
//!
//! - the goal line names something that is there and can be reached now (each area's `goals` table);
//! - whoever speaks is on the map (or is Pip walking with you), and every name a line uses exists (`MENTIONS`);
//! - every door has a door back, open, that the hero can walk to from where they arrive; no map reached becomes
//!   unreachable, and home is always reachable;
//! - everyone on screen has a picture, from every side they can be turned to (Henry 2026-12-15: talking to the
//!   beaten golem made it vanish); a beaten boss stays, looking beaten, or the words say where it went;
//! - a game saved anywhere (every map arrived on, every checkpoint) loads back the same, on the same map.
//!
//! How a chapter adds its script: docs/design/story-runner.md.

use crate::battle::rules::{Fight, Outcome, finish};
use crate::live::{Do, Event, Live, SIDEWAYS};
use crate::map::{self, MAP_NAMES, Npc, body_sprite, face_towards};
use crate::nav::NavGrid;
use crate::player::FEET;
use crate::save::SaveData;
use crate::story::{Class, Step, Story};
use bevy::prelude::*;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

mod ch1;
mod ch2;
mod ch3;
mod ch4;
mod ch5;
mod ch6;
mod ch7;
mod ch8;
mod ch9;
mod ch10;
mod ch11;
mod ch12;
mod ch13;
mod ch14;
mod ch15;

/// Every area's script and tables, in the order they are played. A new area adds its module above and a line here.
pub const AREAS: &[&Area] = &[&ch1::AREA, &ch2::AREA, &ch3::AREA, &ch4::AREA, &ch5::AREA, &ch6::AREA, &ch7::AREA, &ch8::AREA, &ch9::AREA, &ch10::AREA, &ch11::AREA, &ch12::AREA, &ch13::AREA, &ch14::AREA, &ch15::AREA];

/// One area's part of the story: its script and what it adds to the runner's tables.
pub struct Area {
    pub name: &'static str,
    /// Plays the area from where the previous area's script ended.
    pub play: fn(&mut Run),
    /// Every goal line the area sets, and what it sends you to (matched by the start of the line).
    pub goals: &'static [(&'static str, Target)],
    /// The bosses beaten here, and what is left of them.
    pub bosses: &'static [Boss],
    /// Who speaks: the name on the line, and the people on the maps it can be.
    pub speakers: &'static [(&'static str, &'static [&'static str])],
    /// Names the area's lines use, and what each is.
    pub mentions: &'static [(&'static str, Is)],
}

/// What a goal line sends you to: it must be there, and reachable by open roads, while the line shows.
#[derive(Clone, Copy, Debug)]
pub enum Target {
    /// Someone to talk to (any one of them): on that map, present now.
    Talk(&'static str, &'static [&'static str]),
    /// Something to look at on that map.
    Look(&'static str, &'static str),
    /// One of these foes still standing on that map.
    Fight(&'static str, &'static [&'static str]),
    /// A door or road's end on that map (it may be closed: the goal is to get it opened).
    Door(&'static str, &'static str),
    /// Just get to that map.
    Map(&'static str),
    /// Nothing to do yet ("More of the story is on its way").
    Done,
}

/// A boss, and what happens to it once beaten: it stays where it fell (`remains`, a person on the map you can
/// look at, from the moment it is beaten), or the lines that win it say where it went (`leaves`).
pub struct Boss {
    pub fight: &'static str,
    pub map: &'static str,
    pub remains: Option<&'static str>,
    pub leaves: &'static str,
}

/// What a name used in a line is.
#[derive(Clone, Copy, Debug)]
pub enum Is {
    /// Someone standing on some map (their id).
    Person(&'static str),
    /// A map.
    Map(&'static str),
    /// A thing to look at, or an object, on a map.
    Thing(&'static str, &'static str),
    /// A fight.
    Foe(&'static str),
    /// Something the story keeps as a flag (the Harvest Feast).
    Flag(&'static str),
    /// Named but not in the game, on purpose, and the lines say so (why).
    Absent(&'static str),
    /// An ordinary word with a capital (a title, a sign's words).
    Word,
}

/// A saved moment a script names, to start a run from (`Run::at`) and for the browser smoke test.
#[derive(Clone)]
pub struct Checkpoint {
    pub name: String,
    pub story: Story,
}

/// One playthrough.
pub struct Run {
    pub story: Story,
    /// Where the hero's feet are.
    pub feet: Vec2,
    pub class: Class,
    /// Scripted answers for the next choices (by the start of the option's label); the first option otherwise.
    picks: VecDeque<String>,
    /// The lines heard during the last action: (who, the line).
    pub heard: Vec<(&'static str, String)>,
    /// What was said after fights the live game walked into on the way to something else.
    met: BTreeMap<String, Vec<(&'static str, String)>>,
    /// What the script is doing, for messages.
    doing: String,
    area: &'static str,
    /// Maps reached so far: none may become unreachable.
    reached: BTreeSet<String>,
    pub checkpoints: Vec<Checkpoint>,
    /// Stop once this checkpoint is reached (`Run::at`).
    stop: Option<String>,
    /// Reached it: every action and check from here on does nothing.
    stopped: bool,
    /// Played by taps in the real game (src/live.rs), rather than by working the story out.
    live: Option<Live>,
    /// The way the phone is held, for the live game.
    held: Vec2,
    /// Begin the live game at this checkpoint (the scripts up to it are skipped, its story worked out).
    from: Option<String>,
}

impl Run {
    /// A new game, at home on the first morning, playing as `class`.
    pub fn new(class: Class) -> Self {
        let story = Story::default();
        let feet = Vec2::from_array(story.position) + FEET;
        let mut run = Run {
            story,
            feet,
            class,
            picks: VecDeque::new(),
            heard: vec![],
            met: BTreeMap::new(),
            doing: "a new game".into(),
            area: "",
            reached: BTreeSet::from(["home".to_string()]),
            checkpoints: vec![],
            stop: None,
            stopped: false,
            live: None,
            held: SIDEWAYS,
            from: None,
        };
        // what the title's New game does: the first map's words on arriving
        let steps = run.story.arrive("home", "");
        run.play(steps);
        run.check();
        run
    }

    /// A game loaded from a save, as the title's Continue loads it.
    pub fn load(json: &str, class: Class) -> Self {
        let data = SaveData::from_json(json).expect("the save loads");
        let mut run = Run::new(class);
        run.story = data.story;
        run.doing = "a loaded game".into();
        run.reached = run.open_maps(&run.story.map.clone());
        run.restore();
        run
    }

    /// A game at a script's checkpoint (played from the start up to it), to try something from there.
    pub fn at(checkpoint: &str, class: Class) -> Self {
        let mut run = Run::new(class);
        run.stop = Some(checkpoint.to_string());
        for area in AREAS {
            run.area = area.name;
            (area.play)(&mut run);
        }
        if !run.stopped {
            panic!("no script has a checkpoint called {checkpoint}");
        }
        run.stop = None;
        run.stopped = false;
        run.doing = format!("from {checkpoint}");
        run
    }

    /// Play every area's script, start to end.
    pub fn whole_story(class: Class) -> Self {
        let mut run = Run::new(class);
        for area in AREAS {
            run.area = area.name;
            (area.play)(&mut run);
        }
        run
    }

    /// The whole story played by taps in the real game, from the title's New game, or from a checkpoint's save with
    /// Continue.
    pub fn by_taps(class: Class, held: Vec2, from: Option<&str>) -> Self {
        crate::save::storage::clear();
        let mut run = match from {
            Some(name) => {
                let at = Run::at(name, class);
                crate::save::storage::write(0, &Run::save_of(&at.story)).unwrap();
                at
            }
            None => Run::new(class),
        };
        run.held = held;
        run.checkpoints.clear();
        if let Some(name) = from {
            run.stopped = true;
            run.from = Some(name.into());
        } else {
            run.begin("New game".into());
            run.story = Story::default();
            run.open_game("New game");
        }
        for area in AREAS {
            run.area = area.name;
            (area.play)(&mut run);
        }
        run
    }

    /// Open the game at the title, start it with this button, and see through whatever is said.
    fn open_game(&mut self, button: &str) {
        let (frames, taps) = self.live.take().map_or((0, 0), |l| (l.frames, l.taps));
        let mut live = Live::open(self.held);
        (live.frames, live.taps) = (live.frames + frames, live.taps + taps);
        live.begin();
        if let Err(e) = live.start(button) {
            self.fail(e);
        }
        self.live = Some(live);
        self.live_out(None);
    }

    /// Do something in the real game, if this run is played there: true once it's done.
    fn live(&mut self, action: Do) -> bool {
        let Some(live) = &mut self.live else { return false };
        live.begin();
        self.live_out(Some(action));
        true
    }

    /// Play the real game on until it is back to walking about with the action done.
    fn live_out(&mut self, action: Option<Do>) {
        let before = self.story.clone();
        loop {
            let live = self.live.as_mut().unwrap();
            let next = live.next(action);
            self.story = live.story().clone();
            match next {
                Ok(Event::Line(who, text)) => {
                    self.speaker_is_here(who, &text);
                    self.heard.push((who, text));
                }
                Ok(Event::Choice(labels)) => {
                    let i = match self.picks.pop_front() {
                        Some(p) => labels.iter().position(|l| l.starts_with(&p)).unwrap_or_else(|| self.fail(format!("no option {p:?} in {labels:?}"))),
                        None => 0,
                    };
                    self.heard.push(("", format!("> {}", labels[i])));
                    self.live.as_mut().unwrap().choose(i);
                }
                Ok(Event::Credits) => {}
                Ok(Event::Done) => break,
                Err(e) => {
                    let report = self.live.as_mut().unwrap().report();
                    self.fail(format!("{e}\n  {report}"));
                }
            }
        }
        let live = self.live.as_mut().unwrap();
        self.story = live.story().clone();
        self.feet = live.feet();
        self.story.position = (self.feet - FEET).to_array();
        for f in before.foes(&before.map) {
            if self.story.has(f.id) && action != Some(Do::Fight(f.id)) {
                self.met.insert(f.id.to_string(), self.heard.clone());
            }
        }
        // TRACE=1: every action as it is done, where the hero stands and what it fought on the way
        if std::env::var("TRACE").is_ok() {
            eprintln!("[{} {:?}] {} -> {:.0} on {}, met {:?}", self.area, self.class, self.doing, self.feet, self.story.map, self.met.keys());
        }
    }

    fn fail(&self, msg: impl std::fmt::Display) -> ! {
        panic!(
            "[{} as {:?}] {} (on {}, goal {:?}): {msg}",
            self.area, self.class, self.doing, self.story.map, self.story.objective
        );
    }

    fn begin(&mut self, doing: String) {
        // SCRIPT=1: everything said, in the order a player hears it, for reading the story through
        if std::env::var("SCRIPT").is_ok() && !self.stopped && !self.heard.is_empty() {
            eprintln!("# {} @{} ({})", self.doing, self.story.map, self.story.objective);
            for (who, text) in &self.heard {
                eprintln!("{who}: {text}");
            }
        }
        self.doing = doing;
        self.heard.clear();
    }

    fn map(&self) -> &'static map::MapData {
        map::get(&self.story.map)
    }

    /// The walking grid of the map the hero is on, with whoever stands there now.
    fn grid(&self) -> NavGrid {
        let m = self.map();
        let mut nav = NavGrid::for_size(Vec2::new(m.width, m.height));
        let (story, name) = (&self.story, self.story.map.clone());
        map::block(m, &mut nav, &|who| story.present(&name, who));
        nav
    }

    /// Walk to within `reach` of `at`, keeping off the doors on the way as the game does. Fails if there is no way.
    fn walk(&mut self, at: Vec2, reach: f32, what: &str) {
        let nav = self.grid();
        let doors: Vec<Vec2> = self
            .map()
            .exits
            .iter()
            .map(|e| Vec2::new(e.x, e.y))
            .filter(|d| d.distance(at) > 1.0)
            .collect();
        let try_on = |nav: &NavGrid| {
            nav.reach(self.feet, at, reach).map(|(c, _)| nav.centre(c)).filter(|p| p.distance(at) <= reach + SLACK)
        };
        let Some(to) = try_on(&nav.avoiding(&doors, crate::interact::DOOR_KEEP, self.feet)).or_else(|| try_on(&nav))
        else {
            self.fail(format!("can't walk from {} to {what} at {at}", self.feet));
        };
        self.feet = to;
        self.story.position = (to - FEET).to_array();
    }

    // ---- what a player does

    /// Walk through a door (or a road's end) on this map: it must be open.
    pub fn go(&mut self, door: &str) -> &mut Self {
        if self.stopped {
            return self;
        }
        self.begin(format!("go through {door}"));
        let from = self.story.map.clone();
        let Some(exit) = self.map().exits.iter().find(|e| e.door == door).cloned() else {
            self.fail(format!("{from} has no door {door}"));
        };
        if self.live.is_none() {
            self.walk(Vec2::new(exit.x, exit.y), crate::interact::EXIT_RADIUS, door);
        }
        if let Some(lines) = self.story.road_closed(door) {
            let said: Vec<String> = lines.iter().filter_map(|s| if let Step::Say(_, t) = s { Some(t.clone()) } else { None }).collect();
            self.fail(format!("the way is closed: {said:?}"));
        }
        let arrive = Vec2::from_array(exit.arrive.unwrap_or_else(|| self.fail("the door leads nowhere")));
        // (Hearthvale's roads lead to the burnt town once the purge has come)
        let to = self.story.destination(&exit.to);
        self.reached.insert(to.clone());
        if self.live(Do::Go(door)) {
            if self.story.map != to {
                self.fail(format!("the door led to {}, not {to}", self.story.map));
            }
        } else {
            self.story.map = to.clone();
            self.feet = arrive;
            self.story.position = (arrive - FEET).to_array();
            let steps = self.story.arrive(&to, door);
            self.play(steps);
        }
        // a door back, open, that the hero can walk to from where they came in
        let back = self.map().exits.iter().find(|e| e.door == door && self.story.destination(&e.to) == from);
        let Some(back) = back else { self.fail(format!("no door {door} back to {from}")) };
        if self.story.road_closed(door).is_some() {
            self.fail(format!("the door {door} back to {from} is closed"));
        }
        let nav = self.grid();
        let spot = Vec2::new(back.x, back.y);
        if !can_walk(&nav, arrive, spot, crate::interact::EXIT_RADIUS) {
            self.fail(format!("can't walk from {arrive} back to the door {door}"));
        }
        self.save_and_load();
        self.check();
        self
    }

    /// Walk to a map by open roads, through as many doors as it takes.
    pub fn travel(&mut self, to: &str) -> &mut Self {
        if self.stopped {
            return self;
        }
        let route = self.route(to).unwrap_or_else(|| {
            self.begin(format!("travel to {to}"));
            self.fail("no open way there")
        });
        for door in route {
            self.go(&door);
        }
        self
    }

    /// The doors to go through to reach a map by open roads, fewest first.
    fn route(&self, to: &str) -> Option<Vec<String>> {
        let mut prev: BTreeMap<String, (String, String)> = BTreeMap::new();
        let mut todo = VecDeque::from([self.story.map.clone()]);
        let mut seen = BTreeSet::from([self.story.map.clone()]);
        while let Some(m) = todo.pop_front() {
            if m == to {
                let mut doors = vec![];
                let mut at = m;
                while let Some((from, door)) = prev.get(&at) {
                    doors.push(door.clone());
                    at = from.clone();
                }
                doors.reverse();
                return Some(doors);
            }
            for e in &map::get(&m).exits {
                let to = self.story.destination(&e.to);
                if self.story.road_closed(&e.door).is_none() && seen.insert(to.clone()) {
                    prev.insert(to.clone(), (m.clone(), e.door.clone()));
                    todo.push_back(to);
                }
            }
        }
        None
    }

    /// Walk onto a door that is closed: hear why (some closed roads do something, like the guard reading the
    /// permit), and step back.
    pub fn bump(&mut self, door: &str) -> &mut Self {
        if self.stopped {
            return self;
        }
        self.begin(format!("try the closed {door}"));
        let Some(exit) = self.map().exits.iter().find(|e| e.door == door).cloned() else {
            self.fail(format!("no door {door} here"));
        };
        let Some(lines) = self.story.road_closed(door) else {
            if self.met.is_empty() {
                self.fail("it's open");
            }
            // the foe that held it was met on the way, and beaten
            return self;
        };
        if self.live(Do::Bump(door)) {
            self.check();
            return self;
        }
        self.walk(Vec2::new(exit.x, exit.y), crate::interact::EXIT_RADIUS, door);
        // stepped back towards the middle, as the game does
        let m = self.map();
        let back = self.feet + (Vec2::new(m.width, m.height) / 2.0 - self.feet).normalize_or_zero() * 24.0;
        if self.grid().walkable(self.grid().cell_at(back)) {
            self.feet = back;
            self.story.position = (back - FEET).to_array();
        }
        self.play(lines);
        self.check();
        self
    }

    /// Walk up to someone on this map and talk to them.
    pub fn talk(&mut self, who: &str) -> &mut Self {
        if self.stopped {
            return self;
        }
        self.begin(format!("talk to {who}"));
        let Some(p) = self.map().people.iter().find(|p| p.name == who) else {
            self.fail(format!("nobody called {who} on this map"));
        };
        if !self.story.present(&self.story.map, who) {
            self.fail(format!("{who} isn't here now"));
        }
        if self.live(Do::Talk(who)) {
            self.check();
            return self;
        }
        let at = Vec2::new(p.x, p.y);
        self.walk(at, crate::interact::NEAR, who);
        // they turn to face you: from that side too, they have a picture
        let npc = Npc { name: p.name.clone(), sprite: body_sprite(&p.sprite), feet: at, width: p.w };
        if let Some(turned) = face_towards(&npc, self.feet)
            && !exists(&turned)
        {
            self.fail(format!("{who} turns to face you and vanishes: no picture {turned}"));
        }
        let steps = self.story.talk(who);
        self.play(steps);
        self.check();
        self
    }

    /// Walk up to something on this map and look at it.
    pub fn look(&mut self, thing: &str) -> &mut Self {
        if self.stopped {
            return self;
        }
        self.begin(format!("look at {thing}"));
        let Some(t) = self.map().things.iter().find(|t| t.name == thing) else {
            self.fail(format!("nothing called {thing} to look at here"));
        };
        if !self.story.tappable(thing) {
            self.fail(format!("{thing} is an open way now: a tap goes through it"));
        }
        if self.live(Do::Look(thing)) {
            self.check();
            return self;
        }
        self.walk(Vec2::new(t.x, t.y), crate::interact::NEAR, thing);
        let steps = self.story.look(thing, &self.story.map.clone());
        self.play(steps);
        self.check();
        self
    }

    /// Walk into a foe on this map and win the fight.
    pub fn fight(&mut self, foe: &str) -> &mut Self {
        if self.stopped {
            return self;
        }
        self.begin(format!("fight {foe}"));
        if self.live.is_some() && self.story.has(foe) {
            // it was walked into on the way to something else, and beaten then
            self.heard = self.met.remove(foe).unwrap_or_default();
            return self;
        }
        let here = self.story.foes(&self.story.map.clone());
        let Some(f) = here.iter().find(|f| f.id == foe) else {
            let left: Vec<&str> = here.iter().map(|f| f.id).collect();
            self.fail(format!("no {foe} here (foes here: {left:?})"));
        };
        if self.live(Do::Fight(foe)) {
            self.check();
            return self;
        }
        let at = f.feet;
        self.walk(at, crate::interact::FOE_RADIUS, foe);
        self.battle(foe);
        self.check();
        self
    }

    /// Answer the next choices with these (each the start of an option's label; `{class}` is the run's class).
    pub fn pick(&mut self, labels: &[&str]) -> &mut Self {
        if self.stopped {
            return self;
        }
        let class = self.class.name();
        self.picks.extend(labels.iter().map(|l| l.replace("{class}", class)));
        self
    }

    /// Save, reload the page and Continue: the same game on the same map.
    pub fn reload(&mut self) -> &mut Self {
        if self.stopped {
            return self;
        }
        self.begin("reload".into());
        if self.live.is_some() {
            // the page reloaded: the game opened afresh on its own save, and Continue
            let before = self.story.clone();
            self.open_game("Continue");
            if self.story.flags != before.flags || self.story.map != before.map {
                self.fail(format!("a reload changed the game: {}", differences(&before, &self.story)));
            }
            self.check();
            return self;
        }
        self.save_and_load();
        self.restore();
        self.check();
        self
    }

    /// Name this moment: `Run::at` can start from it, and the smoke test can load it (tools/smoke-states.json).
    pub fn checkpoint(&mut self, name: &str) -> &mut Self {
        if self.from.as_deref() == Some(name) {
            // the live game starts here, on this checkpoint's save
            self.from = None;
            self.stopped = false;
            self.picks.clear();
            self.begin(format!("continue from {name}"));
            self.open_game("Continue");
            return self;
        }
        if self.stopped {
            return self;
        }
        self.begin(format!("checkpoint {name}"));
        if self.checkpoints.iter().any(|c| c.name == name) {
            self.fail("two checkpoints with this name");
        }
        self.save_and_load();
        self.roads_both_ways();
        self.checkpoints.push(Checkpoint { name: name.into(), story: self.story.clone() });
        if self.stop.as_deref() == Some(name) {
            self.stopped = true;
        }
        self
    }

    // ---- what a script asserts

    /// The goal line reads exactly this.
    pub fn goal(&mut self, text: &str) -> &mut Self {
        if self.stopped {
            return self;
        }
        // played live, a foe met on the way may have been counted already
        let read = |s: &str| -> String {
            s.chars().filter(|c| self.met.is_empty() || !c.is_ascii_digit()).collect()
        };
        if read(&self.story.objective) != read(text) {
            self.fail(format!("the goal line is {:?}, expected {text:?}", self.story.objective));
        }
        self
    }

    /// One of the lines just heard has this in it.
    pub fn said(&mut self, part: &str) -> &mut Self {
        if self.stopped {
            return self;
        }
        if !self.heard.iter().any(|(_, t)| t.contains(part)) {
            self.fail(format!("nobody said {part:?}; heard {:?}", self.heard));
        }
        self
    }

    /// The story has these flags.
    pub fn has(&mut self, flags: &[&str]) -> &mut Self {
        if self.stopped {
            return self;
        }
        for f in flags {
            if !self.story.has(f) {
                self.fail(format!("no flag {f}"));
            }
        }
        self
    }

    /// The story doesn't have these flags.
    pub fn lacks(&mut self, flags: &[&str]) -> &mut Self {
        if self.stopped {
            return self;
        }
        for f in flags {
            if self.story.has(f) {
                self.fail(format!("flag {f} set too soon"));
            }
        }
        self
    }

    /// The hero is on this map.
    pub fn on(&mut self, map: &str) -> &mut Self {
        if self.stopped {
            return self;
        }
        if self.story.map != map {
            self.fail(format!("expected to be on {map}"));
        }
        self
    }

    /// Something that moves on a map (its `animations`) is moving, or standing still.
    pub fn moving(&mut self, map: &str, what: &str, moving: bool) -> &mut Self {
        if self.stopped {
            return self;
        }
        if !map::get(map).animations.iter().any(|a| a.name == what) {
            self.fail(format!("{map} has no {what} that moves"));
        }
        if self.story.animated(map, what) != moving {
            self.fail(format!("{map}'s {what} should be {}", if moving { "moving" } else { "still" }));
        }
        self
    }

    /// The river on a map runs, or lies still.
    pub fn flowing(&mut self, map: &str, flowing: bool) -> &mut Self {
        if self.stopped {
            return self;
        }
        if self.story.flowing(map) != flowing {
            self.fail(format!("{map}'s river should be {}", if flowing { "flowing" } else { "still" }));
        }
        self
    }

    /// Someone stands on a map, or doesn't.
    pub fn present(&mut self, map: &str, who: &str, there: bool) -> &mut Self {
        if self.stopped {
            return self;
        }
        if !map::get(map).people.iter().any(|p| p.name == who) {
            self.fail(format!("{map} has nobody called {who}"));
        }
        if self.story.present(map, who) != there {
            self.fail(format!("{who} should {}be on {map}", if there { "" } else { "not " }));
        }
        self
    }

    /// Pip walks with you on this map, or doesn't.
    pub fn pip(&mut self, along: bool) -> &mut Self {
        if self.stopped {
            return self;
        }
        if self.story.pip_along(&self.story.map) != along {
            self.fail(format!("Pip should {}be with you", if along { "" } else { "not " }));
        }
        self
    }

    /// A foe still stands on this map, or doesn't.
    pub fn foe(&mut self, foe: &str, there: bool) -> &mut Self {
        if self.stopped {
            return self;
        }
        if self.story.foes(&self.story.map).iter().any(|f| f.id == foe) != there {
            self.fail(format!("{foe} should {}be here", if there { "" } else { "not " }));
        }
        self
    }

    /// Whatever else a script wants to check, with the story at hand.
    pub fn expect(&mut self, what: &str, ok: impl Fn(&Story) -> bool) -> &mut Self {
        if self.stopped {
            return self;
        }
        if !ok(&self.story) {
            self.fail(format!("expected {what}"));
        }
        self
    }

    // ---- playing steps

    /// Play steps as the talk box does: lines heard, choices answered, fights fought.
    fn play(&mut self, steps: Vec<Step>) {
        let mut queue: VecDeque<Step> = steps.into();
        while let Some(step) = queue.pop_front() {
            match step {
                Step::Say(who, text) => {
                    let text = self.story.fill(&text);
                    self.speaker_is_here(who, &text);
                    self.heard.push((who, text));
                }
                Step::Choose(options) => {
                    let pick = self.picks.pop_front();
                    let i = match &pick {
                        Some(p) => options.iter().position(|(l, _)| l.starts_with(p.as_str())).unwrap_or_else(|| {
                            let labels: Vec<&String> = options.iter().map(|(l, _)| l).collect();
                            self.fail(format!("no option {p:?} in {labels:?}"))
                        }),
                        None => 0,
                    };
                    let (label, then) = options.into_iter().nth(i).unwrap();
                    self.heard.push(("", format!("> {label}")));
                    for s in then.into_iter().rev() {
                        queue.push_front(s);
                    }
                }
                step => {
                    let done = self.story.apply(step);
                    if let Some(feet) = done.place {
                        self.feet = feet;
                    }
                    if let Some(id) = done.fight {
                        queue.clear();
                        // a fight that starts mid-talk is a checkpoint of its own: the foe is there to fight
                        let name = format!("before-{id}");
                        if self.checkpoints.iter().all(|c| c.name != name) {
                            self.checkpoints.push(Checkpoint { name: name.clone(), story: self.story.clone() });
                        }
                        if self.stop == Some(name) {
                            self.stopped = true;
                            return;
                        }
                        self.battle(id);
                    }
                    if done.ending.is_some() {
                        queue.clear();
                    }
                    for s in done.then.into_iter().rev() {
                        queue.push_front(s);
                    }
                }
            }
        }
    }

    /// Fight, playing sensibly, and play what is said after. Losing fails the run, except the friendly duel.
    fn battle(&mut self, id: &str) {
        let mut fight = Fight::new(id, &self.story);
        let mut soaked = false;
        while fight.outcome() == Outcome::Going {
            if fight.turn > 80 {
                self.fail(format!("the fight with {id} never ends"));
            }
            let (action, target) = fight.sensible(&mut soaked);
            fight.play(action, target);
        }
        let outcome = fight.outcome();
        if outcome == Outcome::Lost && id != "pip_duel" {
            self.fail(format!(
                "lost to {id} at level {}, {} health, {} potions",
                self.story.level(),
                self.story.hp,
                self.story.potions
            ));
        }
        let done = finish(&fight, &mut self.story);
        if done.blackout {
            self.story.map = self.story.home_map().into();
            self.feet = Vec2::from_array(map::get(self.story.home_map()).spawn);
            self.story.position = (self.feet - FEET).to_array();
        }
        let start = self.heard.len();
        self.play(done.steps);
        // a beaten boss either stays where it fell, or the words say where it went
        for boss in AREAS.iter().flat_map(|a| a.bosses).filter(|b| b.fight == id) {
            if boss.remains.is_none() && !self.heard[start..].iter().any(|(_, t)| t.contains(boss.leaves)) {
                self.fail(format!("{id} is beaten and gone, and nobody says {:?}", boss.leaves));
            }
        }
    }

    /// Whoever speaks a line is here: on this map now, or Pip walking with you.
    fn speaker_is_here(&self, who: &str, text: &str) {
        if who.is_empty() || (who == "Pip" && self.story.pip_along(&self.story.map)) {
            return;
        }
        let ids: Vec<&str> = AREAS.iter().flat_map(|a| a.speakers).filter(|(n, _)| *n == who).flat_map(|(_, ids)| ids.iter().copied()).collect();
        if ids.is_empty() {
            self.fail(format!("{who} speaks ({text:?}) but no area's speakers table has them"));
        }
        let m = self.map();
        if !ids.iter().any(|id| m.people.iter().any(|p| p.name == *id) && self.story.present(&self.story.map, id)) {
            self.fail(format!("{who} says {text:?} but isn't here"));
        }
    }

    // ---- what always holds

    /// Checked after every action.
    fn check(&mut self) {
        self.goal_is_there();
        self.cast_on_screen();
        self.bosses_stay_or_go();
        if self.story.has("pip_joined") && self.story.objective != self.story.goal() {
            self.fail(format!("the goal line {:?} would read {:?} after a reload", self.story.objective, self.story.goal()));
        }
    }

    /// The goal line names something that is there, and reachable by open roads from here.
    fn goal_is_there(&self) {
        let goal = &self.story.objective;
        if goal.is_empty() {
            return;
        }
        if goal.starts_with("Meet Pip") && self.story.pip_along(&self.story.map) {
            self.fail(format!("the goal line is {goal:?}, and Pip is walking right behind you"));
        }
        let Some((_, target)) = AREAS.iter().flat_map(|a| a.goals).find(|(start, _)| goal.starts_with(start)) else {
            self.fail(format!("the goal line {goal:?} is in no area's goals table"));
        };
        let open = self.open_maps(&self.story.map);
        let reachable = |m: &str| {
            if !open.contains(m) {
                self.fail(format!("the goal line {goal:?} sends you to {m}, which you can't get to"));
            }
        };
        match *target {
            Target::Talk(m, who) => {
                reachable(m);
                if !who.iter().any(|w| map::get(m).people.iter().any(|p| p.name == *w) && self.story.present(m, w)) {
                    self.fail(format!("the goal line {goal:?} sends you to {who:?} on {m}, and nobody is there"));
                }
            }
            Target::Look(m, thing) => {
                reachable(m);
                if !map::get(m).things.iter().any(|t| t.name == thing) {
                    self.fail(format!("the goal line {goal:?} sends you to look at {thing} on {m}: no such thing"));
                }
            }
            Target::Fight(m, foes) => {
                reachable(m);
                if !self.story.foes(m).iter().any(|f| foes.contains(&f.id)) {
                    self.fail(format!("the goal line {goal:?} sends you to fight on {m}, and none of {foes:?} is there"));
                }
            }
            Target::Door(m, door) => {
                reachable(m);
                if !map::get(m).exits.iter().any(|e| e.door == door) {
                    self.fail(format!("the goal line {goal:?} names the door {door} on {m}: there is none"));
                }
            }
            Target::Map(m) => reachable(m),
            Target::Done => {}
        }
    }

    /// Everyone and every foe on this map has a picture, from every side they can be turned to.
    fn cast_on_screen(&self) {
        let m = self.map();
        for p in m.people.iter().filter(|p| self.story.present(&self.story.map, &p.name)) {
            if !exists(&p.sprite) {
                self.fail(format!("{} has no picture {}", p.name, p.sprite));
            }
            let npc = Npc { name: p.name.clone(), sprite: body_sprite(&p.sprite), feet: Vec2::new(p.x, p.y), width: p.w };
            for d in 0..8 {
                let a = d as f32 * std::f32::consts::FRAC_PI_4;
                if let Some(turned) = face_towards(&npc, npc.feet + Vec2::new(a.cos(), a.sin()) * 20.0)
                    && !exists(&turned)
                {
                    self.fail(format!("{} vanishes when talked to from that side: no picture {turned}", p.name));
                }
            }
        }
        for f in self.story.foes(&self.story.map) {
            if !exists(f.sprite) {
                self.fail(format!("the foe {} has no picture {}", f.id, f.sprite));
            }
        }
    }

    /// A beaten boss is off its map; what stays of it is there from then on, and not before.
    fn bosses_stay_or_go(&self) {
        for boss in AREAS.iter().flat_map(|a| a.bosses) {
            let beaten = self.story.has(boss.fight);
            if beaten && self.story.foes(boss.map).iter().any(|f| f.id == boss.fight) {
                self.fail(format!("{} is beaten and still stands on {}", boss.fight, boss.map));
            }
            if let Some(r) = boss.remains {
                let Some(p) = map::get(boss.map).people.iter().find(|p| p.name == r) else {
                    self.fail(format!("{}'s remains {r} aren't on {}", boss.fight, boss.map));
                };
                if self.story.present(boss.map, r) != beaten {
                    self.fail(format!("{r} (what's left of {}) shows {} the fight", boss.fight, if beaten { "only before" } else { "before" }));
                }
                if !exists(&p.sprite) {
                    self.fail(format!("{r} has no picture"));
                }
            }
        }
    }

    /// The maps you can walk to from `from` with the roads the story has open.
    pub fn open_maps(&self, from: &str) -> BTreeSet<String> {
        let mut seen = BTreeSet::from([from.to_string()]);
        let mut todo = vec![from.to_string()];
        while let Some(m) = todo.pop() {
            for e in &map::get(&m).exits {
                let to = self.story.destination(&e.to);
                if self.story.road_closed(&e.door).is_none() && seen.insert(to.clone()) {
                    todo.push(to);
                }
            }
        }
        seen
    }

    /// Every map reached so far can still be reached, home can be reached from each, and every open door on them
    /// has its door back, which the hero can walk to from where they come in.
    fn roads_both_ways(&mut self) {
        let open = self.open_maps(&self.story.map);
        // (the purge takes places out of the game on purpose: `Story::lost`)
        if let Some(lost) = self.reached.difference(&open).find(|m| !self.story.lost(m)) {
            self.fail(format!("{lost} can't be reached any more"));
        }
        for m in &open {
            if !self.open_maps(m).contains(self.story.home_map()) {
                self.fail(format!("no way home from {m}"));
            }
            for e in map::get(m).exits.iter().filter(|e| self.story.road_closed(&e.door).is_none()) {
                let dest = self.story.destination(&e.to);
                let to = map::get(&dest);
                let Some(back) = to.exits.iter().find(|b| b.door == e.door && self.story.destination(&b.to) == *m) else {
                    self.fail(format!("{m}: the door {} to {dest} has no way back", e.door));
                };
                let mut nav = NavGrid::for_size(Vec2::new(to.width, to.height));
                map::block(to, &mut nav, &|who| self.story.present(&dest, who));
                let arrive = Vec2::from_array(e.arrive.unwrap());
                let spot = Vec2::new(back.x, back.y);
                if !can_walk(&nav, arrive, spot, crate::interact::EXIT_RADIUS) {
                    self.fail(format!("{dest}: arriving from {m}, the door {} back can't be walked to", e.door));
                }
            }
        }
        self.reached = open;
    }

    /// Save, and load the save back: the same story, on the same map, standing on free ground off every door.
    fn save_and_load(&self) {
        let json = SaveData { story: self.story.clone(), ..default() }.to_json();
        let loaded = SaveData::from_json(&json).unwrap_or_else(|| self.fail("the save doesn't load"));
        if loaded.story != self.story {
            self.fail(format!("the save loads back different: {}", differences(&self.story, &loaded.story)));
        }
        let nav = self.grid();
        let at = crate::player::restore_feet(loaded.story.position, &loaded.story.map, &nav);
        if !nav.walkable(nav.cell_at(at)) {
            self.fail(format!("a save here loads into a wall at {at}"));
        }
        if at.distance(self.feet) > 24.0 {
            self.fail(format!("a save at {} loads at {at}", self.feet));
        }
    }

    /// After loading: the map's words on arriving, as the title's Continue does.
    fn restore(&mut self) {
        let nav = self.grid();
        self.feet = crate::player::restore_feet(self.story.position, &self.story.map, &nav);
        let steps = self.story.arrive(&self.story.map.clone(), "");
        self.play(steps);
    }

    /// The save of a checkpoint, as the game writes it.
    pub fn save_of(story: &Story) -> String {
        SaveData { story: story.clone(), ..default() }.to_json()
    }
}

/// How much further than the walking grid the hero's feet get: the grid keeps cell middles `nav::CLEAR` off
/// anything solid, and the feet press on up to it (a door at the foot of a building, the mill's, is stepped on so).
const SLACK: f32 = crate::nav::CLEAR + 1.0;

/// Whether the hero can walk from `from` to within `reach` of `to` on this grid.
fn can_walk(nav: &NavGrid, from: Vec2, to: Vec2, reach: f32) -> bool {
    nav.reach(from, to, reach).is_some_and(|(c, _)| nav.centre(c).distance(to) <= reach + SLACK)
}

fn exists(asset: &str) -> bool {
    std::path::Path::new("assets").join(asset).exists()
}

/// What differs between two stories, for messages.
fn differences(a: &Story, b: &Story) -> String {
    let ja = serde_json::to_value(a).unwrap();
    let jb = serde_json::to_value(b).unwrap();
    let (serde_json::Value::Object(ma), serde_json::Value::Object(mb)) = (ja, jb) else { return String::new() };
    ma.iter().filter(|(k, v)| mb.get(*k) != Some(v)).map(|(k, v)| format!("{k}: {v} -> {}", mb[k])).collect::<Vec<_>>().join(", ")
}

/// One entry of the smoke test's list (tools/smoke-states.json).
#[derive(serde::Deserialize)]
struct SmokeState {
    name: String,
    checkpoint: String,
    #[serde(default, rename = "do")]
    act: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole story, start to end, as each class: every script's beats, every check on every step.
    #[test]
    fn the_story_plays_through() {
        for class in Class::ALL {
            let run = Run::whole_story(class);
            assert!(run.story.has("director"), "{class:?}: the story didn't get to the end");
        }
    }

    /// The whole game played by taps (src/live.rs), from New game to the last ending: the real app, walking, tapping,
    /// talking and fighting, with the phone held this way. `FROM=<checkpoint>` starts from there instead, for trying a
    /// fix without playing up to it.
    fn by_taps(class: Class, held: Vec2) {
        let t = std::time::Instant::now();
        let from = std::env::var("FROM").ok();
        let mut run = Run::by_taps(class, held, from.as_deref());
        assert!(run.story.has("seen_open") && run.story.has("seen_free"), "{class:?}: the game wasn't finished");
        let live = run.live.as_mut().unwrap();
        println!("{class:?} {held}: {:.0} minutes of play, {} taps, in {:.1} s", live.seconds() / 60.0, live.taps, t.elapsed().as_secs_f32());
    }

    #[test]
    fn the_game_is_finished_by_taps_held_sideways() {
        by_taps(Class::Fighter, SIDEWAYS);
    }

    #[test]
    fn the_game_is_finished_by_taps_held_upright() {
        by_taps(Class::Mage, crate::live::UPRIGHT);
    }

    #[test]
    fn the_game_is_finished_by_taps_as_a_rogue() {
        by_taps(Class::Rogue, SIDEWAYS);
    }

    /// Checkpoints are where runs start from: a run from one goes on the same as the whole story did.
    #[test]
    fn a_run_starts_from_any_checkpoint() {
        let whole = Run::whole_story(Class::Mage);
        for (i, c) in whole.checkpoints.iter().enumerate() {
            // (each plays the story up to it, so one in ten; the browser smoke test starts from the rest)
            if i % 10 == 0 {
                let run = Run::at(&c.name, Class::Mage);
                assert_eq!(run.story, c.story, "{}", c.name);
            }
            // and from its save
            let loaded = Run::load(&Run::save_of(&c.story), Class::Mage);
            assert_eq!(loaded.story.map, c.story.map, "{}", c.name);
        }
    }

    /// The endings the one script can't reach from where it stands: saying yes to the Director at once (and the second
    /// thoughts), and that the hidden one is only offered to whoever found everything.
    #[test]
    fn the_other_endings() {
        let mut r = Run::at("spire-hall", Class::Mage);
        r.pick(&["Take us home.", "Yes."]).talk("director_waits").said("It's the day you get your name").has(&["seen_home"]).lacks(&["director"]);
        r.goal("Talk to the Director (the north end of the hall)").reload().present("spire", "director_waits", true);
        r.pick(&["Take us home.", "No."]).talk("director_waits").has(&["director"]);
        r.pick(&["Take us home."]).talk("director_sat").said("Big day");
        for missing in ["log_4", "cairn", "boots"] {
            let mut story = Run::at("ending-free", Class::Mage).story;
            story.flags.remove(missing);
            assert!(!story.case_made());
        }
    }

    /// Every boss is in some area's bosses table: a boss that doesn't wander, standing on a map.
    #[test]
    fn every_boss_stays_or_goes() {
        let story = Story::default();
        for m in MAP_NAMES {
            for f in story.foes(m).iter().filter(|f| !f.wanders) {
                assert!(
                    AREAS.iter().flat_map(|a| a.bosses).any(|b| b.fight == f.id && b.map == *m),
                    "{m}: the boss {} is in no area's bosses table (does it stay where it falls, or leave?)",
                    f.id
                );
            }
        }
    }

    /// Henry 2026-12-15: talking to the beaten golem made it disappear. Everyone on every map has a picture from
    /// every side they can be turned to (a one-picture person, like the golem's wreck, is never turned).
    #[test]
    fn nobody_vanishes_when_turned() {
        for m in MAP_NAMES {
            for p in &map::get(m).people {
                let npc = Npc { name: p.name.clone(), sprite: body_sprite(&p.sprite), feet: Vec2::new(p.x, p.y), width: p.w };
                for d in crate::map::DIRECTIONS {
                    if let Some(turned) = face_towards(&npc, npc.feet + direction(d) * 20.0) {
                        assert!(exists(&turned), "{m}: {} turned {d} has no picture {turned}", p.name);
                    }
                }
            }
        }
    }

    fn direction(d: &str) -> Vec2 {
        let i = crate::map::DIRECTIONS.iter().position(|x| *x == d).unwrap() as f32;
        // south, south-west, west, ... going clockwise from straight down
        let a = -std::f32::consts::FRAC_PI_2 - i * std::f32::consts::FRAC_PI_4;
        Vec2::new(a.cos(), a.sin())
    }

    /// The smoke test's states (tools/smoke-states.json) name checkpoints the scripts reach; their saves are
    /// written for it (to `SMOKE_SAVES`, else target/smoke-saves), one folder per class. Every map has a state,
    /// and every boss a state with its fight and one after it.
    #[test]
    fn smoke_states_come_from_the_scripts() {
        let states: Vec<SmokeState> =
            serde_json::from_str(include_str!("../tools/smoke-states.json")).expect("tools/smoke-states.json reads");
        let dir = std::env::var("SMOKE_SAVES")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/smoke-saves"));
        let mut maps = BTreeSet::new();
        for class in Class::ALL {
            let run = Run::whole_story(class);
            let out = dir.join(class.name());
            std::fs::create_dir_all(&out).unwrap();
            for s in &states {
                let c = run.checkpoints.iter().find(|c| c.name == s.checkpoint).unwrap_or_else(|| {
                    panic!("smoke state {}: no script has a checkpoint {}", s.name, s.checkpoint)
                });
                if let Some((kind, what)) = s.act.split_once(':') {
                    let m = map::get(&c.story.map);
                    let ok = match kind {
                        "talk" => m.people.iter().any(|p| p.name == what) && c.story.present(&c.story.map, what),
                        "look" => m.things.iter().any(|t| t.name == what),
                        "end" => c.story.has("director") && crate::story::ENDINGS.iter().any(|e| e.0 == what),
                        "fight" => c.story.foes(&c.story.map).iter().any(|f| f.id == what),
                        _ => false,
                    };
                    assert!(ok, "smoke state {}: can't {} on {} at {}", s.name, s.act, c.story.map, s.checkpoint);
                } else {
                    assert!(s.act.is_empty(), "smoke state {}: \"do\" is talk:, look: or fight:", s.name);
                }
                maps.insert(c.story.map.clone());
                std::fs::write(out.join(format!("{}.json", s.name)), Run::save_of(&c.story)).unwrap();
            }
        }
        for m in MAP_NAMES {
            assert!(maps.contains(*m), "no smoke state is on {m}: add one to tools/smoke-states.json");
        }
        for b in AREAS.iter().flat_map(|a| a.bosses) {
            assert!(states.iter().any(|s| s.act == format!("fight:{}", b.fight)), "no smoke state fights {}", b.fight);
            if let Some(r) = b.remains {
                assert!(states.iter().any(|s| s.act == format!("talk:{r}")), "no smoke state talks to {r}, what's left of {}", b.fight);
            }
        }
    }

    /// Every name a line uses (a capitalised word inside a line: Rook, the Millrun, Old Snapper) is in some area's
    /// mentions table, and is what the table says: someone on a map, a map, a thing, a fight, a flag, or absent
    /// on purpose (Henry 2026-12-15: a guard was talked about with no guard in sight).
    #[test]
    fn every_name_a_line_uses_exists() {
        let mentions: Vec<(&str, Is)> = AREAS.iter().flat_map(|a| a.mentions.iter().copied()).collect();
        for &(name, is) in &mentions {
            let ok = match is {
                Is::Person(id) => MAP_NAMES.iter().any(|m| map::get(m).people.iter().any(|p| p.name == id)),
                Is::Map(m) => map::MAPS.contains_key(m),
                Is::Thing(m, t) => {
                    let m = map::get(m);
                    m.things.iter().any(|x| x.name == t) || m.objects.iter().any(|o| o.name == t)
                }
                Is::Foe(f) => crate::battle::rules::FIGHTS.contains(&f),
                Is::Flag(f) => story_sources().iter().any(|(_, s)| s.contains(&format!("Set(\"{f}\")"))),
                Is::Absent(why) => !why.is_empty(),
                Is::Word => true,
            };
            assert!(ok, "the mention {name:?} is {is:?}, which isn't in the game");
        }
        let mut missing = vec![];
        for (file, source) in story_sources() {
            for text in literals(&source) {
                for name in names(&text) {
                    let known = |n: &str| mentions.iter().any(|(m, _)| *m == n);
                    if !known(&name) && !name.split(' ').all(known) {
                        missing.push(format!("{file}: {text:?} names {name:?}"));
                    }
                }
            }
        }
        assert!(missing.is_empty(), "add these to an area's mentions table, with what each is:\n{}", missing.join("\n"));
    }

    /// The files that hold the story's lines.
    fn story_sources() -> Vec<(String, String)> {
        let mut files = vec!["src/story.rs".to_string()];
        if let Ok(dir) = std::fs::read_dir("src/story") {
            files.extend(dir.filter_map(|e| e.ok()).map(|e| e.path().display().to_string()).filter(|p| p.ends_with(".rs")));
        }
        files
            .into_iter()
            .map(|f| {
                let s = std::fs::read_to_string(&f).unwrap();
                // the tests' own strings aren't lines
                let s = s.find("#[cfg(test)]").map_or(s.clone(), |i| s[..i].to_string());
                (f, s)
            })
            .collect()
    }

    /// The string literals in Rust source, outside comments.
    fn literals(source: &str) -> Vec<String> {
        let mut out = vec![];
        let mut chars = source.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '/' if chars.peek() == Some(&'/') => {
                    for c in chars.by_ref() {
                        if c == '\n' {
                            break;
                        }
                    }
                }
                '\'' => {
                    // a char literal like '"' (lifetimes have no closing quote nearby, and hold no quotes)
                    let rest: String = chars.clone().take(3).collect();
                    if rest.starts_with("\"'") {
                        chars.next();
                        chars.next();
                    }
                }
                '"' => {
                    let mut s = String::new();
                    while let Some(c) = chars.next() {
                        match c {
                            '\\' => {
                                if let Some(n) = chars.next() {
                                    s.push(n);
                                }
                            }
                            '"' => break,
                            c => s.push(c),
                        }
                    }
                    out.push(s);
                }
                _ => {}
            }
        }
        out.into_iter().filter(|s| s.contains(' ')).collect()
    }

    /// The names in a line: runs of capitalised words, not counting a sentence's first word, words in capitals
    /// (signs, sounds), "I", or `{name}`.
    fn names(text: &str) -> Vec<String> {
        let mut out = vec![];
        let mut run: Vec<String> = vec![];
        let mut start = true;
        for raw in text.split(' ') {
            let word = raw.trim_matches(|c: char| !c.is_alphanumeric());
            let word = word.strip_suffix("'s").unwrap_or(word).to_string();
            let cap = word.chars().next().is_some_and(|c| c.is_uppercase())
                && !word.chars().all(|c| !c.is_lowercase())
                && word != "I"
                && !word.starts_with("I'");
            // a quote opens a title or a sign ('Ordinary Human Customs'), where every word counts
            let opens = raw.starts_with(['\'', '(', '"']);
            // ...and "..." opens somebody's words, where the first one is capital anyway
            let speech = raw.starts_with(['"', '\\']) && !raw.trim_end_matches(['.', ',', '!', '?']).ends_with('"');
            if cap && (!start || opens) && !speech {
                run.push(word);
            } else if !run.is_empty() {
                out.push(run.join(" "));
                run.clear();
            }
            let tail = raw.trim_end_matches(['\'', '"', ')']);
            let ends = tail.ends_with(['.', '!', '?', ':']);
            // a list of names: "The Mayor, Smith Harl, Farmer Dunn and Dad"
            if tail.ends_with([',', ';']) && !run.is_empty() {
                out.push(run.join(" "));
                run.clear();
            }
            start = ends;
            if ends && !run.is_empty() {
                out.push(run.join(" "));
                run.clear();
            }
        }
        if !run.is_empty() {
            out.push(run.join(" "));
        }
        out
    }
}
