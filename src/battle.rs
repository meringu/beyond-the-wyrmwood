//! Fights: the screen, the buttons, and playing out each turn beat by beat. The rules are in `rules`.
//!
//! The hero stands on the left, foes on the right with their next move above them. Tap a foe to aim at it,
//! then an action. Each turn plays out one line at a time; a tap hurries it along.

pub mod rules;

use crate::Mode;
use crate::font::{self, Font};
use crate::map::{GoTo, Recast};
use crate::player::PointerInput;
use crate::save::SaveNow;
use crate::screen::GameCamera;
use crate::story::{MAX_POTIONS, Step, Story};
use crate::talk::StartTalk;
use crate::ui::{self, Hit, ShowNote, UiRoot, View};
use bevy::{prelude::*, sprite::Anchor};
use rules::{Action, Fight, Outcome, Skill};

/// Start the fight with this id.
#[derive(Message)]
pub struct StartFight(pub String);

const BEAT_SECONDS: f32 = 1.1;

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
    /// The buttons on screen and what they do.
    buttons: Vec<(Hit, Action)>,
    foe_hits: Vec<(Hit, usize)>,
    dirty: bool,
    help: bool,
}

#[derive(Component)]
struct BattleView;

/// Shakes for a moment (whoever was just hit): seconds left, and where it stands.
#[derive(Component)]
struct Shake(f32, f32);

/// A number floating up from a hit.
#[derive(Component)]
struct Float(f32);

#[derive(Resource)]
struct HeroSheet(Handle<TextureAtlasLayout>);

impl Battle {
    /// For the test readout: whether a foe is about to do something big, the hero's Focus, and whether
    /// the game is waiting for a move.
    pub fn readout(&self) -> (bool, i32, bool, [i32; 3]) {
        let Some(f) = &self.fight else { return (false, 0, false, [0; 3]) };
        let h = f.hero();
        (f.foes().any(|(i, _)| f.danger(i)), h.focus, self.phase == Phase::Choosing, [h.hp, h.max_hp, f.potions])
    }
}

pub struct BattlePlugin;

impl Plugin for BattlePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Battle>()
            .add_message::<StartFight>()
            .add_systems(Startup, setup)
            .add_systems(Update, start)
            .add_systems(
                Update,
                (input, play, draw, shake, float)
                    .chain()
                    .run_if(in_state(Mode::Battle)),
            );
    }
}

fn setup(mut commands: Commands, mut layouts: ResMut<Assets<TextureAtlasLayout>>) {
    commands.insert_resource(HeroSheet(layouts.add(TextureAtlasLayout::from_grid(
        UVec2::new(16, 32),
        4,
        4,
        None,
        None,
    ))));
}

fn start(
    mut requests: MessageReader<StartFight>,
    mut battle: ResMut<Battle>,
    story: Res<Story>,
    mut mode: ResMut<NextState<Mode>>,
) {
    let Some(StartFight(id)) = requests.read().last() else {
        return;
    };
    let fight = Fight::new(id, &story);
    let target = fight.foes().next().map_or(1, |(i, _)| i);
    *battle = Battle {
        target,
        phase: Phase::Playing(0),
        fight: Some(fight),
        dirty: true,
        ..default()
    };
    mode.set(Mode::Battle);
}

