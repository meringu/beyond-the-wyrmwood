//! Fights: the screen, the buttons, and playing out each turn beat by beat. The rules are in `rules`.
//!
//! The heroes stand on the left, foes on the right with their next move above them. Tap a foe to aim at it,
//! then an action; with Pip along, each hero picks in turn (tap a hero's card to switch). Each move plays out
//! one line at a time; a tap hurries it along. On a keyboard a gold frame shows the action and the foe the keys have
//! picked (left and right, up and down), the action key plays it, and Tab switches hero.

pub mod rules;

use crate::Mode;
use crate::font::{self, Font};
use crate::keys::{self, Keys, Using};
use crate::map::{GoTo, Recast};
use crate::player::PointerInput;
use crate::save::SaveNow;
use crate::screen::GameCamera;
use crate::story::{Story, level_for};
use crate::talk::StartTalk;
use crate::ui::{self, Hit, ShowNote, UiRoot, View};
use bevy::{prelude::*, sprite::Anchor};
use rules::{Action, Fight, Fx, Kind, Outcome, Skill};

/// Start the fight with this id.
#[derive(Message)]
pub struct StartFight(pub String);

const BEAT_SECONDS: f32 = 1.1;
/// A tap or key this soon after a fight opens was meant for the map (a double tap on the foe): it doesn't skip the opening line.
const OPENING_DEAF: f32 = 0.4;

#[derive(Default, PartialEq, Clone, Copy, Debug)]
enum Phase {
    #[default]
    Choosing,
    /// Showing beat `n` of the turn.
    Playing(usize),
    Over,
}

#[derive(Resource, Default)]
pub struct Battle {
    fight: Option<Fight>,
    phase: Phase,
    /// Seconds into the current beat.
    t: f32,
    target: usize,
    /// The button the action key presses, and the seconds it has been up.
    cursor: usize,
    up: f32,
    /// What the mouse is over: a button, a foe, a hero's card.
    hover: Hover,
    /// The buttons on screen and what they do.
    buttons: Vec<(Hit, Action)>,
    foe_hits: Vec<(Hit, usize)>,
    hero_hits: Vec<(Hit, usize)>,
    dirty: bool,
    /// The fight's opening line is up, and stays until a tap.
    opening: bool,
    help: bool,
    /// The map the fight started on: its backdrop.
    area: String,
    /// The party's XP when the fight began.
    xp: i32,
}

/// What the mouse is over in a fight, to frame it as the keyboard's cursor is framed.
#[derive(Default, Clone, Copy, PartialEq)]
enum Hover {
    #[default]
    Nothing,
    Button(usize),
    Foe(usize),
    Card(usize),
}

#[derive(Component)]
struct BattleView;

/// A fighter on screen: their slot and where they stand. `anim` moves them about from there.
#[derive(Component)]
struct Stand {
    slot: usize,
    home: Vec2,
}

/// A number floating up from a hit: seconds since it appeared (negative until the blow lands).
#[derive(Component)]
struct Float(f32);

impl Battle {
    /// For the browser test's readout (src/debug.rs): whether the fight waits for a move, and how many heroes are in it.
    pub fn readout(&self) -> (bool, usize) {
        (self.phase == Phase::Choosing, self.fight.as_ref().map_or(0, |f| f.party))
    }
}

#[cfg(test)]
impl Battle {
    /// The foe aimed at, the action under the cursor, the hero choosing, and whether the help is up.
    pub fn picked(&self) -> (usize, Option<Action>, usize, bool) {
        let action = self.buttons.get(self.cursor).map(|(_, a)| *a);
        (self.target, action, self.fight.as_ref().map_or(0, |f| f.active), self.help)
    }

    /// What the playthrough test does next: hurry a beat, aim at a foe, or play the move it has settled on (as
    /// `Fight::sensible`, and Rewrite on a foe that is winding up), with whether the foes are soaked after it. `Err` for a
    /// lost fight.
    fn plan(&self, soaked: bool) -> Result<Option<Plan>, String> {
        let Some(fight) = &self.fight else { return Ok(None) };
        let who = &fight.id;
        match self.phase {
            Phase::Playing(_) => return Ok(Some(Plan::GoOn)),
            Phase::Over if fight.outcome() == Outcome::Lost && who != "pip_duel" => {
                return Err(format!("lost to {who} in turn {} with {} potions left", fight.turn, fight.potions));
            }
            Phase::Over => return Ok(Some(Plan::GoOn)),
            Phase::Choosing => {}
        }
        if fight.turn > 80 {
            return Err(format!("the fight with {who} never ends"));
        }
        let mut then = soaked;
        let winding = fight.foes().find(|(_, f)| matches!(f.intent(), Some(rules::Move::Charge(_)))).map(|(i, _)| i);
        let (action, target) = match winding {
            Some(i) if fight.can(Action::Rewrite) => (Action::Rewrite, i),
            _ => fight.sensible(&mut then),
        };
        let aims = matches!(action, Action::Attack | Action::Skill(_) | Action::Rewrite);
        Ok(Some(if aims && target != self.target { Plan::Aim(target) } else { Plan::Play(action, then) }))
    }

    /// A new fight starts with nobody soaked.
    fn fresh(&self, soaked: &mut bool) {
        if matches!(self.phase, Phase::Playing(_)) && self.fight.as_ref().is_some_and(|f| f.turn <= 1) {
            *soaked = false;
        }
    }

    /// Where the playthrough test taps next (the interface's space). `Err` also for a button that isn't there or can't
    /// be hit.
    pub fn next_tap(&self, soaked: &mut bool) -> Result<Option<Vec2>, String> {
        self.fresh(soaked);
        let who = self.fight.as_ref().map_or("", |f| &f.id);
        match self.plan(*soaked)? {
            None => Ok(None),
            Some(Plan::GoOn) => Ok(Some(Vec2::ZERO)),
            Some(Plan::Aim(target)) => {
                // any point of the foe that isn't another's
                let &(hit, _) = self.foe_hits.iter().find(|(_, i)| *i == target).ok_or("the foe isn't on the screen")?;
                let free = |p: &Vec2| self.foe_hits.iter().find(|(h, _)| h.contains(*p)).is_some_and(|(_, i)| *i == target);
                let point = |x: f32, y: f32| hit.at + Vec2::new(hit.size.x * x, -hit.size.y * y);
                [(0.5, 0.5), (0.2, 0.5), (0.8, 0.5), (0.5, 0.1), (0.5, 0.9), (0.1, 0.9), (0.9, 0.9), (0.1, 0.1), (0.9, 0.1)]
                    .map(|(x, y)| point(x, y))
                    .into_iter()
                    .find(free)
                    .map(Some)
                    .ok_or_else(|| format!("{who}: no part of foe {target} takes a tap"))
            }
            Some(Plan::Play(action, then)) => {
                *soaked = then;
                let (hit, _) = self.buttons.iter().find(|(_, a)| *a == action).ok_or_else(|| format!("{who}: no button for {action:?}"))?;
                Ok(Some(hit.at + Vec2::new(hit.size.x, -hit.size.y) / 2.0))
            }
        }
    }

    /// The key it presses next instead: the cursor goes where the plan is, one press at a time.
    pub fn next_key(&self, soaked: &mut bool) -> Result<Option<KeyCode>, String> {
        self.fresh(soaked);
        Ok(match self.plan(*soaked)? {
            None => None,
            Some(Plan::GoOn) => Some(KeyCode::Space),
            Some(Plan::Aim(_)) => Some(KeyCode::ArrowUp),
            Some(Plan::Play(action, then)) => match self.buttons.get(self.cursor) {
                Some((_, a)) if *a == action && self.up >= keys::DEAF => {
                    *soaked = then;
                    Some(KeyCode::Space)
                }
                Some((_, a)) if *a == action => None,
                _ => Some(KeyCode::ArrowRight),
            },
        })
    }
}

#[cfg(test)]
enum Plan {
    GoOn,
    Aim(usize),
    Play(Action, bool),
}

pub struct BattlePlugin;

impl Plugin for BattlePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Battle>()
            .add_message::<StartFight>()
            .add_systems(Update, start)
            .add_systems(
                Update,
                (input, play, draw, anim, particles, float)
                    .chain()
                    .run_if(in_state(Mode::Battle)),
            )
            .add_systems(OnExit(Mode::Battle), clear);
    }
}

