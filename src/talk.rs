//! Conversations: a box at the bottom of the screen that types out each line, a name tab for who's speaking,
//! and buttons for choices. A tap finishes the line being typed, then moves on.

use crate::Mode;
use crate::battle::StartFight;
use crate::font::{self, Font, Glyph};
use crate::map::{PlaceHero, Recast};
use crate::player::PointerInput;
use crate::save::SaveNow;
use crate::screen::GameCamera;
use crate::story::{Step, Story};
use crate::ui::{self, Hit, ShowNote, UiRoot, View};
use bevy::prelude::*;
use std::collections::VecDeque;

pub const BOX_WIDTH: f32 = 464.0;
/// The text's width in the full-size box (story lines are checked to fit it in three lines).
pub const TEXT_WIDTH: f32 = BOX_WIDTH - 16.0;
pub const CHOICE_WIDTH: f32 = 220.0;
const BOX_HEIGHT: f32 = 44.0;
const CHARS_PER_SECOND: f32 = 70.0;

/// Steps waiting to be said: push some to start a conversation.
#[derive(Resource, Default)]
pub struct StartTalk(pub Vec<Step>);

#[derive(Resource, Default)]
pub struct Talk {
    queue: VecDeque<Step>,
    shown: Option<Shown>,
    fight: Option<&'static str>,
    /// The ending the talk leads to, once it is over.
    ending: Option<&'static str>,
    /// The cut-in behind the box now ("" for none).
    flash: &'static str,
}

enum Shown {
    Line { who: &'static str, text: String, glyphs: usize, typed: f32 },
    Choice { options: Vec<(String, Vec<Step>)>, hits: Vec<Hit> },
}

/// The box and everything in it.
#[derive(Component)]
struct TalkBox;

/// A full-screen picture behind the box (a flash of the hero's birth in the corridor).
#[derive(Component)]
struct TalkFlash;

/// The size cut-ins are drawn at (tools/art/corridor.py).
const FLASH_SIZE: Vec2 = Vec2::new(480.0, 270.0);

/// The glyphs being typed out.
#[derive(Component)]
struct Typing;

/// The "more" marker, blinking once a line is out.
#[derive(Component)]
struct More;

/// What the talk shows now, for the playthrough test.
#[cfg(test)]
pub enum Showing {
    Line { who: &'static str, text: String, typed: bool },
    Choice(Vec<String>),
}

#[cfg(test)]
impl Talk {
    pub fn showing(&self) -> Option<Showing> {
        Some(match self.shown.as_ref()? {
            Shown::Line { who, text, glyphs, typed } => Showing::Line { who, text: text.clone(), typed: *typed as usize >= *glyphs },
            Shown::Choice { options, .. } => Showing::Choice(options.iter().map(|(l, _)| l.clone()).collect()),
        })
    }

    /// The middle of the nth answer's button.
    pub fn choice_at(&self, i: usize) -> Vec2 {
        match &self.shown {
            Some(Shown::Choice { hits, .. }) => hits[i].at + Vec2::new(hits[i].size.x, -hits[i].size.y) / 2.0,
            _ => Vec2::ZERO,
        }
    }
}

impl Talk {
    /// Whether choices are on screen.
    pub fn choosing(&self) -> bool {
        matches!(self.shown, Some(Shown::Choice { .. }))
    }
}

pub struct TalkPlugin;

impl Plugin for TalkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Talk>()
            .init_resource::<StartTalk>()
            .add_systems(Update, start)
            .add_systems(Update, relayout.before(input))
            .add_systems(Update, (input, typing).chain().run_if(in_state(Mode::Talk)));
    }
}

fn start(
    mut pending: ResMut<StartTalk>,
    mut talk: ResMut<Talk>,
    mut story: ResMut<Story>,
    state: Res<State<Mode>>,
    mut mode: ResMut<NextState<Mode>>,
    mut ctx: Ctx,
) {
    if pending.0.is_empty() || *state.get() == Mode::Talk {
        return;
    }
    talk.queue = std::mem::take(&mut pending.0).into();
    mode.set(Mode::Talk);
    advance(&mut talk, &mut story, &mut mode, &mut ctx);
}

/// What applying a step may touch.
#[derive(bevy::ecs::system::SystemParam)]
struct Ctx<'w, 's> {
    commands: Commands<'w, 's>,
    font: Res<'w, Font>,
    view: Res<'w, View>,
    root: Single<'w, 's, Entity, With<UiRoot>>,
    old: Query<'w, 's, Entity, With<TalkBox>>,
    flashes: Query<'w, 's, Entity, With<TalkFlash>>,
    assets: Res<'w, AssetServer>,
    notes: MessageWriter<'w, ShowNote>,
    recast: MessageWriter<'w, Recast>,
    place: MessageWriter<'w, PlaceHero>,
    fight: MessageWriter<'w, StartFight>,
    save: MessageWriter<'w, SaveNow>,
    ending: ResMut<'w, crate::credits::Ending>,
}