#[allow(clippy::too_many_arguments)]
fn input(
    pointer: PointerInput,
    camera: Single<&Camera, With<GameCamera>>,
    keys: Res<ButtonInput<KeyCode>>,
    view: Res<View>,
    mut battle: ResMut<Battle>,
    mut story: ResMut<Story>,
    mut finish: Finish,
) {
    let tap = ui::tapped(&pointer, &camera, &view);
    let key = keys.any_just_pressed([KeyCode::Space, KeyCode::Enter]);
    let b = &mut *battle;
    let Some(fight) = b.fight.as_mut() else {
        return;
    };
    match b.phase {
        Phase::Playing(n) => {
            if tap.is_some() || key {
                // hurry: straight to the next beat
                b.t = BEAT_SECONDS;
                let _ = n;
            }
        }
        Phase::Choosing => {
            if b.help {
                if tap.is_some() || key {
                    b.help = false;
                    b.dirty = true;
                }
                return;
            }
            let keyed = [
                (KeyCode::Digit1, 0),
                (KeyCode::Digit2, 1),
                (KeyCode::Digit3, 2),
                (KeyCode::Digit4, 3),
                (KeyCode::Digit5, 4),
            ]
            .into_iter()
            .find(|(k, _)| keys.just_pressed(*k))
            .and_then(|(_, i)| b.buttons.get(i).map(|(_, a)| *a));
            let action = keyed.or_else(|| tap.and_then(|p| b.buttons.iter().find(|(h, _)| h.contains(p)).map(|(_, a)| *a)));
            if let Some(p) = tap
                && let Some(&(_, i)) = b.foe_hits.iter().find(|(h, _)| h.contains(p))
            {
                b.target = i;
                b.dirty = true;
                return;
            }
            if let Some(p) = tap
                && p.y > view.top() - 30.0
                && p.x > view.right() - 30.0
            {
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
        story.potions = fight.potions;
        if fight.outcome() == Outcome::Won {
            story.hp = fight.hero().hp.max(1);
            story.flags.insert(fight.id.clone());
            story.gold += fight.reward();
            self.notes.write(ShowNote(format!("+{} gold", fight.reward())));
            self.talk.0.extend(story.won(&fight.id));
        } else {
            // no game over: you wake up at home, rested, and the foe is still there
            story.hp = story.max_hp();
            story.potions = MAX_POTIONS;
            let home = crate::map::get("home");
            self.goto.write(GoTo {
                map: "home".into(),
                feet: Vec2::from_array(home.spawn),
            });
            self.talk.0.extend([
                Step::Say("", "You black out...".into()),
                Step::Say("Bram", "Easy now. Your mother found you and carried you home. Rest, then try again.".into()),
            ]);
        }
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
    let Phase::Playing(n) = b.phase else {
        return;
    };
    b.t += time.delta_secs();
    if b.t < BEAT_SECONDS {
        return;
    }
    b.t = 0.0;
    b.dirty = true;
    b.phase = if n + 1 < fight.beats.len() {
        Phase::Playing(n + 1)
    } else if fight.outcome() == Outcome::Going {
        Phase::Choosing
    } else {
        Phase::Over
    };
}

/// Where each fighter stands (feet), by slot: the hero, then up to three foes.
fn spot(view: &View, i: usize) -> Vec2 {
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

/// Fighters are drawn this many times their map size, so they read on a phone.
const SCALE: f32 = 2.0;

/// How much bigger than the rest a fighter is drawn: the boss stands out.
fn scale(f: &rules::Fighter) -> f32 {
    if f.name == "Rat King" { SCALE * 1.5 } else { SCALE }
}

/// How tall a fighter stands on screen, once scaled (the crown included).
fn height(f: &rules::Fighter) -> f32 {
    scale(f)
        * match f.sprite {
            rules::RAT_SPRITE if f.name == "Rat King" => 22.0,
            rules::RAT_SPRITE => 18.0,
            _ => 30.0,
        }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    mut battle: ResMut<Battle>,
    font: Res<Font>,
    view: Res<View>,
    sheet: Res<HeroSheet>,
    asset_server: Res<AssetServer>,
    root: Single<Entity, With<UiRoot>>,
    old: Query<Entity, With<BattleView>>,
    mut last_view: Local<Option<View>>,
) {
    if *last_view != Some(*view) {
        *last_view = Some(*view);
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

    // the backdrop: a cellar or the training yard
    let cellar = fight.id != "dummy";
    commands.spawn((
        Sprite::from_image(asset_server.load(if cellar { "textures/ui/battle_cellar.png" } else { "textures/ui/battle_yard.png" })),
        Transform::from_xyz(0.0, 0.0, 0.0),
        ChildOf(holder),
    ));

    // fighters
    for (i, f) in fight.fighters.iter().enumerate() {
        if !f.hero && hp(i) <= 0 && !beat.is_some_and(|bt| bt.target == Some(i)) {
            continue;
        }
        let mut feet = spot(&v, i.min(4));
        if beat.is_some_and(|bt| bt.actor == Some(i)) && matches!(b.phase, Phase::Playing(_)) {
            feet.x += if f.hero { 12.0 } else { -12.0 };
        }
        let body = if f.hero {
            commands
                .spawn((
                    Sprite::from_atlas_image(asset_server.load(f.sprite), TextureAtlas { layout: sheet.0.clone(), index: 8 }),
                    Anchor::BOTTOM_CENTER,
                    Transform::from_translation(feet.extend(1.0 + (100.0 - feet.y) / 1000.0)).with_scale(Vec3::splat(scale(f))),
                    ChildOf(holder),
                ))
                .id()
        } else {
            let sprite = Sprite::from_image(asset_server.load(f.sprite)); // foes face left, at the hero
            commands
                .spawn((
                    sprite,
                    Anchor::BOTTOM_CENTER,
                    Transform::from_translation(feet.extend(1.0 + (100.0 - feet.y) / 1000.0)).with_scale(Vec3::splat(scale(f))),
                    ChildOf(holder),
                ))
                .id()
        };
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
        {
            if bt.popup.is_some_and(|(_, heal)| !heal) {
                commands.entity(body).insert(Shake(0.35, feet.x));
            }
            if let Some((n, heal)) = bt.popup {
                let text = if heal { format!("+{n}") } else { format!("{n}") };
                let p = commands
                    .spawn((Float(0.0), Transform::from_translation((feet + Vec2::new(-4.0, height(f) + 4.0)).extend(5.0)), Visibility::default(), ChildOf(holder)))
                    .id();
                font.spawn_shadowed(&mut commands, p, &text, Vec2::ZERO, if heal { ui::GRASS } else { ui::GOLD });
            }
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
                let top = feet.y + tall + 16.0;
                let p = ui::panel(&mut commands, holder, Vec2::new((feet.x - w / 2.0).round(), top), Vec2::new(w, 13.0), 3.0);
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
            b.foe_hits.push((
                Hit { at: Vec2::new(feet.x - 22.0, feet.y + tall + 4.0), size: Vec2::new(44.0, tall + 12.0) },
                i,
            ));
        }
    }

    // the log, top middle
    let log_w = (v.w - 16.0).min(464.0);
    let p = ui::panel(&mut commands, holder, Vec2::new(-(log_w / 2.0).floor(), v.top() - 4.0), Vec2::new(log_w, 26.0), 6.0);
    let text = match (b.phase, beat) {
        (Phase::Over, _) if fight.outcome() == Outcome::Won => format!("Victory! +{} gold. Tap to go on.", fight.reward()),
        (Phase::Over, _) => "You are beaten... Tap to go on.".to_string(),
        (Phase::Choosing, _) if b.help => "Tap anywhere to close.".to_string(),
        (Phase::Choosing, Some(bt)) if bt.text.starts_with("Tip") => bt.text.clone(),
        (Phase::Choosing, _) if fight.foes().count() > 1 => "Your move. Tap a foe to aim at it, then an action.".to_string(),
        (Phase::Choosing, _) => "Your move.".to_string(),
        (_, Some(bt)) => bt.text.clone(),
        _ => String::new(),
    };
    font.spawn(&mut commands, p, &text, Vec2::new(6.0, -4.0), ui::BONE, Some(log_w - 12.0));
    // help button
    let hp_ = ui::panel(&mut commands, holder, Vec2::new(v.right() - 22.0, v.top() - 34.0), Vec2::new(16.0, 15.0), 6.0);
    font.spawn(&mut commands, hp_, "?", Vec2::new(6.0, -4.0), ui::GOLD, None);

    // the hero's card, bottom left
    let h = fight.hero();
    let card_w = 124.0;
    let bottom = v.bottom() + 4.0;
    let card = ui::panel(&mut commands, holder, Vec2::new(v.left() + 4.0, bottom + 58.0), Vec2::new(card_w, 30.0), 6.0);
    font.spawn(&mut commands, card, &format!("{}  {}/{}", h.name, hp(0), h.max_hp), Vec2::new(5.0, -4.0), ui::BONE, None);
    ui::bar(&mut commands, card, Vec2::new(5.0, -14.0), 60.0, hp(0) as f32 / h.max_hp as f32, ui::GRASS);
    for k in 0..rules::MAX_FOCUS {
        let lit = k < h.focus;
        commands.spawn((
            Sprite::from_color(if lit { ui::GOLD } else { ui::SLATE }, Vec2::new(4.0, 4.0)),
            Anchor::TOP_LEFT,
            Transform::from_xyz(5.0 + k as f32 * 6.0, -21.0, 0.5),
            ChildOf(card),
        ));
    }
    font.spawn(&mut commands, card, "Focus", Vec2::new(37.0, -19.0), ui::ASH, None);

    // actions, along the bottom
    if b.phase == Phase::Choosing && !b.help {
        let mut actions = vec![(Action::Attack, "Attack".to_string())];
        let class = fight.class;
        let mut skills: Vec<Skill> = Skill::of(class).to_vec();
        skills.dedup();
        for s in skills {
            actions.push((Action::Skill(s), format!("{} ({})", s.name(), s.cost())));
        }
        actions.push((Action::Guard, "Guard".to_string()));
        actions.push((Action::Potion, format!("Potion x{}", fight.potions)));
        let bw = 76.0;
        let gap = 4.0;
        let total = actions.len() as f32 * (bw + gap) - gap;
        let x0 = (v.left() + 4.0 + card_w + 6.0).max(-(total / 2.0).floor()).min(v.right() - 4.0 - total);
        for (k, (a, label)) in actions.into_iter().enumerate() {
            let hit = Hit { at: Vec2::new(x0 + k as f32 * (bw + gap), bottom + 26.0), size: Vec2::new(bw, 24.0) };
            let color = if fight.can(a) { ui::BONE } else { ui::SLATE };
            ui::button(&mut commands, &font, holder, hit, &label, color);
            b.buttons.push((hit, a));
        }
    }
    if b.help {
        let w = (v.w - 40.0).min(420.0);
        let p = ui::panel(&mut commands, holder, Vec2::new(-(w / 2.0).floor(), 60.0), Vec2::new(w, 118.0), 8.0);
        let class = fight.class;
        let mut lines = vec![
            "Each foe shows its next move above it. Plan for it.".to_string(),
            "Attack and Guard each add a Focus dot. Skills spend dots.".to_string(),
            "Guard halves the hits you take this turn.".to_string(),
            "Hits fill a foe's orange stagger bar. Full, it loses its move.".to_string(),
            format!("Potions heal {}. You carry {} at most.", rules::POTION_HEAL, MAX_POTIONS),
        ];
        let mut skills = Skill::of(class).to_vec();
        skills.dedup();
        lines.extend(skills.iter().map(|s| s.help().to_string()));
        let mut y = -6.0;
        for l in lines {
            for wrapped in font::wrap(&l, w - 12.0) {
                font.spawn(&mut commands, p, &wrapped, Vec2::new(6.0, y), ui::BONE, None);
                y -= font::line();
            }
        }
    }
}

fn shake(time: Res<Time>, mut q: Query<(&mut Shake, &mut Transform)>) {
    for (mut s, mut t) in &mut q {
        s.0 -= time.delta_secs();
        let dx = if s.0 > 0.0 && (s.0 * 30.0) as i32 % 2 == 0 { 2.0 } else { 0.0 };
        t.translation.x = s.1 + dx;
    }
}

fn float(time: Res<Time>, mut q: Query<(&mut Float, &mut Transform)>) {
    for (mut f, mut t) in &mut q {
        let before = (f.0 * 24.0) as i32;
        f.0 += time.delta_secs();
        let after = (f.0 * 24.0).min(14.0) as i32;
        t.translation.y += (after - before.min(14)) as f32;
    }
}