/// Leaving the fight screen leaves nothing of it behind (a fight is over by then, or the browser test left it).
fn clear(mut commands: Commands, mut battle: ResMut<Battle>, old: Query<Entity, With<BattleView>>) {
    battle.fight = None;
    for e in &old {
        commands.entity(e).despawn();
    }
}


/// Opens the fight asked for, unless one is on already: walking into a foe asks every frame the hero touches it, and
/// setting Battle on top of Battle would re-enter it and `clear` the fight.
fn start(
    mut requests: MessageReader<StartFight>,
    mut battle: ResMut<Battle>,
    story: Res<Story>,
    state: Res<State<Mode>>,
    mut mode: ResMut<NextState<Mode>>,
) {
    let Some(StartFight(id)) = requests.read().last() else {
        return;
    };
    // the mode turns a frame after it is set, so by the time a second ask is read, it reads Battle
    if *state.get() == Mode::Battle {
        return;
    }
    let fight = Fight::new(id, &story);
    let target = fight.foes().next().map_or(1, |(i, _)| i);
    *battle = Battle {
        target,
        phase: Phase::Playing(0),
        fight: Some(fight),
        dirty: true,
        opening: true,
        area: story.map.clone(),
        xp: story.xp,
        ..default()
    };
    mode.set(Mode::Battle);
}