/// Apply steps until one needs the player (a line or a choice), then show it. With nothing left, the talk ends.
fn advance(talk: &mut Talk, story: &mut Story, mode: &mut NextState<Mode>, ctx: &mut Ctx) {
    for e in &ctx.old {
        ctx.commands.entity(e).despawn();
    }
    talk.shown = None;
    while let Some(step) = talk.queue.pop_front() {
        match step {
            Step::Say(who, text) => {
                let text = story.fill(&text);
                let glyphs = show_line(ctx, who, &text);
                talk.shown = Some(Shown::Line { who, text, glyphs, typed: 0.0 });
                return;
            }
            Step::Choose(options) => {
                let hits = show_choice(ctx, &options);
                talk.shown = Some(Shown::Choice { options, hits });
                return;
            }
            step => {
                let done = story.apply(step);
                if let Some(note) = done.note {
                    ctx.notes.write(ShowNote(note));
                }
                if let Some(id) = done.fight {
                    talk.queue.clear();
                    talk.fight = Some(id);
                }
                if let Some(id) = done.ending {
                    talk.queue.clear();
                    talk.ending = Some(id);
                }
                if done.recast {
                    ctx.recast.write(Recast);
                }
                if let Some(feet) = done.place {
                    ctx.place.write(PlaceHero(feet));
                }
                if let Some(picture) = done.flash {
                    talk.flash = picture;
                    show_flash(ctx, picture);
                }
                for s in done.then.into_iter().rev() {
                    talk.queue.push_front(s);
                }
            }
        }
    }
    // the talk is over
    if !talk.flash.is_empty() {
        talk.flash = "";
        show_flash(ctx, "");
    }
    ctx.save.write(SaveNow);
    if let Some(id) = talk.fight.take() {
        ctx.fight.write(StartFight(id.to_string()));
    } else if let Some(id) = talk.ending.take() {
        ctx.ending.0 = id;
        mode.set(Mode::Credits);
    } else {
        mode.set(Mode::Explore);
    }
}

/// Put a cut-in behind the box, covering the whole screen however the phone is held, or take it away ("").
fn show_flash(ctx: &mut Ctx, picture: &str) {
    for e in &ctx.flashes {
        ctx.commands.entity(e).despawn();
    }
    if picture.is_empty() {
        return;
    }
    let view = *ctx.view;
    let size = FLASH_SIZE * (view.w / FLASH_SIZE.x).max(view.h / FLASH_SIZE.y);
    ctx.commands.spawn((
        TalkFlash,
        Sprite { image: ctx.assets.load(picture.to_string()), custom_size: Some(size), ..default() },
        Transform::from_xyz(0.0, 0.0, -1.0),
        ChildOf(*ctx.root),
    ));
}

/// The box's width on this screen: full size, or the screen's width less a margin when held upright.
fn box_width(view: &View) -> f32 {
    BOX_WIDTH.min((view.w - 12.0).floor())
}

fn show_line(ctx: &mut Ctx, who: &str, text: &str) -> usize {
    let view = *ctx.view;
    let width = box_width(&view);
    let lines = font::wrap(text, width - 16.0).len().max(3) as f32;
    // three lines fit the usual box; a narrow screen wraps to more, and the box grows to hold them
    let height = BOX_HEIGHT + (lines - 3.0) * font::line();
    let left = -(width / 2.0).floor();
    let top = view.bottom() + 6.0 + height;
    let holder = ctx
        .commands
        .spawn((TalkBox, Transform::default(), Visibility::default(), ChildOf(*ctx.root)))
        .id();
    let p = ui::panel(&mut ctx.commands, holder, Vec2::new(left, top), Vec2::new(width, height), 0.0);
    if !who.is_empty() {
        let w = font::width(who) + 12.0;
        let tab = ui::panel(&mut ctx.commands, holder, Vec2::new(left + 6.0, top + 14.0), Vec2::new(w, 15.0), 0.5);
        ctx.font.spawn(&mut ctx.commands, tab, who, Vec2::new(6.0, -4.0), ui::GOLD, None);
    }
    let text_holder = ctx
        .commands
        .spawn((Typing, Transform::from_xyz(0.0, 0.0, 0.5), Visibility::default(), ChildOf(p)))
        .id();
    let n = ctx
        .font
        .spawn(&mut ctx.commands, text_holder, text, Vec2::new(8.0, -6.0), ui::BONE, Some(width - 16.0));
    ctx.commands.spawn((
        More,
        Sprite::from_color(ui::GOLD, Vec2::new(5.0, 3.0)),
        bevy::sprite::Anchor::TOP_LEFT,
        Transform::from_xyz(width - 12.0, -height + 7.0, 0.6),
        Visibility::Hidden,
        ChildOf(p),
    ));
    n
}

