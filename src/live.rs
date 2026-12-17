//! The whole game, played by taps in `cargo test`: the real app (every plugin the game runs but the window, the
//! graphics card and the sound), with time stepped by hand, so half an hour of play takes seconds. The story runner's
//! scripts (`src/runner/chN.rs`) drive it: where they `talk`, `look`, `go` or `fight`, this finds the person, thing,
//! door or foe on the screen, taps it as a finger would, walks, taps through the talk and fights the fights. Or it does
//! all that with the keyboard alone: walks with the arrows to where the action key is for the target, and presses it.
//!
//! Nothing here waits without a limit. Every action has so many seconds of game time, and one that doesn't get there
//! says what it was doing, where the hero stood and what the last tap was taken for.

use crate::battle::Battle;
use crate::interact::{Aim, Goal, Nearby, REACH, Targets};
use crate::map::{CurrentMap, ExitSpot, Foe, Npc, ThingSpot};
use crate::nav::NavGrid;
use crate::player::{FEET, LastTap, Player, Route};
use crate::screen::GameCamera;
use crate::story::Story;
use crate::talk::{Showing, StartTalk, Talk};
use crate::title::Title;
use crate::ui::View;
use crate::{GamePlugins, Mode};
use bevy::{
    ecs::{schedule::SingleThreadedExecutor, system::RunSystemOnce},
    input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput, NativeKey},
        touch::{TouchInput, TouchPhase},
    },
    prelude::*,
    state::app::StatesPlugin,
    time::TimeUpdateStrategy,
    window::PrimaryWindow,
};
use std::time::Duration;

/// Game seconds a frame: a slow phone's 20 a second.
const FRAME: f32 = 0.05;
/// Game seconds one action may take (the longest walk across a map, a boss), and how many taps on the same spot may come to nothing.
const PATIENCE: f32 = 240.0;
const TRIES: u32 = 6;

/// The two ways a phone is held (logical pixels).
pub const SIDEWAYS: Vec2 = Vec2::new(844.0, 390.0);
pub const UPRIGHT: Vec2 = Vec2::new(390.0, 844.0);
/// A window on a desktop, played with the keyboard.
pub const DESKTOP: Vec2 = Vec2::new(1280.0, 720.0);