#[allow(clippy::too_many_arguments)]
fn input(
    pointer: PointerInput,
    camera: Single<&Camera, With<GameCamera>>,
    keys: Keys,
    using: Res<Using>,
    view: Res<View>,
    mut battle: ResMut<Battle>,
    mut story: ResMut<Story>,
    mut finish: Finish,
) {
    let tap = ui::tapped(&pointer, &camera, &view);
    let key = keys.act();
    let for_help = keys.just(KeyCode::KeyH);
    let b = &mut *battle;
    let over = ui::hovered(&pointer, *using, &camera, &view).filter(|_| b.phase == Phase::Choosing && !b.help);
    let hover = over.map_or(Hover::Nothing, |p| {
        let button = b.buttons.iter().position(|(h, _)| h.contains(p)).map(Hover::Button);
        let foe = || b.foe_hits.iter().find(|(h, _)| h.contains(p)).map(|&(_, i)| Hover::Foe(i));
        let card = || b.hero_hits.iter().find(|(h, _)| h.contains(p)).map(|&(_, i)| Hover::Card(i));
        button.or_else(foe).or_else(card).unwrap_or(Hover::Nothing)
    });
    if hover != b.hover {
        b.hover = hover;
        b.dirty = true;
    }
    let Some(fight) = b.fight.as_mut() else {
        return;
    };
    match b.phase {
        Phase::Playing(_) => {
            if (tap.is_some() || key) && !(b.opening && b.t < OPENING_DEAF) {
                // hurry: straight to the next beat
                b.opening = false;
                b.t = BEAT_SECONDS;
            }
        }
        Phase::Choosing => {
            if b.help {
                if tap.is_some() || key || for_help || keys.just(KeyCode::Escape) {
                    b.help = false;
                    b.dirty = true;
                }
                return;
            }
            let step = keys.step();
            if step.x != 0 && !b.buttons.is_empty() {
                // past the ones that can't be used now; Attack always can
                let n = b.buttons.len() as i32;
                let next = (1..=n).map(|k| (b.cursor as i32 + step.x * k).rem_euclid(n) as usize);
                b.cursor = next.into_iter().find(|&i| fight.can(b.buttons[i].1)).unwrap_or(0);
                b.dirty = true;
            }
            if step.y != 0 {
                b.target = next_foe(fight, &view, b.target, step.y);
                b.dirty = true;
            }
            let pressed = keys.digit().or((key && b.up >= keys::DEAF).then_some(b.cursor));
            let keyed = pressed.and_then(|i| b.buttons.get(i).map(|(_, a)| *a));
            let action = keyed.or_else(|| tap.and_then(|p| b.buttons.iter().find(|(h, _)| h.contains(p)).map(|(_, a)| *a)));
            if let Some(p) = tap
                && let Some(&(_, i)) = b.foe_hits.iter().find(|(h, _)| h.contains(p))
            {
                b.target = i;
                b.dirty = true;
                return;
            }
            // a hero's card: that hero goes now (Tab on a keyboard)
            let card = tap.and_then(|p| b.hero_hits.iter().find(|(h, _)| h.contains(p)).map(|&(_, i)| i));
            let tabbed = keys.just(KeyCode::Tab).then(|| (fight.active + 1) % fight.party);
            if let Some(i) = card.or(tabbed) {
                if fight.choose(i) {
                    b.cursor = 0;
                    b.dirty = true;
                }
                return;
            }
            let help_at = |p: Vec2| {
                (view.top() - ui::FULLSCREEN_BUTTON - 30.0..view.top() - ui::FULLSCREEN_BUTTON).contains(&p.y) && p.x > view.right() - 30.0
            };
            if for_help || tap.is_some_and(help_at) {
                b.help = true;
                b.dirty = true;
                return;
            }
            if let Some(a) = action
                && fight.can(a)
            {
                fight.play(a, b.target);
                if !fight.fighters.get(b.target).is_some_and(|f| f.alive()) {
                    b.target = fight.foes().next().map_or(1, |(i, _)| i);
                }
                b.phase = Phase::Playing(0);
                b.t = 0.0;
                b.dirty = true;
            }
        }
        Phase::Over => {
            if tap.is_some() || key {
                let fight = b.fight.take().unwrap();
                b.dirty = true;
                finish.end(&fight, &mut story);
            }
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct Finish<'w> {
    talk: ResMut<'w, StartTalk>,
    mode: ResMut<'w, NextState<Mode>>,
    goto: MessageWriter<'w, GoTo>,
    recast: MessageWriter<'w, Recast>,
    notes: MessageWriter<'w, ShowNote>,
    save: MessageWriter<'w, SaveNow>,
}

impl Finish<'_> {
    fn end(&mut self, fight: &Fight, story: &mut Story) {
        let done = rules::finish(fight, story);
        if let Some(note) = done.note {
            self.notes.write(ShowNote(note));
        }
        if done.blackout {
            // no game over: you wake up at home, rested, and the foe is still there
            let home = crate::map::get(story.home_map());
            self.goto.write(GoTo {
                map: story.home_map().into(),
                feet: Vec2::from_array(home.spawn),
            });
        }
        self.talk.0.extend(done.steps);
        self.recast.write(Recast);
        self.save.write(SaveNow);
        self.mode.set(Mode::Explore);
    }
}

fn play(time: Res<Time>, mut battle: ResMut<Battle>) {
    let b = &mut *battle;
    let Some(fight) = b.fight.as_ref() else {
        return;
    };
    b.up += time.delta_secs();
    let Phase::Playing(n) = b.phase else {
        return;
    };
    b.t += time.delta_secs();
    if b.opening || b.t < BEAT_SECONDS {
        return;
    }
    b.t = 0.0;
    b.dirty = true;
    b.phase = if n + 1 < fight.beats.len() {
        Phase::Playing(n + 1)
    } else if fight.outcome() == Outcome::Going {
        (b.cursor, b.up) = (0, 0.0);
        Phase::Choosing
    } else {
        Phase::Over
    };
}

/// The foe up (1) or down (-1) the screen from the one aimed at, round to the other end.
fn next_foe(fight: &Fight, view: &View, from: usize, up: i32) -> usize {
    let mut foes: Vec<usize> = fight.foes().map(|(i, _)| i).collect();
    foes.sort_by(|&a, &b| spot(view, a, fight.party).y.total_cmp(&spot(view, b, fight.party).y));
    let at = foes.iter().position(|&i| i == from).unwrap_or(0) as i32;
    foes.get((at + up).rem_euclid(foes.len().max(1) as i32) as usize).copied().unwrap_or(from)
}

/// What the log says while a hero chooses.
fn prompt(fight: &Fight, using: Using) -> String {
    let (whose, pip, many) = match fight.party {
        1 => ("Your".to_string(), false, fight.foes().count() > 1),
        _ => (format!("{}'s", fight.actor().name), fight.acted.iter().all(|a| !a), fight.foes().count() > 1),
    };
    if using.keys() {
        let foe = if many { " Up, down: foe." } else { "" };
        let tab = if pip { " Tab: swap hero." } else { "" };
        return format!("{whose} move. Left, right: action.{foe} Space: do it.{tab} H: help.");
    }
    let tap = if using == Using::Mouse { "Click" } else { "Tap" };
    if pip && fight.turn == 1 {
        format!("{whose} move. {tap} a foe to aim, then an action. {tap} Pip's card to let Pip go first.")
    } else if many && fight.party == 1 {
        format!("{whose} move. {tap} a foe to aim at it, then an action.")
    } else {
        format!("{whose} move.")
    }
}

/// Where the backdrop's middle goes.
fn backdrop_y(v: &View) -> f32 {
    (v.top() + BACKDROP_ABOVE - BACKDROP_HEIGHT / 2.0).round()
}

/// A screen taller than it is wide: fights stack up instead of across.
fn upright(view: &View) -> bool {
    view.h > view.w
}

/// Where each fighter stands (feet): the heroes (you, then Pip), then up to four foes.
fn spot(view: &View, i: usize, party: usize) -> Vec2 {
    if i < party {
        return hero_spot(view, i);
    }
    let i = (i + 1 - party).min(4);
    if upright(view) {
        // a phone held upright: the hero low on the left, the foes above, staggered so their moves don't overlap
        let x = |f: f32| (view.w * f).round();
        return match i {
            0 => Vec2::new(x(-0.22), -150.0),
            1 => Vec2::new(x(0.2), 0.0),
            2 => Vec2::new(x(-0.2), 80.0),
            3 => Vec2::new(x(0.22), 120.0),
            _ => Vec2::new(x(-0.05), 160.0),
        };
    }
    let w = view.w.min(560.0);
    let x = |f: f32| (w * f - w / 2.0).round();
    match i {
        0 => Vec2::new(x(0.24), -24.0),
        1 => Vec2::new(x(0.62), -14.0),
        2 => Vec2::new(x(0.78), -46.0),
        3 => Vec2::new(x(0.82), 12.0),
        _ => Vec2::new(x(0.93), -24.0),
    }
}

/// Where a hero stands: you in front, Pip a step behind and to the side.
fn hero_spot(view: &View, i: usize) -> Vec2 {
    if upright(view) {
        let x = |f: f32| (view.w * f).round();
        return if i == 0 { Vec2::new(x(-0.22), -150.0) } else { Vec2::new(x(-0.04), -118.0) };
    }
    let w = view.w.min(560.0);
    let x = |f: f32| (w * f - w / 2.0).round();
    if i == 0 { Vec2::new(x(0.26), -44.0) } else { Vec2::new(x(0.13), -10.0) }
}

/// The fight backdrops' height (tools/art/backdrops.py), and how many of their rows are above the screen's top.
const BACKDROP_HEIGHT: f32 = 800.0;
const BACKDROP_ABOVE: f32 = 83.0;

/// How far below the screen's top a foe's next-move label may reach: clear of the two-line log.
const LOG_CLEAR: f32 = 34.0;

/// Fighters are drawn this many times their map size, so they read on a phone.
const SCALE: f32 = 2.0;

/// How much bigger than the rest a fighter is drawn: the boss stands out.
fn scale(f: &rules::Fighter) -> f32 {
    match f.sprite {
        _ if f.name == "Rat King" => SCALE * 1.5,
        // the Warden is the Wyrmwood's boss: a thorn beast, but huge
        _ if f.name == "Thorn Warden" => SCALE * 1.25,
        // the sentry is the ring's boss: a security drone, but twice the others
        _ if f.name == "Sentry drone" => SCALE * 1.5,
        // a crow is a bird, not a man in a hat: smaller than the scarecrow
        rules::CROW_SPRITE => SCALE * 0.75,
        // already drawn big: at twice its size it would fill a phone held sideways
        rules::CHIEF_SPRITE | rules::SNAPPER_SPRITE | rules::GOLEM_SPRITE | rules::MASS_SPRITE | rules::VESS_SPRITE | rules::DIRECTOR_SPRITE | rules::FROST_BIG_SPRITE => SCALE * 0.8,
        // a young crab is half grown
        rules::CRAB_SPRITE if f.name == "Young crab" => SCALE * 0.75,
        _ => SCALE,
    }
}

/// The left edge for a caption `w` wide that would start at `x`, moved as little as keeps all of it on the screen.
fn on_screen(x: f32, w: f32, v: &View) -> f32 {
    x.min(v.right() - w - 2.0).max(v.left() + 2.0).round()
}

/// How tall a fighter stands on screen, once scaled (the crown included).
fn height(f: &rules::Fighter) -> f32 {
    scale(f)
        * match f.sprite {
            rules::RAT_SPRITE if f.name == "Rat King" => 22.0,
            rules::RAT_SPRITE => 18.0,
            rules::CROW_SPRITE => 21.0,
            rules::SCARECROW_SPRITE => 42.0, // Whiskers on the hat included
            rules::BOAR_SPRITE => 24.0,
            rules::CHIEF_SPRITE => 47.0,
            rules::CRAB_SPRITE => 17.0,
            rules::EEL_SPRITE => 29.0,
            rules::SNAPPER_SPRITE => 36.0,
            rules::SLIME_SPRITE => 24.0,
            rules::BAT_SPRITE => 17.0,
            rules::GOLEM_SPRITE => 44.0,
            rules::MASS_SPRITE | rules::VESS_SPRITE => 46.0,
            rules::DIRECTOR_SPRITE => 64.0,
            rules::FROST_BIG_SPRITE => 62.0,
            rules::PIP_FOE_SPRITE => 26.0,
            rules::WISP_SPRITE => 14.0,
            rules::WOLF_SPRITE => 24.0,
            rules::THORN_SPRITE => 28.0,
            _ if f.hero => 26.0,
            _ => 30.0,
        }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    mut battle: ResMut<Battle>,
    font: Res<Font>,
    view: Res<View>,
    asset_server: Res<AssetServer>,
    root: Single<Entity, With<UiRoot>>,
    old: Query<Entity, With<BattleView>>,
    using: Res<Using>,
    mut last: Local<Option<(View, Using)>>,
) {
    let now = Some((*view, *using));
    if *last != now {
        *last = now;
        battle.dirty = true;
    }
    if !battle.dirty {
        return;
    }
    battle.dirty = false;
    for e in &old {
        commands.entity(e).despawn();
    }
    let b = &mut *battle;
    b.buttons.clear();
    b.foe_hits.clear();
    b.hero_hits.clear();
    let Some(fight) = b.fight.as_ref() else {
        return;
    };
    let v = *view;
    let holder = commands
        .spawn((BattleView, Transform::from_xyz(0.0, 0.0, 10.0), Visibility::default(), ChildOf(*root)))
        .id();
    let beat = match b.phase {
        Phase::Playing(n) => fight.beats.get(n),
        _ => fight.beats.last(),
    };
    let hp = |i: usize| beat.and_then(|bt| bt.hp.get(i).copied()).unwrap_or(fight.fighters[i].hp);

    // the backdrop: the training yard, the inn's cellar or the Fields
    let backdrop = match b.area.as_str() {
        "fields" => "textures/ui/battle_fields.png",
        "woods" => "textures/ui/battle_woods.png",
        "river" => "textures/ui/battle_river.png",
        "mine_road" => "textures/ui/battle_hill.png",
        "mine" | "mine_deep" => "textures/ui/battle_mine.png",
        "wyrmwood" | "irondoor" => "textures/ui/battle_wyrm.png",
        "hearthvale" | "burning" => "textures/ui/battle_yard.png",
        "ring" => "textures/ui/battle_ring.png",
        "undercroft" => "textures/ui/battle_under.png",
        "vats" | "row_nine" => "textures/ui/battle_vats.png",
        "archive" => "textures/ui/battle_archive.png",
        "surface" => "textures/ui/battle_surface.png",
        "spire" => "textures/ui/battle_spire.png",
        _ => "textures/ui/battle_cellar.png",
    };
    // its top rows (sky, a back wall, a tree line) just above the screen's top, so the scenery shows behind the
    // foes however the phone is held; the rest is ground, deep enough for a phone held upright
    commands.spawn((
        Sprite::from_image(asset_server.load(backdrop)),
        Transform::from_xyz(0.0, backdrop_y(&v), 0.0),
        ChildOf(holder),
    ));

    // fighters
    let party = fight.party;
    for (i, f) in fight.fighters.iter().enumerate() {
        // a beaten foe stays only for the beat that beats it (it blinks out); while the next hero chooses, it's gone
        let beaten_now = matches!(b.phase, Phase::Playing(_)) && beat.is_some_and(|bt| bt.target == Some(i));
        if !f.hero && hp(i) <= 0 && !beaten_now {
            continue;
        }
        // called in later this round: hidden until it runs in
        if matches!(b.phase, Phase::Playing(_)) && beat.is_some_and(|bt| bt.hp.get(i).is_none()) {
            continue;
        }
        let feet = spot(&v, i, party);
        let body = {
            let sprite = Sprite::from_image(asset_server.load(f.sprite)); // foes face left, at the heroes
            // the heroes' sprites have three empty rows under the feet
            let lift = if f.hero { Vec2::new(0.0, -3.0 * scale(f)) } else { Vec2::ZERO };
            commands
                .spawn((
                    sprite,
                    Anchor::BOTTOM_CENTER,
                    Transform::from_translation((feet + lift).extend(1.0 + (100.0 - feet.y) / 1000.0)).with_scale(Vec3::splat(scale(f))),
                    ChildOf(holder),
                ))
                .id()
        };
        if f.hero && party > 1 && b.phase == Phase::Choosing && i == fight.active && !b.help {
            // whose turn it is: a gold marker over their head, bobbing
            let top = feet + Vec2::new(0.0, height(f) + 6.0);
            for (dy, w) in [(0.0, 7.0), (-2.0, 5.0), (-4.0, 3.0), (-6.0, 1.0)] {
                commands.spawn((
                    Sprite::from_color(ui::GOLD, Vec2::new(w, 2.0)),
                    Transform::from_translation((top + Vec2::new(0.0, dy)).extend(6.0)),
                    ChildOf(holder),
                ));
            }
        }
        commands.entity(body).insert(Stand { slot: i, home: feet });
        if f.sprite == rules::SCARECROW_SPRITE {
            // Whiskers, stuck on its hat, as on the map
            commands.spawn((
                Sprite::from_image(asset_server.load("textures/fields/whiskers.png")),
                Anchor::BOTTOM_CENTER,
                Transform::from_xyz(0.0, 25.0, 0.1),
                ChildOf(body),
            ));
        }
        if f.name == "Rat King" {
            // a crown: well, a thimble
            for (dx, dy, w, h) in [(-10.0, 16.0, 9.0, 2.0), (-10.0, 18.0, 1.0, 2.0), (-6.0, 18.0, 1.0, 3.0), (-2.0, 18.0, 1.0, 2.0)] {
                commands.spawn((
                    Sprite::from_color(ui::GOLD, Vec2::new(w, h)),
                    Anchor::BOTTOM_LEFT,
                    Transform::from_xyz(dx, dy, 0.1),
                    ChildOf(body),
                ));
            }
        }
        if let Some(bt) = beat
            && bt.target == Some(i)
            && matches!(b.phase, Phase::Playing(_))
            && let Some((n, heal)) = bt.popup
        {
            let text = if heal { format!("+{n}") } else { format!("{n}") };
            let shown = if heal { 0.2 } else { IMPACT };
            let p = commands
                .spawn((Float(-shown), Transform::from_translation((feet + Vec2::new(-4.0, height(f) + 4.0)).extend(5.0)), Visibility::default(), ChildOf(holder)))
                .id();
            font.spawn_shadowed(&mut commands, p, &text, Vec2::ZERO, if heal { ui::GRASS } else { ui::GOLD });
        }
        if !f.hero {
            // health and stagger under the feet; the next move above the head
            let x = feet.x - 13.0;
            let tall = height(f);
            ui::bar(&mut commands, holder, Vec2::new(x, feet.y - 3.0), 24.0, hp(i) as f32 / f.max_hp as f32, ui::FLAME);
            if f.stagger_max > 0 {
                let fill = if f.staggered { 1.0 } else { f.stagger as f32 / f.stagger_max as f32 };
                ui::bar(&mut commands, holder, Vec2::new(x, feet.y - 7.0), 24.0, fill, ui::AMBER);
            }
            if b.phase == Phase::Choosing
                && let Some(text) = fight.intent_text(i)
            {
                let w = font::width(&text) + 8.0;
                // above the head, but never under the log at the top (a tall boss reaches it)
                let top = (feet.y + tall + 16.0).min(v.top() - LOG_CLEAR);
                let p = ui::panel(&mut commands, holder, Vec2::new(on_screen(feet.x - w / 2.0, w, &v), top), Vec2::new(w, 13.0), 3.0);
                let color = if fight.danger(i) { ui::FLAME } else if f.staggered { ui::GOLD } else { ui::BONE };
                font.spawn(&mut commands, p, &text, Vec2::new(4.0, -3.0), color, None);
                if i == b.target && fight.foes().count() > 1 {
                    commands.spawn((
                        Sprite::from_color(ui::GOLD, Vec2::new(5.0, 3.0)),
                        Anchor::TOP_LEFT,
                        Transform::from_xyz(feet.x - 2.0, top + 6.0, 4.0),
                        ChildOf(holder),
                    ));
                }
            }
            let hit = Hit { at: Vec2::new(feet.x - 22.0, feet.y + tall + 4.0), size: Vec2::new(44.0, tall + 12.0) };
            let picked = using.keys() && i == b.target || b.hover == Hover::Foe(i);
            if picked && b.phase == Phase::Choosing && !b.help && fight.foes().count() > 1 {
                ui::cursor(&mut commands, holder, hit, 2.5);
            }
            b.foe_hits.push((hit, i));
        }
    }

    if let (Phase::Playing(_), Some(bt)) = (b.phase, beat) {
        effects(&mut commands, holder, fight, bt, &v);
    }

    // the log, top middle
    // clear of the page's full-screen button in the top-right corner
    let log_w = (v.w - 2.0 * (ui::FULLSCREEN_BUTTON + 6.0)).min(464.0);
    let text = match (b.phase, beat) {
        (Phase::Over, _) if fight.outcome() == Outcome::Won => {
            let (gold, xp) = fight.reward();
            let up = level_for(b.xp + xp) > level_for(b.xp);
            let level = if up { format!(" Level {}!", level_for(b.xp + xp)) } else { String::new() };
            format!("Victory! +{gold} gold, +{xp} XP.{level} {}", using.go_on())
        }
        (Phase::Over, _) => format!("You are beaten... {}", using.go_on()),
        (Phase::Choosing, _) if b.help => match *using {
            Using::Finger => "Tap anywhere to close.",
            Using::Mouse => "Click anywhere to close.",
            Using::Keys => "Space to close.",
        }
        .to_string(),
        (Phase::Choosing, Some(bt)) if bt.text.starts_with("Tip") => {
            if using.keys() { format!("{} (Left, right: action. Space: do it.)", bt.text) } else { bt.text.clone() }
        }
        (Phase::Choosing, _) => prompt(fight, *using),
        (_, Some(bt)) if b.opening => format!("{} {}", bt.text, using.go_on()),
        (_, Some(bt)) => bt.text.clone(),
        _ => String::new(),
    };
    // two lines fit; a narrow screen wraps to more and the log grows to hold them
    let log_lines = font::wrap(&text, log_w - 12.0).len().max(2) as f32;
    let p = ui::panel(
        &mut commands,
        holder,
        Vec2::new(-(log_w / 2.0).floor(), v.top() - 4.0),
        Vec2::new(log_w, 26.0 + (log_lines - 2.0) * font::line()),
        6.0,
    );
    font.spawn(&mut commands, p, &text, Vec2::new(6.0, -4.0), ui::BONE, Some(log_w - 12.0));
    // help button
    let hp_ = ui::panel(&mut commands, holder, Vec2::new(v.right() - 22.0, v.top() - ui::FULLSCREEN_BUTTON - 8.0), Vec2::new(16.0, 15.0), 6.0);
    font.spawn(&mut commands, hp_, if using.keys() { "H" } else { "?" }, Vec2::new(6.0, -4.0), ui::GOLD, None);

    // the actions, along the bottom: one row, or as many rows as a narrow screen needs
    let mut actions = vec![(Action::Attack, "Attack".to_string())];
    let class = fight.actor().class.unwrap_or(crate::story::Class::Fighter);
    for s in Skill::of(class) {
        // an upgraded skill shows a plus
        let plus = if fight.actor().upgrade_for(s).is_some() { "+" } else { "" };
        actions.push((Action::Skill(s), format!("{}{plus} ({})", s.name(), s.cost())));
    }
    actions.push((Action::Guard, "Guard".to_string()));
    actions.push((Action::Potion, format!("Potion x{}", fight.potions)));
    if fight.knows_rewrite {
        actions.push((Action::Rewrite, "Rewrite".to_string()));
    }
    let gap = 4.0;
    let per_row = (((v.w - 8.0 + gap) / (76.0 + gap)).floor() as usize).clamp(1, actions.len());
    let rows = actions.len().div_ceil(per_row);
    let bw = if rows == 1 { 76.0 } else { ((v.w - 8.0 - (per_row - 1) as f32 * gap) / per_row as f32).floor() };
    let rows_up = (rows - 1) as f32 * 28.0;

    // the heroes' cards, bottom left, above the actions: health, Focus, level; the one choosing now in gold
    let card_w = if fight.party > 1 { 108.0 } else { 124.0 };
    let bottom = v.bottom() + 4.0;
    for (i, h) in fight.heroes() {
        let at = Vec2::new(v.left() + 4.0 + i as f32 * (card_w + 4.0), bottom + 58.0 + rows_up);
        let card = ui::panel(&mut commands, holder, at, Vec2::new(card_w, 30.0), 6.0);
        let choosing = fight.party > 1 && b.phase == Phase::Choosing && i == fight.active;
        let name_color = if hp(i) <= 0 { ui::SLATE } else if choosing { ui::GOLD } else { ui::BONE };
        font.spawn(&mut commands, card, &format!("{}  {}/{}", h.name, hp(i).max(0), h.max_hp), Vec2::new(5.0, -4.0), name_color, None);
        ui::bar(&mut commands, card, Vec2::new(5.0, -14.0), 60.0, hp(i).max(0) as f32 / h.max_hp as f32, ui::GRASS);
        for k in 0..rules::MAX_FOCUS {
            let lit = k < h.focus;
            commands.spawn((
                Sprite::from_color(if lit { ui::GOLD } else { ui::SLATE }, Vec2::new(4.0, 4.0)),
                Anchor::TOP_LEFT,
                Transform::from_xyz(5.0 + k as f32 * 6.0, -21.0, 0.5),
                ChildOf(card),
            ));
        }
        let note = if fight.party > 1 && fight.acted.get(i).copied().unwrap_or(false) && b.phase == Phase::Choosing {
            "done".to_string()
        } else {
            format!("Lv {}", level_for(b.xp))
        };
        font.spawn(&mut commands, card, &note, Vec2::new(37.0, -19.0), ui::ASH, None);
        let hit = Hit { at, size: Vec2::new(card_w, 30.0) };
        // another hero's card: a click lets them go first
        if b.hover == Hover::Card(i) && i != fight.active && fight.party > 1 && !fight.acted.get(i).copied().unwrap_or(true) {
            ui::cursor(&mut commands, holder, hit, 3.0);
        }
        b.hero_hits.push((hit, i));
    }

    // actions, along the bottom
    if b.phase == Phase::Choosing && !b.help {
        let total = per_row as f32 * (bw + gap) - gap;
        let x0 = if rows == 1 {
            (v.left() + 4.0 + card_w + 6.0).max(-(total / 2.0).floor()).min(v.right() - 4.0 - total)
        } else {
            v.left() + 4.0
        };
        for (k, (a, label)) in actions.into_iter().enumerate() {
            let (row, col) = (k / per_row, k % per_row);
            let at = Vec2::new(x0 + col as f32 * (bw + gap), bottom + 26.0 + rows_up - row as f32 * 28.0);
            let hit = Hit { at, size: Vec2::new(bw, 24.0) };
            let color = if fight.can(a) { ui::BONE } else { ui::SLATE };
            ui::button(&mut commands, &font, holder, hit, &label, color);
            if using.keys() && k == b.cursor || b.hover == Hover::Button(k) && fight.can(a) {
                ui::cursor(&mut commands, holder, hit, 3.0);
            }
            b.buttons.push((hit, a));
        }
    }
    if b.help {
        let w = (v.w - 16.0).min(420.0);
        let mut lines = vec![
            match *using {
                Using::Finger => "With Pip along, each of you acts once a turn. Tap a card to pick who goes first.",
                Using::Mouse => "With Pip along, each of you acts once a turn. Click a card to pick who goes first.",
                Using::Keys => "With Pip along, each of you acts once a turn. Tab picks who goes first.",
            }
            .to_string(),
            "Each foe shows its next move above it. Plan for it.".to_string(),
            "Attack and Guard each add a Focus dot. Skills spend dots.".to_string(),
            "Guard halves the hits you take this turn.".to_string(),
            "Hits fill a foe's orange stagger bar. Full, it loses its move.".to_string(),
            format!(
                "Potions heal {} on whoever is hurt most. You carry {} at most.",
                rules::POTION_HEAL,
                crate::story::MAX_POTIONS
            ),
        ];
        if fight.knows_rewrite {
            lines.push("Rewrite: free, once a fight. The foe you aim at forgets its next move.".to_string());
        }
        if fight.party < 2 {
            lines.remove(0);
        }
        for (_, h) in fight.heroes() {
            // an upgraded skill's line says what the upgrade does instead, so the help stays short
            for s in h.class.map(Skill::of).unwrap_or([Skill::Bash; 2]) {
                lines.push(match h.upgrade_for(s) {
                    Some(u) => format!("{}: {}", u.name(), u.text()),
                    None => s.help().to_string(),
                });
            }
        }
        lines.dedup();
        let wrapped: Vec<String> = lines.iter().flat_map(|l| font::wrap(l, w - 12.0)).collect();
        let tall = 12.0 + wrapped.len() as f32 * font::line();
        let p = ui::panel(&mut commands, holder, Vec2::new(-(w / 2.0).floor(), (tall / 2.0).round()), Vec2::new(w, tall), 8.0);
        let mut y = -6.0;
        for wrapped in wrapped {
            {
                font.spawn(&mut commands, p, &wrapped, Vec2::new(6.0, y), ui::BONE, None);
                y -= font::line();
            }
        }
    }
}

fn float(time: Res<Time>, mut q: Query<(&mut Float, &mut Transform, &mut Visibility)>) {
    for (mut f, mut t, mut vis) in &mut q {
        if f.0 < 0.0 {
            f.0 += time.delta_secs();
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        let before = (f.0 * 24.0) as i32;
        f.0 += time.delta_secs();
        let after = (f.0 * 24.0).min(14.0) as i32;
        t.translation.y += (after - before.min(14)) as f32;
    }
}

// ---- animation -------------------------------------------------------------------------------------------
//
// Each beat lasts BEAT_SECONDS. A blow: the attacker winds up, runs at the target, lands the blow at IMPACT
// (the target is knocked back and flashes, sparks fly, the number pops up), holds, and walks back. Everything
// moves by whole virtual pixels and nothing is scaled or turned.

/// When a blow lands, seconds into the beat.
const IMPACT: f32 = 0.3;
const WIND_UP: f32 = 0.1;
const HOLD_UNTIL: f32 = 0.5;
const BACK_BY: f32 = 0.74;
/// How far in front of the target an attacker stops.
const CONTACT: f32 = 24.0;
/// The hero's walk in a fight: frames walking right, then walking left (drawn flipped).
const HERO_RIGHT: usize = 8;
const HERO_LEFT: usize = 4;

fn ease(s: f32) -> f32 {
    let s = s.clamp(0.0, 1.0);
    s * s * (3.0 - 2.0 * s)
}

/// 0 → 1 → 0 over `from..to`.
fn bump(t: f32, from: f32, to: f32) -> f32 {
    if t <= from || t >= to { 0.0 } else { (std::f32::consts::PI * (t - from) / (to - from)).sin() }
}

/// Which way a fighter faces: the hero right, foes left.
fn facing(fight: &Fight, slot: usize) -> f32 {
    if fight.fighters.get(slot).is_some_and(|f| f.hero) { 1.0 } else { -1.0 }
}

/// A beat whose move lands a blow on its target.
fn lands(bt: &rules::Beat) -> bool {
    matches!(bt.fx, Fx::Hit(_) | Fx::Big) && bt.popup.is_some_and(|(_, heal)| !heal)
}

/// Where a fighter is drawn this moment, relative to where they stand, and how: tint, shown, hero frame.
struct Pose {
    off: Vec2,
    color: Color,
    shown: bool,
    frame: usize,
}

fn pose(battle: &Battle, fight: &Fight, slot: usize, homes: &[(usize, Vec2)], clock: f32) -> Pose {
    let mut p = Pose { off: Vec2::ZERO, color: Color::WHITE, shown: true, frame: HERO_RIGHT };
    let dir = facing(fight, slot);
    let is_hero = fight.fighters.get(slot).is_some_and(|f| f.hero);
    let home_of = |i: usize| homes.iter().find(|(s, _)| *s == i).map(|(_, h)| *h);
    let Phase::Playing(n) = battle.phase else {
        // between turns everyone breathes, a pixel up and down, out of step with each other
        let up = ((clock * 1.5 + slot as f32 * 0.37) % 1.0) < 0.5;
        p.off.y = if up { 1.0 } else { 0.0 };
        let down = is_hero && fight.fighters[slot].hp <= 0;
        if down {
            // a hero who is down sits the fight out, greyed
            p.off.y = 0.0;
            p.color = Color::srgb(0.45, 0.45, 0.55);
        }
        if battle.phase == Phase::Over && is_hero && !down {
            if fight.outcome() == Outcome::Won {
                p.off.y = ((clock * 7.0).sin().abs() * 6.0).round();
            } else {
                p.off.y = 0.0;
                p.color = Color::srgb(0.45, 0.45, 0.55);
            }
        }
        return p;
    };
    let Some(bt) = fight.beats.get(n) else { return p };
    let t = battle.t;
    if bt.actor == Some(slot) {
        match bt.fx {
            Fx::Hit(Kind::Strike) | Fx::Big if bt.target.is_some_and(|tg| tg != slot) => {
                let home = home_of(slot).unwrap_or_default();
                let target = bt.target.and_then(home_of).unwrap_or(home);
                let to = Vec2::new(target.x - dir * CONTACT, target.y) - home;
                let big = bt.fx == Fx::Big;
                let back = Vec2::new(-dir * if big { 8.0 } else { 3.0 }, 0.0);
                p.off = if t < WIND_UP {
                    back * ease(t / WIND_UP)
                } else if t < IMPACT {
                    let s = (t - WIND_UP) / (IMPACT - WIND_UP);
                    let hop = if big { 12.0 * (std::f32::consts::PI * s).sin() } else { 0.0 };
                    back.lerp(to, s * s) + Vec2::new(0.0, hop)
                } else if t < HOLD_UNTIL {
                    to
                } else {
                    to.lerp(Vec2::ZERO, ease((t - HOLD_UNTIL) / (BACK_BY - HOLD_UNTIL)))
                };
                let step = (t * 14.0) as usize % 4;
                p.frame = if (WIND_UP..IMPACT).contains(&t) {
                    HERO_RIGHT + step
                } else if (HOLD_UNTIL..BACK_BY).contains(&t) {
                    HERO_LEFT + step
                } else if (IMPACT..HOLD_UNTIL).contains(&t) {
                    HERO_RIGHT + 1
                } else {
                    HERO_RIGHT
                };
                if !is_hero && (WIND_UP..BACK_BY).contains(&t) && !(IMPACT..HOLD_UNTIL).contains(&t) {
                    // a rat scuttles
                    p.off.y += (step % 2) as f32;
                }
            }
            Fx::Hit(Kind::Water) => p.off.x = dir * (6.0 * bump(t, 0.0, 0.45)).round(),
            Fx::Hit(Kind::Shock) => p.off.y = (6.0 * bump(t, 0.0, 0.4)).round(),
            Fx::Guard => p.off.x = -dir * (3.0 * bump(t, 0.0, 0.35)).round(),
            Fx::Heal => {
                p.off.y = (3.0 * bump(t, 0.0, 0.3)).round();
                if (0.2..0.45).contains(&t) {
                    p.color = Color::srgb(0.75, 1.6, 0.75);
                }
            }
            Fx::Charge => {
                p.off.x = if (t * 30.0) as i32 % 2 == 0 { 1.0 } else { -1.0 };
                if (t * 6.0) as i32 % 2 == 1 {
                    p.color = Color::srgb(1.6, 0.95, 0.6);
                }
            }
            Fx::Idle => p.off.y = (3.0 * (bump(t, 0.0, 0.25) + bump(t, 0.3, 0.55))).round(),
            _ => {}
        }
    }
    if bt.target == Some(slot) {
        match bt.fx {
            _ if lands(bt) && t >= IMPACT => {
                let k = t - IMPACT;
                // knocked back, away from whoever hit them
                p.off.x += -dir * (7.0 * (1.0 - k / 0.25).max(0.0)).round();
                if k < 0.07 {
                    p.color = Color::linear_rgb(8.0, 8.0, 8.0);
                } else if k < 0.4 && (k * 14.0) as i32 % 2 == 0 {
                    p.color = Color::srgb(1.0, 0.4, 0.4);
                }
                let beaten = bt.hp.get(slot).is_some_and(|&hp| hp <= 0);
                if beaten && !is_hero && t > HOLD_UNTIL {
                    // a beaten foe blinks out
                    p.shown = t < 0.85 && (t * 20.0) as i32 % 2 == 0;
                    p.off.y -= ((t - HOLD_UNTIL) * 12.0).round();
                }
            }
            Fx::Reel => p.off.x += (2.0 * (t * 16.0).sin()).round(),
            Fx::Summon => {
                // the newcomer scurries in from the right
                let s = (t / 0.45).min(1.0);
                p.off.x += (160.0 * (1.0 - s) * (1.0 - s)).round();
                p.off.y += ((s * std::f32::consts::PI * 3.0).sin().abs() * 4.0 * (1.0 - s)).round();
            }
            _ => {}
        }
    }
    if is_hero && bt.hp.get(slot).is_some_and(|&hp| hp <= 0) && (t > HOLD_UNTIL || bt.target != Some(slot)) {
        p.color = Color::srgb(0.45, 0.45, 0.55);
    }
    p
}

fn anim(time: Res<Time>, battle: Res<Battle>, mut stands: Query<(&Stand, &mut Transform, &mut Sprite, &mut Visibility)>) {
    let Some(fight) = battle.fight.as_ref() else { return };
    let homes: Vec<(usize, Vec2)> = stands.iter().map(|(s, ..)| (s.slot, s.home)).collect();
    let clock = time.elapsed_secs();
    for (stand, mut tf, mut sprite, mut vis) in &mut stands {
        let p = pose(&battle, fight, stand.slot, &homes, clock);
        let at = (stand.home + p.off).round();
        tf.translation.x = at.x;
        tf.translation.y = at.y;
        sprite.color = p.color;
        *vis = if p.shown { Visibility::Inherited } else { Visibility::Hidden };
        if stand.slot == 0 {
            // the hero walks back to its place facing left
            sprite.flip_x = (HERO_LEFT..HERO_LEFT + 4).contains(&p.frame);
        }
    }
}

/// A square of colour flying about for a moment: sparks, droplets, a bolt, a shield.
#[derive(Component)]
struct Particle {
    t0: f32,
    t1: f32,
    from: Vec2,
    to: Vec2,
    /// Height of the arc it flies in.
    arc: f32,
    /// Pixels it falls by the end.
    fall: f32,
    /// Circles round `from` at this radius and speed (radians a second), starting at `to.x` radians.
    orbit: Option<(f32, f32)>,
}

impl Particle {
    fn still(t0: f32, t1: f32, at: Vec2) -> Self {
        Self { t0, t1, from: at, to: at, arc: 0.0, fall: 0.0, orbit: None }
    }
    fn fly(t0: f32, t1: f32, from: Vec2, to: Vec2) -> Self {
        Self { t0, t1, from, to, arc: 0.0, fall: 0.0, orbit: None }
    }
}

fn particles(battle: Res<Battle>, mut q: Query<(&Particle, &mut Transform, &mut Visibility)>) {
    let t = match battle.phase {
        Phase::Playing(_) => battle.t,
        _ => f32::MAX,
    };
    for (p, mut tf, mut vis) in &mut q {
        if t < p.t0 || t > p.t1 {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        let s = (t - p.t0) / (p.t1 - p.t0).max(1e-3);
        let at = if let Some((r, speed)) = p.orbit {
            let a = p.to.x + speed * (t - p.t0);
            p.from + Vec2::new(a.cos() * r, a.sin() * r * 0.4)
        } else {
            p.from.lerp(p.to, s) + Vec2::new(0.0, p.arc * 4.0 * s * (1.0 - s) - p.fall * s * s)
        };
        let at = at.round();
        tf.translation.x = at.x;
        tf.translation.y = at.y;
    }
}

/// The sparks, droplets and so on for a beat, spawned hidden; `particles` shows each in its moment.
fn effects(commands: &mut Commands, holder: Entity, fight: &Fight, bt: &rules::Beat, v: &View) {
    let at = |i: usize| spot(v, i, fight.party);
    let middle = |i: usize| at(i) + Vec2::new(0.0, (height(&fight.fighters[i]) * 0.5).round());
    let mut put = |color: Color, size: f32, p: Particle| {
        commands.spawn((
            Sprite::from_color(color, Vec2::splat(size)),
            Transform::from_translation(p.from.extend(8.0)),
            Visibility::Hidden,
            p,
            ChildOf(holder),
        ));
    };
    // eight ways out from a point, for bursts
    let burst = |k: usize| {
        let a = k as f32 * std::f32::consts::TAU / 8.0 + 0.3;
        Vec2::new(a.cos(), a.sin())
    };
    let (Some(actor), target) = (bt.actor, bt.target) else { return };
    let dir = facing(fight, actor);
    match bt.fx {
        fx @ (Fx::Hit(_) | Fx::Big) if lands(bt) => {
            let Some(tg) = target else { return };
            let kind = if let Fx::Hit(k) = fx { k } else { Kind::Strike };
            let c = middle(tg);
            let big = fx == Fx::Big;
            match kind {
                Kind::Strike => {
                    // a slash across the target, drawn in over a few frames
                    let len = if big { 9.0 } else { 6.0 };
                    let n = (len * 2.0) as usize;
                    for k in 0..=n {
                        let s = k as f32 / n as f32;
                        let p = c + Vec2::new(-len * dir, len).lerp(Vec2::new(len * dir, -len), s);
                        let color = if k % 3 == 0 { ui::GOLD } else { ui::BONE };
                        put(color, if big { 3.0 } else { 2.0 }, Particle::still(IMPACT + s * 0.05, IMPACT + 0.14, p));
                    }
                    if big {
                        for k in 0..=12 {
                            let s = k as f32 / 12.0;
                            let p = c + Vec2::new(-6.0, -6.0).lerp(Vec2::new(6.0, 6.0), s);
                            put(ui::FLAME, 2.0, Particle::still(IMPACT + 0.04 + s * 0.05, IMPACT + 0.18, p));
                        }
                    }
                }
                Kind::Water => {
                    // a ball of water thrown in an arc, then a splash
                    let from = middle(actor) + Vec2::new(dir * 10.0, 4.0);
                    for k in 0..4 {
                        let lag = k as f32 * 0.025;
                        let mut p = Particle::fly(0.06 + lag, IMPACT + lag * 0.5, from, c);
                        p.arc = 22.0;
                        put(if k == 0 { ui::BONE } else { ui::ICE }, if k == 0 { 3.0 } else { 2.0 }, p);
                    }
                    for k in 0..10 {
                        let d = burst(k) * Vec2::new(14.0, 10.0) + Vec2::new(0.0, 6.0);
                        let mut p = Particle::fly(IMPACT, IMPACT + 0.35, c, c + d);
                        p.fall = 12.0;
                        p.arc = 6.0;
                        put(if k % 2 == 0 { ui::ICE } else { ui::SKY }, 2.0, p);
                    }
                }
                Kind::Shock => {
                    // a bolt from above, flickering twice
                    let top = c + Vec2::new(0.0, 90.0);
                    let mut points = vec![top];
                    for k in 1..=9 {
                        let s = k as f32 / 9.0;
                        let jag = if k == 9 { 0.0 } else if k % 2 == 0 { 5.0 } else { -5.0 };
                        points.push(top.lerp(c, s) + Vec2::new(jag, 0.0));
                    }
                    for (a, b) in points.iter().zip(points.iter().skip(1)) {
                        for m in 0..5 {
                            let p = a.lerp(*b, m as f32 / 5.0);
                            for (t0, t1) in [(IMPACT - 0.05, IMPACT + 0.06), (IMPACT + 0.12, IMPACT + 0.18)] {
                                put(ui::GOLD, 3.0, Particle::still(t0, t1, p));
                                put(ui::BONE, 1.0, Particle::still(t0, t1, p + Vec2::new(1.0, 1.0)));
                            }
                        }
                    }
                }
            }
            // sparks off the blow
            for k in 0..8 {
                let d = burst(k) * if big { 18.0 } else { 12.0 };
                let mut p = Particle::fly(IMPACT, IMPACT + 0.25, c, c + d);
                p.fall = 6.0;
                put(if k % 2 == 0 { ui::GOLD } else { ui::AMBER }, 1.0, p);
            }
        }
        Fx::Guard => {
            // a shield of light in front of them
            let base = at(actor);
            let x = base.x + dir * 13.0;
            let tall = height(&fight.fighters[actor]).min(40.0);
            let mut y = base.y + 4.0;
            while y < base.y + tall {
                put(ui::ICE, 2.0, Particle::still(0.1, 0.95, Vec2::new(x, y)));
                y += 2.0;
            }
            for k in 1..3 {
                let kx = x - dir * k as f32 * 2.0;
                put(ui::ICE, 2.0, Particle::still(0.1, 0.95, Vec2::new(kx, base.y + 4.0)));
                put(ui::ICE, 2.0, Particle::still(0.1, 0.95, Vec2::new(kx, base.y + tall)));
            }
            put(ui::BONE, 2.0, Particle::still(0.1, 0.35, Vec2::new(x, (base.y + tall * 0.6).round())));
        }
        Fx::Heal => {
            let base = at(actor);
            let xs = [-9.0, 6.0, -3.0, 10.0, -7.0, 2.0, 8.0, -10.0, 4.0];
            let ys = [4.0, 12.0, 20.0, 6.0, 28.0, 16.0, 24.0, 14.0, 32.0];
            for (k, (x, y)) in xs.iter().zip(ys).enumerate() {
                let t0 = 0.05 + k as f32 * 0.05;
                let from = base + Vec2::new(*x, y);
                put(ui::GRASS, 2.0, Particle::fly(t0, t0 + 0.45, from, from + Vec2::new(0.0, 18.0)));
                put(ui::BONE, 1.0, Particle::fly(t0, t0 + 0.3, from + Vec2::new(0.0, 2.0), from + Vec2::new(0.0, 20.0)));
            }
        }
        Fx::Charge => {
            let c = middle(actor);
            for k in 0..12 {
                let t0 = k as f32 * 0.05;
                let d = burst(k % 8) * (24.0 + (k / 8) as f32 * 8.0);
                put(if k % 2 == 0 { ui::FLAME } else { ui::AMBER }, 2.0, Particle::fly(t0, t0 + 0.3, c + d, c));
            }
        }
        Fx::Reel => {
            let top = at(actor) + Vec2::new(0.0, height(&fight.fighters[actor]) + 4.0);
            for k in 0..3 {
                let mut p = Particle::still(0.0, BEAT_SECONDS, top);
                p.orbit = Some((9.0, 7.0));
                p.to.x = k as f32 * std::f32::consts::TAU / 3.0;
                put(ui::GOLD, 2.0, p);
            }
        }
        Fx::Summon => {
            if let Some(tg) = target {
                let base = at(tg);
                for k in 0..6 {
                    let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                    let d = Vec2::new(side * (6.0 + k as f32 * 2.0), 4.0 + k as f32);
                    let mut p = Particle::fly(0.45, 0.75, base, base + d);
                    p.fall = 4.0;
                    put(ui::STONE, 2.0, p);
                }
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    /// What a foe is about to do is read off its caption: all of it is on an upright phone's screen, for every move of
    /// every foe, wherever the foe stands (the Thirty-Seven's ran off the right edge).
    #[test]
    fn every_caption_fits_an_upright_phone() {
        let v = View { w: 234.0, h: 506.0 };
        for id in rules::FIGHTS {
            let mut story = Story { name: "Rowan".into(), class: Some(crate::story::Class::Fighter), ..default() };
            story.flags.insert("pip_joined".into());
            let mut fight = Fight::new(id, &story);
            for step in 0..12 {
                for i in fight.foes().map(|(i, _)| i).collect::<Vec<_>>() {
                    fight.fighters[i].step = step;
                    let Some(text) = fight.intent_text(i) else { continue };
                    let w = font::width(&text) + 8.0;
                    for x in [v.left(), 0.0, v.right()] {
                        let left = on_screen(x - w / 2.0, w, &v);
                        assert!(left >= v.left() && left + w <= v.right(), "{id}: {text:?} is {w} wide");
                    }
                }
            }
        }
    }

    /// Every way a fight starts in play (a tap on a foe, the end of a talk, the debug order) writes `StartFight` and
    /// nothing else; only this plugin sets `Mode::Battle` (a second set re-enters Battle and clears the fight, so
    /// fights could not start from play). Guards the other sources.
    #[test]
    fn only_the_battle_plugin_sets_the_battle_mode() {
        for (name, src) in [
            ("interact.rs", include_str!("interact.rs")),
            ("talk.rs", include_str!("talk.rs")),
            ("debug.rs", include_str!("debug.rs")),
            ("story.rs", include_str!("story.rs")),
        ] {
            let code = src.split("mod tests").next().unwrap();
            assert!(!code.contains("set(Mode::Battle)"), "{name} sets Mode::Battle itself: send StartFight instead");
        }
    }

    use super::*;

    /// The fight screen's own systems that open and close a fight (`start`, `clear`), in an app with the real game
    /// modes, plus whatever starts fights in the test. Counts how often the fight screen is left.
    fn fight_app() -> App {
        use bevy::state::app::StatesPlugin;
        let mut app = App::new();
        let mut story = Story { class: Some(crate::story::Class::Fighter), name: "Rowan".into(), potions: 3, ..default() };
        story.hp = story.max_hp();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<Mode>()
            .insert_resource(story)
            .init_resource::<Battle>()
            .init_resource::<Exits>()
            .add_message::<StartFight>()
            .add_systems(Update, start)
            .add_systems(OnExit(Mode::Battle), (clear, |mut n: ResMut<Exits>| n.0 += 1));
        app
    }

    #[derive(Resource, Default)]
    struct Exits(u32);

    /// Which foe the hero is touching on the map (none: `""`).
    #[derive(Resource, Default)]
    struct Touching(&'static str);

    /// Like interact's `step_on`: while walking about, touching a foe asks for its fight, every frame.
    fn touch(touching: Res<Touching>, mut fight: MessageWriter<StartFight>) {
        if !touching.0.is_empty() {
            fight.write(StartFight(touching.0.into()));
        }
    }

    fn set(app: &mut App, mode: Mode) {
        app.world_mut().resource_mut::<NextState<Mode>>().set(mode);
        app.update();
    }

    fn mode(app: &App) -> Mode {
        app.world().resource::<State<Mode>>().get().clone()
    }

    /// The fight on screen, if any.
    fn on(app: &App) -> Option<String> {
        app.world().resource::<Battle>().fight.as_ref().map(|f| f.id.clone())
    }

    /// The fight a player wins: what `Finish::end` does with a tap on the last screen (the fight leaves, the mode
    /// goes to Explore, and its win lines start a talk the same frame or the next).
    fn win(app: &mut App, win_lines: bool) {
        app.world_mut().resource_mut::<Battle>().fight.take();
        set(app, Mode::Explore);
        if win_lines {
            set(app, Mode::Talk);
        }
        assert_eq!(on(app), None);
    }

    /// Two fights in a row as a player has them: the dummy (started by the end of a talk) and its win lines, then
    /// walking into a cellar rat, which asks for its fight every frame the hero touches it. The rat's fight must
    /// open and stay open, whichever runs first of the asking system and `start`: nothing orders them.
    #[test]
    fn a_fight_after_a_fight_stays_open() {
        for before in [false, true] {
            let mut app = fight_app();
            app.init_resource::<Touching>();
            if before {
                app.add_systems(Update, touch.before(start).run_if(in_state(Mode::Explore)));
            } else {
                app.add_systems(Update, touch.after(start).run_if(in_state(Mode::Explore)));
            }
            app.update();
            set(&mut app, Mode::Explore);
            // the dummy: Wenna's talk ends with its fight
            set(&mut app, Mode::Talk);
            app.world_mut().write_message(StartFight("dummy".into()));
            for _ in 0..5 {
                app.update();
            }
            assert_eq!((mode(&app), on(&app).as_deref()), (Mode::Battle, Some("dummy")), "the dummy (asker before start: {before})");
            win(&mut app, true);
            set(&mut app, Mode::Explore);
            // down in the cellar, walking into the first rat
            app.world_mut().resource_mut::<Touching>().0 = "rats_1";
            for _ in 0..8 {
                app.update();
            }
            app.world_mut().resource_mut::<Touching>().0 = "";
            for _ in 0..5 {
                app.update();
            }
            assert_eq!(
                (mode(&app), on(&app).as_deref()),
                (Mode::Battle, Some("rats_1")),
                "the rat's fight cleared itself (asker before start: {before})"
            );
            assert_eq!(app.world().resource::<Exits>().0, 1, "the fight screen was left and re-entered (asker before start: {before})");
            // that fight won (no win lines), straight on into the next rat, touched for frames again
            win(&mut app, false);
            app.world_mut().resource_mut::<Touching>().0 = "rats_2";
            for _ in 0..8 {
                app.update();
            }
            app.world_mut().resource_mut::<Touching>().0 = "";
            app.update();
            assert_eq!((mode(&app), on(&app).as_deref()), (Mode::Battle, Some("rats_2")), "the next rat (asker before start: {before})");
            assert_eq!(app.world().resource::<Exits>().0, 2, "the next rat's screen was re-entered (asker before start: {before})");
        }
    }

    /// The line a fight opens with stays up however long you read, until a tap.
    #[test]
    fn the_opening_line_waits_for_a_tap() {
        let mut app = fight_app();
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(200)));
        app.add_systems(Update, play.run_if(in_state(Mode::Battle)));
        app.update();
        set(&mut app, Mode::Explore);
        app.world_mut().write_message(StartFight("rats_1".into()));
        for _ in 0..200 {
            app.update();
        }
        assert_eq!(app.world().resource::<Battle>().phase, Phase::Playing(0), "the opening line went by itself");
        app.world_mut().resource_mut::<Battle>().opening = false; // what a tap does
        for _ in 0..10 {
            app.update();
        }
        assert_eq!(app.world().resource::<Battle>().phase, Phase::Choosing);
    }

    /// Every other way one fight follows another: a fight straight after a fight's win lines (the talk after it
    /// ends in a fight), a fight asked for twice in one frame, a stale ask arriving on the last screen of a fight
    /// (before the mode has left Battle), and the next fight after that. Each opens once and stays open.
    #[test]
    fn fights_back_to_back_each_open_once() {
        let mut app = fight_app();
        app.update();
        set(&mut app, Mode::Explore);
        let mut exits = 0;
        let mut open = |app: &mut App, id: &str, asks: usize| {
            for _ in 0..asks {
                app.world_mut().write_message(StartFight(id.into()));
            }
            for _ in 0..5 {
                app.update();
            }
            assert_eq!((mode(app), on(app).as_deref()), (Mode::Battle, Some(id)), "{id} didn't open or didn't stay");
            assert_eq!(app.world().resource::<Exits>().0, exits, "{id}: the screen was re-entered");
            exits += 1;
        };
        // a talk that ends in a fight (the dummy), its win lines ending in the next fight (a boss's second round)
        set(&mut app, Mode::Talk);
        open(&mut app, "dummy", 1);
        win(&mut app, true);
        open(&mut app, "rats_1", 1);
        // a stale ask on the fight's last screen is ignored, not a restart of the fight
        app.world_mut().resource_mut::<Battle>().phase = Phase::Over;
        app.world_mut().write_message(StartFight("rats_2".into()));
        app.update();
        assert_eq!(on(&app).as_deref(), Some("rats_1"), "an ask during a fight restarted it");
        win(&mut app, false);
        // asked twice in one frame (a tap on the foe and walking into it), straight from walking about
        open(&mut app, "rats_2", 2);
        win(&mut app, false);
        open(&mut app, "rat_king", 1);
    }

    /// The backdrop covers the screen however the phone is held (upright, the map showed through above and below
    /// a backdrop as tall as a sideways screen), and its scenery rows sit at the top.
    #[test]
    fn the_backdrop_fills_every_screen() {
        // the game's view in world units (its short side is about screen::TARGET_SHORT) for phones from 16:9 to
        // 22:9 and desktop windows, sideways and upright
        for (w, h) in [(506.0, 234.0), (234.0, 506.0), (427.0, 240.0), (240.0, 427.0), (587.0, 240.0), (240.0, 587.0)] {
            let v = View { w, h };
            let y = backdrop_y(&v);
            let (top, bottom) = (y + BACKDROP_HEIGHT / 2.0, y - BACKDROP_HEIGHT / 2.0);
            assert!(top >= v.top() && bottom <= v.bottom(), "{w}x{h}: backdrop {bottom}..{top}");
            assert!(w <= 800.0, "{w}x{h}: wider than the backdrop");
            assert_eq!(top - v.top(), BACKDROP_ABOVE, "{w}x{h}: scenery not at the top");
        }
    }
}