fn show_choice(ctx: &mut Ctx, options: &[(String, Vec<Step>)]) -> Vec<Hit> {
    let view = *ctx.view;
    let holder = ctx
        .commands
        .spawn((TalkBox, Transform::default(), Visibility::default(), ChildOf(*ctx.root)))
        .id();
    // stacked from the bottom of the screen, big enough for a thumb
    let h = 22.0;
    let right = (box_width(&view) / 2.0).floor();
    let mut hits = vec![];
    let n = options.len() as f32;
    for (i, (label, _)) in options.iter().enumerate() {
        let top = view.bottom() + 6.0 + (n - i as f32) * (h + 4.0) - 4.0;
        let hit = Hit {
            at: Vec2::new(right - CHOICE_WIDTH, top),
            size: Vec2::new(CHOICE_WIDTH, h),
        };
        ui::button(&mut ctx.commands, &ctx.font, holder, hit, label, ui::BONE);
        hits.push(hit);
    }
    hits
}

fn input(
    pointer: PointerInput,
    camera: Single<&Camera, With<GameCamera>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut talk: ResMut<Talk>,
    mut story: ResMut<Story>,
    mut mode: ResMut<NextState<Mode>>,
    mut ctx: Ctx,
) {
    let tap = ui::tapped(&pointer, &camera, &ctx.view);
    let digits = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4];
    let key = keys.any_just_pressed([KeyCode::Space, KeyCode::Enter, KeyCode::KeyE]);
    if tap.is_none() && !key && !keys.any_just_pressed(digits) {
        return;
    }
    let talk = &mut *talk;
    match &mut talk.shown {
        Some(Shown::Line { glyphs, typed, .. }) => {
            if !key && tap.is_none() {
                return;
            }
            if (*typed as usize) < *glyphs {
                *typed = *glyphs as f32;
                return;
            }
        }
        Some(Shown::Choice { options, hits }) => {
            let Some(i) = tap.and_then(|p| hits.iter().position(|h| h.contains(p))).or_else(|| {
                // number keys pick on a keyboard
                digits.iter().position(|d| keys.just_pressed(*d)).filter(|&i| i < options.len())
            }) else {
                return;
            };
            let (_, then) = options.swap_remove(i);
            for s in then.into_iter().rev() {
                talk.queue.push_front(s);
            }
        }
        None => {}
    }
    advance(talk, &mut story, &mut mode, &mut ctx);
}

/// The phone turned (or the window changed size): lay the box out again for the new screen, keeping the line as far
/// as it has been typed (the smoke test caught a box laid out sideways, cut off once the phone was upright).
fn relayout(mut seen: Local<Option<View>>, mut talk: ResMut<Talk>, mut ctx: Ctx) {
    let view = *ctx.view;
    let turned = seen.is_some_and(|v| v != view);
    *seen = Some(view);
    if turned && !talk.flash.is_empty() {
        show_flash(&mut ctx, talk.flash);
    }
    if !turned || talk.shown.is_none() {
        return;
    }
    for e in &ctx.old {
        ctx.commands.entity(e).despawn();
    }
    match &mut talk.shown {
        Some(Shown::Line { who, text, glyphs, .. }) => *glyphs = show_line(&mut ctx, who, text),
        Some(Shown::Choice { options, hits }) => *hits = show_choice(&mut ctx, options),
        None => {}
    }
}

fn typing(
    time: Res<Time>,
    mut talk: ResMut<Talk>,
    holders: Query<&Children, With<Typing>>,
    mut glyphs: Query<(&Glyph, &mut Visibility), Without<More>>,
    mut more: Query<&mut Visibility, With<More>>,
) {
    let Some(Shown::Line { glyphs: total, typed, .. }) = &mut talk.shown else {
        return;
    };
    *typed = (*typed + time.delta_secs() * CHARS_PER_SECOND).min(*total as f32);
    let shown = *typed as usize;
    for children in &holders {
        for &c in children {
            if let Ok((g, mut v)) = glyphs.get_mut(c) {
                let want = if g.0 < shown { Visibility::Inherited } else { Visibility::Hidden };
                if *v != want {
                    *v = want;
                }
            }
        }
    }
    let blink = shown >= *total && (time.elapsed_secs() * 2.0) as i32 % 2 == 0;
    for mut v in &mut more {
        let want = if blink { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
}