/// What a script asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do<'a> {
    Talk(&'a str),
    Look(&'a str),
    /// Through an open door.
    Go(&'a str),
    /// Up to a closed one.
    Bump(&'a str),
    Fight(&'a str),
}

/// Something that happened on the way, for the script to check.
pub enum Event {
    Line(&'static str, String),
    /// A choice is on screen: its labels. Answer with `Live::choose`.
    Choice(Vec<String>),
    /// An ending's credits are rolling.
    Credits,
    /// Back to walking about: the action is done.
    Done,
}

pub struct Live {
    app: App,
    /// Played with the keyboard, not by taps.
    keys: bool,
    /// The arrows held down.
    down: Vec<KeyCode>,
    pub frames: u64,
    /// Frames when the action began.
    began: u64,
    tries: u32,
    /// The tap at the action's target came to something: a talk, a look, a fight.
    acted: bool,
    /// The line on screen has been reported to the script.
    heard: bool,
    from: String,
    soaked: bool,
    pub taps: u64,
}

impl Live {
    /// Opens the game as the page does, with whatever is saved in this thread's slot, held `size`.
    pub fn open(size: Vec2, keys: bool) -> Self {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            StatesPlugin,
            InputPlugin,
            TransformPlugin,
            AssetPlugin::default(),
            WindowPlugin {
                primary_window: Some(Window { resolution: (size.x as u32, size.y as u32).into(), ..default() }),
                ..default()
            },
        ))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<TextureAtlasLayout>()
        .init_asset::<bevy_kira_audio::AudioSource>()
        .init_resource::<bevy::render::texture::ManualTextureViews>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(FRAME)))
        .add_systems(
            PostUpdate,
            bevy::render::camera::camera_system.after(crate::screen::FitCamera).before(TransformSystems::Propagate),
        )
        .add_plugins(GamePlugins);
        app.finish();
        app.cleanup();
        // one thread: the systems are tiny, handing them round costs more than running them
        for (_, s) in app.world_mut().resource_mut::<Schedules>().iter_mut() {
            s.set_executor(SingleThreadedExecutor::new());
        }
        let mut live =
            Live { app, keys, down: vec![], frames: 0, began: 0, tries: 0, acted: false, heard: false, from: String::new(), soaked: false, taps: 0 };
        live.step(2);
        live
    }

    /// The title: press New game or Continue (the first button that says so) once everything is in.
    pub fn start(&mut self, button: &str) -> Result<(), String> {
        for _ in 0..200 {
            self.step(1);
            if self.mode() != Mode::Title {
                return Ok(());
            }
            let title = self.app.world().resource::<Title>();
            match (title.button(button), title.steps_to(button)) {
                (Some(_), Some(steps)) if self.keys => {
                    for _ in 0..steps {
                        self.key(KeyCode::ArrowDown);
                    }
                    self.key(KeyCode::Space);
                }
                (Some(p), _) => self.tap_ui(p),
                _ => {}
            }
        }
        let camera = self.camera();
        let at = self.app.world().resource::<Title>().button(button);
        Err(format!("the title's {button:?} (at {at:?}) starts nothing: {:?}, camera {camera:?}, view {:?}", self.mode(), self.view()))
    }

    fn step(&mut self, n: u32) {
        for _ in 0..n {
            self.app.update();
            self.frames += 1;
        }
    }

    pub fn seconds(&self) -> f32 {
        self.frames as f32 * FRAME
    }

    pub fn mode(&self) -> Mode {
        self.app.world().resource::<State<Mode>>().get().clone()
    }

    pub fn story(&self) -> &Story {
        self.app.world().resource::<Story>()
    }

    pub fn feet(&mut self) -> Vec2 {
        let w = self.app.world_mut();
        w.query_filtered::<&Transform, With<Player>>().single(w).map_or(Vec2::ZERO, |t| t.translation.truncate() + FEET)
    }

    // ---- fingers

    /// A finger down at a point of the window for two frames, then up.
    fn tap(&mut self, at: Vec2) {
        self.press(at, 2);
    }

    fn press(&mut self, at: Vec2, down: u32) {
        self.taps += 1;
        let w = self.app.world_mut();
        let window = w.query_filtered::<Entity, With<PrimaryWindow>>().single(w).unwrap();
        for (phase, frames) in [(TouchPhase::Started, down), (TouchPhase::Ended, 1)] {
            self.app.world_mut().write_message(TouchInput { phase, position: at, window, force: None, id: 1 });
            self.step(frames);
        }
    }

    // ---- keys

    fn send_key(&mut self, key_code: KeyCode, state: ButtonState) {
        let w = self.app.world_mut();
        let window = w.query_filtered::<Entity, With<PrimaryWindow>>().single(w).unwrap();
        let logical_key = Key::Unidentified(NativeKey::Unidentified);
        w.write_message(KeyboardInput { key_code, logical_key, state, text: None, repeat: false, window });
    }

    /// A key down for two frames, then up.
    fn key(&mut self, key: KeyCode) {
        self.taps += 1;
        self.send_key(key, ButtonState::Pressed);
        self.step(2);
        self.send_key(key, ButtonState::Released);
        self.step(1);
    }

    /// Hold the arrows for this way, and let go of the others.
    fn steer(&mut self, way: IVec2) {
        let want: Vec<KeyCode> = [
            (way.x < 0, KeyCode::ArrowLeft),
            (way.x > 0, KeyCode::ArrowRight),
            (way.y < 0, KeyCode::ArrowDown),
            (way.y > 0, KeyCode::ArrowUp),
        ]
        .into_iter()
        .filter_map(|(on, k)| on.then_some(k))
        .collect();
        for k in self.down.clone() {
            if !want.contains(&k) {
                self.send_key(k, ButtonState::Released);
            }
        }
        for &k in &want {
            if !self.down.contains(&k) {
                self.send_key(k, ButtonState::Pressed);
            }
        }
        self.down = want;
    }

    /// Go on from something to read: a tap there, or the action key.
    fn go_on(&mut self, at: Vec2) {
        if self.keys { self.key(KeyCode::Space) } else { self.tap_ui(at) }
    }

    fn view(&self) -> View {
        *self.app.world().resource::<View>()
    }

    /// The camera's part of the window, and where its middle is in the world.
    fn camera(&mut self) -> (Rect, Vec2) {
        let w = self.app.world_mut();
        let (c, t) = w.query_filtered::<(&Camera, &GlobalTransform), With<GameCamera>>().single(w).unwrap();
        (c.logical_viewport_rect().expect("the camera has a window"), t.translation().truncate())
    }

    /// Tap a point of the interface (its middle is 0, 0).
    fn tap_ui(&mut self, p: Vec2) {
        let at = self.window_point(p);
        self.tap(at);
    }

    /// A point of the interface (its middle is 0, 0) in the window.
    fn window_point(&mut self, p: Vec2) -> Vec2 {
        let (rect, v) = (self.camera().0, self.view());
        rect.min + Vec2::new((p.x - v.left()) / v.w, (v.top() - p.y) / v.h) * rect.size()
    }

    /// Move the mouse to a point of the interface, and a frame on.
    fn hover_ui(&mut self, p: Vec2) {
        let at = self.window_point(p);
        let w = self.app.world_mut();
        let (window, mut win) = w.query_filtered::<(Entity, &mut Window), With<PrimaryWindow>>().single_mut(w).unwrap();
        let from = win.cursor_position().unwrap_or(Vec2::ZERO);
        win.set_cursor_position(Some(at));
        w.write_message(bevy::window::CursorMoved { window, position: at, delta: Some(at - from) });
        self.step(2);
    }

    /// Whether a point of the world is on the screen, clear of its edges, the goal line and the full-screen button.
    fn on_screen(&mut self, p: Vec2) -> bool {
        let (v, mid) = (self.view(), self.camera().1);
        let ui = p - mid;
        let button = crate::ui::FULLSCREEN_BUTTON;
        ui.x > v.left() + 6.0
            && ui.x < v.left() + v.w - 6.0
            && ui.y > v.bottom() + 6.0
            && ui.y < v.top() - 6.0
            && !(ui.y > v.top() - button && ui.x > v.left() + v.w - button)
    }

    fn tap_world(&mut self, p: Vec2) {
        let mid = self.camera().1;
        self.tap_ui(p - mid);
    }

    /// What the game takes a tap at this point of the world for.
    fn taken_for(&mut self, p: Vec2) -> Option<Goal> {
        self.app.world_mut().run_system_once(move |t: Targets| t.pick(p)).unwrap()
    }

    // ---- actions

    pub fn begin(&mut self) {
        self.began = self.frames;
        self.tries = 0;
        self.acted = false;
        self.from = self.app.world().resource::<CurrentMap>().name.clone();
    }

    /// Where things stand, for a failure's message.
    pub fn report(&mut self) -> String {
        let feet = self.feet();
        let mode = self.mode();
        let w = self.app.world();
        let tap = w.resource::<LastTap>();
        format!(
            "{mode:?} on {}, hero at {feet:.0}, last tap on the map at {:.0} taken for {:?}, {} taps, {:.0} s into the action",
            w.resource::<CurrentMap>().name,
            tap.0,
            tap.1,
            self.tries,
            (self.frames - self.began) as f32 * FRAME
        )
    }

    /// Play on until something for the script happens. `Err` is a failure: stuck, lost, or out of time.
    pub fn next(&mut self, action: Option<Do>) -> Result<Event, String> {
        loop {
            if (self.frames - self.began) as f32 * FRAME > PATIENCE {
                return Err("out of time".into());
            }
            match self.mode() {
                Mode::Title => self.start("Continue")?,
                Mode::Credits => {
                    // the words roll; a tap brings their end, the button the title
                    for _ in 0..4 {
                        if self.mode() == Mode::Credits {
                            let p = crate::credits::button(&self.view());
                            self.step(5);
                            self.go_on(p);
                        }
                    }
                    if self.mode() == Mode::Credits {
                        return Err("the credits don't end".into());
                    }
                    self.acted = true;
                    return Ok(Event::Credits);
                }
                Mode::Talk => {
                    match self.app.world().resource::<Talk>().showing() {
                        None => self.step(1),
                        Some(Showing::Choice(labels)) => return Ok(Event::Choice(labels)),
                        // reported once it is all there, tapped away when the script has checked it
                        Some(Showing::Line { typed, .. }) if !typed || self.heard => {
                            self.heard = false;
                            self.go_on(Vec2::ZERO);
                        }
                        Some(Showing::Line { who, text, .. }) => {
                            self.heard = true;
                            return Ok(Event::Line(who, text));
                        }
                    }
                }
                Mode::Battle => self.fight_on(action)?,
                Mode::Explore => {
                    // what ends a talk or a fight starts (a talk, another map) takes a frame or two to show
                    self.step(2);
                    if self.mode() != Mode::Explore || !self.app.world().resource::<StartTalk>().0.is_empty() {
                        continue;
                    }
                    let Some(action) = action else { return Ok(Event::Done) };
                    if self.done(action) {
                        return Ok(Event::Done);
                    }
                    if self.keys { self.walk_up(action)? } else { self.approach(action)? }
                }
            }
        }
    }

    /// Pick an answer.
    pub fn choose(&mut self, i: usize) {
        if self.keys {
            for _ in 0..i {
                self.key(KeyCode::ArrowDown);
            }
            // the action key is deaf for a moment, so that hurrying a line along picks nothing
            self.step((crate::keys::DEAF / FRAME) as u32 + 1);
            return self.key(KeyCode::Space);
        }
        let p = self.app.world().resource::<Talk>().choice_at(i);
        self.tap_ui(p);
    }

    fn done(&mut self, action: Do) -> bool {
        match action {
            Do::Go(_) => self.app.world().resource::<CurrentMap>().name != self.from,
            Do::Fight(id) => self.story().has(id),
            // turned back at a closed road, the hero is still stepping away
            Do::Talk(_) | Do::Look(_) | Do::Bump(_) => self.acted && self.at_rest(),
        }
    }

    /// Not walking anywhere, or about to be (a second at most: a step back, not a journey).
    fn at_rest(&mut self) -> bool {
        for _ in 0..20 {
            if self.mode() != Mode::Explore || self.still() {
                break;
            }
            self.step(1);
        }
        self.mode() == Mode::Explore
    }

    fn still(&mut self) -> bool {
        let w = self.app.world_mut();
        w.query_filtered::<&Route, With<Player>>().single(w).is_ok_and(|r| r.goal.is_none() && r.points.is_empty())
    }

    /// The target: who it is, and points of it to tap, best first.
    fn target(&mut self, action: Do) -> Result<(Aim, Vec2, Vec<Vec2>), String> {
        let over = |r: Rect| -> Vec<Vec2> {
            let at = |x: f32, y: f32| r.min + r.size() * Vec2::new(x, y);
            [(0.5, 0.5), (0.5, 0.25), (0.5, 0.75), (0.25, 0.5), (0.75, 0.5), (0.25, 0.25), (0.75, 0.75), (0.1, 0.5), (0.9, 0.5), (0.5, 0.9)]
                .map(|(x, y)| at(x, y))
                .to_vec()
        };
        let body = |feet: Vec2| Rect::new(feet.x - 8.0, feet.y, feet.x + 8.0, feet.y + 26.0);
        let w = self.app.world_mut();
        let found = match action {
            Do::Talk(who) => w.query::<(Entity, &Npc)>().iter(w).find(|(_, n)| n.name == who).map(|(e, n)| (Aim::Person(e), n.feet, over(body(n.feet)))),
            Do::Look(what) => w.query::<(Entity, &ThingSpot)>().iter(w).find(|(_, t)| t.name == what).map(|(e, t)| {
                let mut points = t.picture.map(over).unwrap_or_default();
                points.push(t.at);
                if t.picture.is_none() {
                    // drawn in the ground: anywhere close to its spot counts, round a foe standing on it
                    points.extend([(-18.0, 0.0), (18.0, 0.0), (0.0, 18.0), (0.0, -18.0)].map(|(x, y)| t.at + Vec2::new(x, y)));
                }
                (Aim::Thing(e), t.at, points)
            }),
            Do::Go(door) | Do::Bump(door) => w.query::<(Entity, &ExitSpot)>().iter(w).find(|(_, x)| x.exit.door == door).map(|(e, x)| {
                let at = Vec2::new(x.exit.x, x.exit.y);
                let mut points = x.rect.map(over).unwrap_or_default();
                points.extend([at, at + Vec2::X * 12.0, at - Vec2::X * 12.0, at + Vec2::Y * 12.0, at - Vec2::Y * 12.0]);
                (Aim::Exit(e), at, points)
            }),
            Do::Fight(id) => w.query::<(Entity, &Foe)>().iter(w).find(|(_, f)| f.id == id).map(|(e, f)| (Aim::Foe(e), f.feet, over(body(f.feet)))),
        };
        found.ok_or_else(|| "it isn't on the map".into())
    }

    /// Tap the target if it can be seen, else the ground towards it, and walk until something comes of it.
    fn approach(&mut self, action: Do) -> Result<(), String> {
        let (aim, at, points) = self.target(action)?;
        let (mut hit, mut round) = (None, None);
        for &p in &points {
            if self.on_screen(p) && self.taken_for(p).is_some_and(|g| g.aim == aim) {
                hit = Some(p);
                break;
            }
        }
        let feet = self.feet();
        // the tap would walk into a foe that can be walked round: go round it first, as a careful player does
        if hit.is_some()
            && !matches!(action, Do::Fight(_))
            && self.bumps_into_foe(feet, at)
            && let Some(p) = self.step_towards(feet, at)
            && !self.bumps_into_foe(feet, p)
        {
            hit = None;
            round = Some(p);
        }
        let p = match hit {
            None if round.is_some() => round.unwrap(),
            Some(p) => {
                self.tries += 1;
                if self.tries > TRIES {
                    return Err("tapped again and again, and nothing comes of it".into());
                }
                p
            }
            None => match self.step_towards(feet, at) {
                Some(p) => p,
                None => {
                    let got: Vec<_> = points.iter().map(|&p| (p, self.on_screen(p), self.taken_for(p).map(|g| g.aim))).collect();
                    return Err(format!("no way to {at:.0} that a tap can show; taps on it ({aim:?}) get {got:.0?}"));
                }
            },
        };
        self.tap_world(p);
        // walking: until the mode changes or the walk is over
        let start = self.frames;
        let mut still = 0;
        let mut last = feet;
        while self.mode() == Mode::Explore && self.app.world().resource::<StartTalk>().0.is_empty() {
            self.step(1);
            if matches!(action, Do::Go(_)) && self.done(action) {
                return Ok(());
            }
            let now = self.feet();
            still = if now.distance(last) < 0.2 { still + 1 } else { 0 };
            last = now;
            if still > 12 || (self.frames - start) as f32 * FRAME > 60.0 {
                // a foe wanders: it is tapped again where it is now
                if hit.is_none() && now.distance(feet) < 4.0 {
                    self.tries += 1;
                    if self.tries > TRIES {
                        return Err(format!("can't get any nearer to {at:.0}"));
                    }
                }
                return Ok(());
            }
        }
        // a foe in the way is fought first, and then the target is tapped again
        self.acted = hit.is_some() && (self.mode() != Mode::Battle || matches!(action, Do::Fight(_)));
        Ok(())
    }

    /// With the arrows: walk to where the action key is for the target (or into it: a door, a foe), and press it.
    fn walk_up(&mut self, action: Do) -> Result<(), String> {
        let (aim, at, _) = self.target(action)?;
        let touch = matches!(action, Do::Go(_) | Do::Bump(_));
        self.tries += 1;
        if self.tries > TRIES {
            return Err(format!("walked up to {at:.0} again and again, and nothing comes of it"));
        }
        // a door only opens on stepping onto it: off it first
        if touch && self.feet().distance(at) <= crate::interact::EXIT_RADIUS + 1.0 {
            let off = self.cells_round(at, 28.0).into_iter().filter(|(_, p)| p.distance(at) > 16.0).map(|(c, _)| c).collect();
            self.walk_to(off, at, action)?;
        }
        let there: Vec<IVec2> = if touch {
            // a door at the foot of a building is pressed up against: from the nearest open ground
            let round = (3..8).map(|k| self.cells_round(at, 4.0 * k as f32)).find(|c| !c.is_empty());
            round.unwrap_or_default().into_iter().map(|(c, _)| c).collect()
        } else {
            let w = self.app.world_mut();
            // something long is looked at from anywhere along it
            let long = match aim {
                Aim::Thing(e) => w.get::<ThingSpot>(e).and_then(|t| t.picture).map_or(0.0, |r| r.width() / 2.0),
                _ => 0.0,
            };
            let cells = self.cells_round(at, REACH + long);
            let ways = move |p: Vec2| face(at - p).as_vec2().normalize_or_zero();
            self.app
                .world_mut()
                .run_system_once(move |t: Targets| {
                    cells
                        .iter()
                        .filter(|(_, p)| t.near(*p, ways(*p)).is_some_and(|g| g.aim == aim && g.at.distance(*p) <= REACH - 3.0))
                        .map(|(c, _)| *c)
                        .collect::<Vec<_>>()
                })
                .unwrap()
        };
        if there.is_empty() {
            return Err(format!("nowhere to stand where the action key is for {at:.0} ({aim:?})"));
        }
        if self.walk_to(there, at, action)? {
            // something came of the walk itself: the door, or a foe in the way
            self.acted = touch && self.mode() != Mode::Battle;
            return Ok(());
        }
        if touch {
            // the last step, onto the spot itself
            for _ in 0..8 {
                if self.mode() == Mode::Explore && self.app.world().resource::<StartTalk>().0.is_empty() && !self.done(action) {
                    let feet = self.feet();
                    self.steer(face(at - feet));
                    self.step(1);
                }
            }
            self.steer(IVec2::ZERO);
            self.step(2);
            self.acted = self.mode() != Mode::Explore;
            return Ok(());
        }
        // turn to it, and the key if it is what's marked
        let feet = self.feet();
        self.steer(face(at - feet));
        self.step(1);
        self.steer(IVec2::ZERO);
        self.step(2);
        if self.mode() == Mode::Explore && self.app.world().resource::<Nearby>().0.is_some_and(|g| g.aim == aim) {
            self.key(KeyCode::Space);
            self.step(2);
            self.acted = self.mode() != Mode::Explore;
        }
        Ok(())
    }

    /// The walkable cells with their middles within `far` of a point.
    fn cells_round(&self, at: Vec2, far: f32) -> Vec<(IVec2, Vec2)> {
        let nav = self.app.world().resource::<NavGrid>();
        let (min, max) = (nav.cell_at(at - far), nav.cell_at(at + far));
        (min.y..=max.y)
            .flat_map(|y| (min.x..=max.x).map(move |x| IVec2::new(x, y)))
            .map(|c| (c, nav.centre(c)))
            .filter(|(c, p)| nav.walkable(*c) && p.distance(at) <= far)
            .collect()
    }

    /// Walk to the nearest of these cells, holding the arrows, round doors and foes. True if something happened on the way.
    fn walk_to(&mut self, there: Vec<IVec2>, at: Vec2, action: Do) -> Result<bool, String> {
        let start = self.frames;
        let (mut ways, mut planned) = (vec![], 0);
        let (mut last, mut still) = (self.feet(), 0);
        let result = loop {
            if self.mode() != Mode::Explore || !self.app.world().resource::<StartTalk>().0.is_empty() || matches!(action, Do::Go(_)) && self.done(action) {
                break Ok(true);
            }
            let feet = self.feet();
            let cell = {
                let nav = self.app.world().resource::<NavGrid>();
                nav.nearest_walkable(nav.cell_at(feet)).unwrap_or_default()
            };
            if there.contains(&cell) {
                break Ok(false);
            }
            let width = self.app.world().resource::<NavGrid>().width;
            let cost = |ways: &[i32], c: IVec2| ways.get((c.y * width + c.x) as usize).copied().unwrap_or(i32::MAX);
            // again when off the plan, and now and then, as foes wander
            if cost(&ways, cell) == i32::MAX || self.frames - planned > 20 {
                ways = self.plan(&there, cell, at);
                planned = self.frames;
                if cost(&ways, cell) == i32::MAX {
                    break Err(format!("no way on foot to {at:.0}"));
                }
            }
            let nav = self.app.world().resource::<NavGrid>();
            let next = STEPS
                .into_iter()
                .filter(|&d| open(nav, cell, d))
                .min_by_key(|&d| cost(&ways, cell + d).saturating_add(if d.x != 0 && d.y != 0 { 14 } else { 10 }))
                .unwrap_or_default();
            // brushing something, the feet are just outside their cell: back into it first
            let way = if nav.cell_at(feet) == cell { next } else { face(nav.centre(cell) - feet) };
            self.steer(way);
            self.step(1);
            let now = self.feet();
            still = if now.distance(last) < 0.2 { still + 1 } else { 0 };
            last = now;
            if still > 20 {
                break Err(format!("the arrows {way} get nowhere, on the way to {at:.0}"));
            }
            if (self.frames - start) as f32 * FRAME > 90.0 {
                break Err(format!("walked and walked, and never got to {at:.0}"));
            }
        };
        self.steer(IVec2::ZERO);
        self.step(1);
        result
    }

    /// How far every cell is from the nearest of `there`, out to `from`: clear of doors and foes if there is a way.
    fn plan(&mut self, there: &[IVec2], from: IVec2, at: Vec2) -> Vec<i32> {
        let w = self.app.world_mut();
        let doors: Vec<Vec2> = w.query::<&ExitSpot>().iter(w).map(|x| Vec2::new(x.exit.x, x.exit.y)).filter(|d| d.distance(at) > 1.0).collect();
        let foes: Vec<Vec2> = w.query::<&Foe>().iter(w).map(|f| f.feet).filter(|f| f.distance(at) > 1.0).collect();
        let nav = w.resource::<NavGrid>();
        let feet = nav.centre(from);
        let shy = nav.avoiding(&doors, crate::interact::DOOR_KEEP, feet);
        let mut cost = vec![];
        for grid in [shy.avoiding(&foes, 36.0, feet), shy.avoiding(&foes, 22.0, feet), shy, nav.clone()] {
            cost = vec![i32::MAX; (grid.width * grid.height) as usize];
            let index = |c: IVec2| (c.y * grid.width + c.x) as usize;
            let mut open_cells = std::collections::BinaryHeap::new();
            for &c in there.iter().filter(|c| grid.walkable(**c)) {
                cost[index(c)] = 0;
                open_cells.push((std::cmp::Reverse(0), c.x, c.y));
            }
            while let Some((std::cmp::Reverse(d), x, y)) = open_cells.pop() {
                let c = IVec2::new(x, y);
                if c == from {
                    return cost;
                }
                if d > cost[index(c)] {
                    continue;
                }
                for s in STEPS.into_iter().filter(|&s| open(&grid, c, s)) {
                    let (n, nd) = (c + s, d + if s.x != 0 && s.y != 0 { 14 } else { 10 });
                    if nd < cost[index(n)] {
                        cost[index(n)] = nd;
                        open_cells.push((std::cmp::Reverse(nd), n.x, n.y));
                    }
                }
            }
        }
        cost
    }

    /// Whether the walk from `feet` to `to` touches a foe.
    fn bumps_into_foe(&mut self, feet: Vec2, to: Vec2) -> bool {
        let w = self.app.world_mut();
        let foes: Vec<Vec2> = w.query::<&Foe>().iter(w).map(|f| f.feet).collect();
        let mut from = feet;
        w.resource::<NavGrid>().route_near(feet, to, crate::interact::NEAR).into_iter().any(|p| {
            let (a, leg) = (from, p - from);
            from = p;
            foes.iter().any(|f| {
                let along = ((*f - a).dot(leg) / leg.length_squared().max(1.0)).clamp(0.0, 1.0);
                f.distance(a + leg * along) <= crate::interact::FOE_RADIUS + 4.0
            })
        })
    }

    /// A bare bit of ground on the way to `at`, as far along as the screen shows.
    fn step_towards(&mut self, feet: Vec2, at: Vec2) -> Option<Vec2> {
        let w = self.app.world_mut();
        let mut keep: Vec<Vec2> = w.query::<&ExitSpot>().iter(w).map(|x| Vec2::new(x.exit.x, x.exit.y)).filter(|d| d.distance(at) > 1.0).collect();
        let foes: Vec<Vec2> = w.query::<&Foe>().iter(w).map(|f| f.feet).filter(|f| f.distance(at) > 1.0 && f.distance(feet) > 40.0).collect();
        let nav = w.resource::<NavGrid>();
        let way = |nav: &NavGrid| Some(nav.route_near(feet, at, 24.0)).filter(|r| r.last().is_some_and(|p| p.distance(at) <= 60.0));
        let doors = nav.avoiding(&keep, crate::interact::DOOR_KEEP, feet);
        keep.extend(foes);
        let route = way(&doors.avoiding(&keep, 36.0, feet)).or_else(|| way(&doors.avoiding(&keep, 24.0, feet))).or_else(|| way(&doors)).or_else(|| way(nav)).unwrap_or_else(|| nav.route(feet, at));
        // along the route, every few pixels
        let mut from = feet;
        let mut spots = vec![];
        for to in route {
            let n = (from.distance(to) / 8.0).ceil().max(1.0);
            spots.extend((1..=n as i32).map(|k| from.lerp(to, k as f32 / n)));
            from = to;
        }
        let mut seen = vec![];
        for p in spots {
            if self.on_screen(p) && p.distance(feet) > 10.0 && self.taken_for(p).is_none() {
                seen.push(p);
            }
        }
        // the furthest that isn't past a foe
        for &p in seen.iter().rev() {
            if !self.bumps_into_foe(feet, p) {
                return Some(p);
            }
        }
        if let Some(&p) = seen.last() {
            return Some(p);
        }
        // something's picture covers the way (a ruin along the street): any bare ground that gets nearer by walking
        let length = |from: Vec2, r: Vec<Vec2>| r.iter().fold((0.0, from), |(d, a), &b| (d + a.distance(b), b)).0;
        let nav = self.app.world().resource::<NavGrid>().clone();
        let (v, mid) = (self.view(), self.camera().1);
        let (w, h) = ((v.w / 48.0) as i32, (v.h / 48.0) as i32);
        (-w..=w)
            .flat_map(|x| (-h..=h).map(move |y| mid + Vec2::new(x as f32, y as f32) * 24.0))
            .filter(|&p| p.distance(feet) > 10.0 && nav.walkable(nav.cell_at(p)) && self.on_screen(p) && self.taken_for(p).is_none())
            .map(|p| (length(p, nav.route(p, at)), p))
            .filter(|(d, _)| *d > 0.0 && *d + 8.0 < length(feet, nav.route(feet, at)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, p)| p)
    }

    /// One tap or key of a fight: hurry a beat along, aim at a foe, or press a button.
    fn fight_on(&mut self, action: Option<Do>) -> Result<(), String> {
        let _ = action;
        if self.keys {
            match self.app.world().resource::<Battle>().next_key(&mut self.soaked)? {
                Some(k) => self.key(k),
                None => self.step(1),
            }
            return Ok(());
        }
        match self.app.world().resource::<Battle>().next_tap(&mut self.soaked)? {
            Some(p) => self.tap_ui(p),
            None => self.step(1),
        }
        Ok(())
    }
}

/// The eight ways the arrows walk.
const STEPS: [IVec2; 8] = [
    IVec2::new(1, 0), IVec2::new(-1, 0), IVec2::new(0, 1), IVec2::new(0, -1),
    IVec2::new(1, 1), IVec2::new(1, -1), IVec2::new(-1, 1), IVec2::new(-1, -1),
];

/// Whether the feet can step this way from a cell, without cutting a corner.
fn open(nav: &NavGrid, c: IVec2, d: IVec2) -> bool {
    nav.walkable(c + d) && nav.walkable(c + IVec2::new(d.x, 0)) && nav.walkable(c + IVec2::new(0, d.y))
}

/// The way of the eight nearest to `d`.
fn face(d: Vec2) -> IVec2 {
    let d = d.normalize_or_zero();
    IVec2::new((d.x * 1.3).round() as i32, (d.y * 1.3).round() as i32)
}

/// Picking up the keyboard shows its marks, and a tap puts them away. The action key does nothing where nothing is in reach.
#[test]
fn the_marks_follow_what_is_in_hand() {
    use crate::keys::Using;
    crate::save::storage::clear();
    let mut live = Live::open(DESKTOP, true);
    live.start("New game").unwrap();
    while live.mode() == Mode::Talk {
        live.key(KeyCode::Space);
    }
    let using = |l: &Live| *l.app.world().resource::<Using>();
    assert_eq!(using(&live), Using::Keys);
    live.tap(Vec2::new(640.0, 360.0));
    assert_eq!(using(&live), Using::Finger);
    live.step(5);
    assert!(live.app.world().resource::<Nearby>().0.is_none());
    live.steer(IVec2::X);
    live.step(1);
    live.steer(IVec2::ZERO);
    assert_eq!(using(&live), Using::Keys);
}

/// A mouse frames the button it is over and marks what on the map it is over, and only a mouse does.
#[test]
fn the_mouse_highlights_what_it_is_over() {
    use crate::keys::Using;
    crate::save::storage::clear();
    let mut live = Live::open(DESKTOP, false);
    while live.app.world().resource::<Title>().button("New game").is_none() {
        live.step(1);
    }
    let button = live.app.world().resource::<Title>().button("New game").unwrap();
    live.hover_ui(button);
    assert_eq!(*live.app.world().resource::<Using>(), Using::Mouse);
    assert_eq!(live.app.world().resource::<Title>().hovered(), Some(0), "the button under the mouse");
    live.start("New game").unwrap();
    while live.mode() != Mode::Explore {
        live.tap_ui(Vec2::ZERO);
    }
    live.step(5);
    let w = live.app.world_mut();
    let (e, feet) = w.query::<(Entity, &Npc)>().iter(w).map(|(e, n)| (e, n.feet)).next().expect("somebody at home");
    let mid = live.camera().1;
    live.hover_ui(feet + Vec2::new(0.0, 12.0) - mid);
    assert_eq!(live.app.world().resource::<Nearby>().0.map(|g| g.aim), Some(Aim::Person(e)), "the person under the mouse");
    live.hover_ui(feet + Vec2::new(0.0, 160.0) - mid);
    live.tap_ui(Vec2::new(0.0, -300.0));
    assert!(live.app.world().resource::<Nearby>().0.is_none(), "a finger marks nothing");
}

/// A new game over a saved one: the cursor starts on Back, so pressing the key twice loses nothing.
#[test]
fn the_key_pressed_twice_keeps_the_saved_game() {
    crate::save::storage::clear();
    crate::save::storage::write(0, &crate::runner::Run::save_of(&crate::runner::Run::at("cellar", crate::story::Class::Mage).story)).unwrap();
    let mut live = Live::open(DESKTOP, true);
    live.start("New game").unwrap_err();
    assert_eq!(live.mode(), Mode::Title);
    assert!(crate::save::read(0).is_some());
}

/// Every part of a fight on the keyboard: aiming, picking an action (past the ones that can't be used), switching hero,
/// the help, and a key mashed through the blows that doesn't choose the next move.
#[test]
fn a_fight_is_played_with_keys() {
    use crate::battle::{StartFight, rules::Action};
    crate::save::storage::clear();
    let mut at = crate::runner::Run::at("scarecrow", crate::story::Class::Mage);
    at.story.potions = 0;
    crate::save::storage::write(0, &crate::runner::Run::save_of(&at.story)).unwrap();
    let mut live = Live::open(DESKTOP, true);
    live.start("Continue").unwrap();
    live.step(5);
    live.app.world_mut().write_message(StartFight("crows_crops".into()));
    live.step(20);
    assert_eq!(live.mode(), Mode::Battle);
    let picked = |l: &Live| l.app.world().resource::<Battle>().picked();
    let waiting = |l: &Live| l.app.world().resource::<Battle>().readout().0;
    while !waiting(&live) {
        live.key(KeyCode::Space);
    }
    // straight after the blows the key is deaf: still our move, nothing played
    live.key(KeyCode::Space);
    assert!(waiting(&live), "a key mashed through the blows chose a move");
    live.step(10);
    let (foe, action, hero, help) = picked(&live);
    assert_eq!((action, help), (Some(Action::Attack), false));
    live.key(KeyCode::ArrowUp);
    assert_ne!(picked(&live).0, foe, "up aims at another foe");
    live.key(KeyCode::ArrowDown);
    assert_eq!(picked(&live).0, foe, "and down back");
    // no potions: their button at the far end is passed over
    live.key(KeyCode::KeyA);
    assert_eq!(picked(&live).1, Some(Action::Guard));
    live.key(KeyCode::KeyD);
    assert_eq!(picked(&live).1, Some(Action::Attack));
    live.key(KeyCode::Tab);
    assert_ne!(picked(&live).2, hero, "Tab is the other hero's move");
    live.key(KeyCode::KeyH);
    assert!(picked(&live).3);
    live.key(KeyCode::Space);
    assert!(!picked(&live).3 && waiting(&live), "the key closes the help and plays nothing");
    live.key(KeyCode::Enter);
    assert!(!waiting(&live), "the move is played");
}

/// A finger still down when the last line closes doesn't send the hero walking to where it was.
#[test]
fn a_finger_held_past_the_last_line_walks_nowhere() {
    crate::save::storage::clear();
    let mut live = Live::open(SIDEWAYS, false);
    live.start("New game").unwrap();
    live.step(5);
    let feet = live.feet();
    for _ in 0..200 {
        if live.mode() == Mode::Explore {
            break;
        }
        // slow taps: most of a second down
        live.press(Vec2::new(200.0, 300.0), 16);
    }
    assert_eq!(live.mode(), Mode::Explore);
    live.step(20);
    assert!(live.feet().distance(feet) < 1.0, "the hero walked from {feet} to {}", live.feet());
}
