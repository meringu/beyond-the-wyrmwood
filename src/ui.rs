//! The interface, drawn in virtual pixels on top of the world: panels, buttons, the objective line and short
//! notes. Everything hangs off one entity that follows the camera, laid out from the visible area's edges.

use crate::font::{self, Font};
use crate::keys::Using;
use crate::player::PointerInput;
use crate::screen::GameCamera;
use crate::story::Story;
use bevy::{camera::ScalingMode, prelude::*, sprite::Anchor};

const fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::srgb_u8(r, g, b)
}
pub const INK: Color = rgb(0x14, 0x10, 0x1a);
pub const SLATE: Color = rgb(0x4a, 0x44, 0x58);
pub const STONE: Color = rgb(0x7a, 0x74, 0x88);
pub const ASH: Color = rgb(0xb3, 0xad, 0xb8);
pub const BONE: Color = rgb(0xf2, 0xed, 0xe4);
pub const GOLD: Color = rgb(0xf7, 0xd6, 0x5a);
pub const AMBER: Color = rgb(0xf3, 0x9a, 0x4a);
pub const FLAME: Color = rgb(0xe0, 0x57, 0x3d);
pub const GRASS: Color = rgb(0x86, 0xb4, 0x43);
pub const SKY: Color = rgb(0x3f, 0x7f, 0xc4);
pub const ICE: Color = rgb(0x6c, 0xc0, 0xe5);

/// Room the page's full-screen button takes in the top-right corner (44 CSS px, about 30 virtual px on a phone).
pub const FULLSCREEN_BUTTON: f32 = 34.0;

/// The visible area in virtual pixels.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
pub struct View {
    pub w: f32,
    pub h: f32,
}

impl View {
    pub fn left(&self) -> f32 {
        -(self.w / 2.0).floor()
    }
    pub fn top(&self) -> f32 {
        (self.h / 2.0).floor()
    }
    pub fn bottom(&self) -> f32 {
        self.top() - self.h.floor()
    }
    pub fn right(&self) -> f32 {
        self.left() + self.w.floor()
    }
}

/// The interface's root, a child of the camera: (0, 0) is the middle of the screen, y up.
#[derive(Component)]
pub struct UiRoot;

/// The objective line and purse, rebuilt when they change.
#[derive(Component)]
struct Hud;

/// A short note at the top of the screen ("+30 gold").
#[derive(Component)]
struct Note {
    left: f32,
    slot: f32,
    rise: f32,
}

/// How far below the top of the screen the objective line and purse reach, so notes sit under them.
#[derive(Resource)]
struct HudDepth(f32);

#[derive(Message)]
pub struct ShowNote(pub String);

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(View { w: 480.0, h: 270.0 })
            .insert_resource(HudDepth(18.0))
            .add_message::<ShowNote>()
            .add_systems(PostUpdate, view.after(crate::screen::FitCamera))
            .add_systems(Update, (hud, notes).chain());
    }
}

fn view(projection: Single<&Projection, With<GameCamera>>, mut view: ResMut<View>) {
    if let Projection::Orthographic(o) = *projection
        && let ScalingMode::Fixed { width, height } = o.scaling_mode
    {
        let v = View {
            w: width,
            h: height,
        };
        if *view != v {
            *view = v;
        }
    }
}

/// Spawn a panel (a bone border round an ink fill) under `parent`, top-left at `at`.
pub fn panel(commands: &mut Commands, parent: Entity, at: Vec2, size: Vec2, z: f32) -> Entity {
    panel_edged(commands, parent, at, size, z, BONE)
}

/// A panel with its own edge colour (dim for a button that can't be used).
pub fn panel_edged(commands: &mut Commands, parent: Entity, at: Vec2, size: Vec2, z: f32, edge: Color) -> Entity {
    let p = commands
        .spawn((
            Transform::from_translation(at.round().extend(z)),
            Visibility::default(),
            ChildOf(parent),
        ))
        .id();
    commands.spawn((
        Sprite::from_color(edge, size.round()),
        Anchor::TOP_LEFT,
        Transform::default(),
        ChildOf(p),
    ));
    commands.spawn((
        Sprite::from_color(INK, size.round() - 2.0),
        Anchor::TOP_LEFT,
        Transform::from_xyz(1.0, -1.0, 0.05),
        ChildOf(p),
    ));
    p
}

/// A filled bar (health, stagger) of `width` pixels, `fill` of it lit.
pub fn bar(commands: &mut Commands, parent: Entity, at: Vec2, width: f32, fill: f32, color: Color) {
    commands.spawn((
        Sprite::from_color(INK, Vec2::new(width + 2.0, 4.0)),
        Anchor::TOP_LEFT,
        Transform::from_translation(at.round().extend(0.3)),
        ChildOf(parent),
    ));
    commands.spawn((
        Sprite::from_color(SLATE, Vec2::new(width, 2.0)),
        Anchor::TOP_LEFT,
        Transform::from_translation((at.round() + Vec2::new(1.0, -1.0)).extend(0.35)),
        ChildOf(parent),
    ));
    let lit = (width * fill.clamp(0.0, 1.0)).round();
    if lit > 0.0 {
        commands.spawn((
            Sprite::from_color(color, Vec2::new(lit, 2.0)),
            Anchor::TOP_LEFT,
            Transform::from_translation((at.round() + Vec2::new(1.0, -1.0)).extend(0.4)),
            ChildOf(parent),
        ));
    }
}

/// Where the pointer went down this frame, in the interface's space.
pub fn tapped(input: &PointerInput, camera: &Camera, view: &View) -> Option<Vec2> {
    let (point, just) = input.held()?;
    if !just {
        return None;
    }
    to_view(point, camera, view)
}

/// Where the mouse is, in the interface's space, while a mouse is what is being used.
pub fn hovered(input: &PointerInput, using: Using, camera: &Camera, view: &View) -> Option<Vec2> {
    if using != Using::Mouse {
        return None;
    }
    to_view(input.over()?, camera, view)
}

/// A point of the window (logical pixels) in the interface's space.
fn to_view(point: Vec2, camera: &Camera, view: &View) -> Option<Vec2> {
    let rect = camera.logical_viewport_rect()?;
    let frac = (point - rect.min) / rect.size();
    Some(Vec2::new(
        view.left() + frac.x * view.w,
        view.top() - frac.y * view.h,
    ))
}

/// A tappable area of the interface.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub at: Vec2,
    pub size: Vec2,
}

impl Hit {
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.at.x && p.x <= self.at.x + self.size.x && p.y <= self.at.y && p.y >= self.at.y - self.size.y
    }
}

/// A button: a panel with a label, centred.
pub fn button(
    commands: &mut Commands,
    font: &Font,
    parent: Entity,
    hit: Hit,
    label: &str,
    color: Color,
) -> Entity {
    // above whatever the parent holds at z 0 (a backdrop), and dim-edged when the label is
    let edge = if color == BONE { BONE } else { SLATE };
    let p = panel_edged(commands, parent, hit.at, hit.size, 2.0, edge);
    let tw = font::width(label);
    let at = Vec2::new(
        ((hit.size.x - tw) / 2.0).floor(),
        -((hit.size.y - 7.0) / 2.0).floor(),
    );
    font.spawn(commands, p, label, at, color, None);
    p
}

/// The keyboard's cursor, and what the mouse is over: a gold frame round what the action key or a click picks.
pub fn cursor(commands: &mut Commands, parent: Entity, hit: Hit, z: f32) {
    const THICK: f32 = 2.0;
    let (at, size) = (hit.at.round() + Vec2::new(-THICK, THICK), hit.size.round() + 2.0 * THICK);
    for (offset, strip) in [
        (Vec2::ZERO, Vec2::new(size.x, THICK)),
        (Vec2::new(0.0, THICK - size.y), Vec2::new(size.x, THICK)),
        (Vec2::ZERO, Vec2::new(THICK, size.y)),
        (Vec2::new(size.x - THICK, 0.0), Vec2::new(THICK, size.y)),
    ] {
        commands.spawn((
            Sprite::from_color(GOLD, strip),
            Anchor::TOP_LEFT,
            Transform::from_translation((at + offset).extend(z)),
            ChildOf(parent),
        ));
    }
}

/// What the objective line shows; it's redrawn when this changes.
type HudKey = (String, i32, i32, i32, View, bool);

#[allow(clippy::too_many_arguments)]
fn hud(
    mut commands: Commands,
    font: Res<Font>,
    story: Res<Story>,
    view: Res<View>,
    root: Single<Entity, With<UiRoot>>,
    old: Query<Entity, With<Hud>>,
    mode: Res<State<crate::Mode>>,
    mut last: Local<Option<HudKey>>,
    mut depth: ResMut<HudDepth>,
) {
    let exploring = *mode.get() == crate::Mode::Explore;
    let key = (
        story.objective.clone(),
        story.gold,
        story.hp,
        story.max_hp(),
        *view,
        exploring,
    );
    if last.as_ref() == Some(&key) {
        return;
    }
    *last = Some(key);
    for e in &old {
        commands.entity(e).despawn();
    }
    if !exploring {
        depth.0 = 18.0;
        return;
    }
    let hud = commands
        .spawn((
            Hud,
            Transform::default(),
            Visibility::default(),
            ChildOf(*root),
        ))
        .id();
    // a dim strip behind each line, so the text reads over trees and roofs
    let backed = |commands: &mut Commands, text: &str, x: f32, y: f32, color: Color| {
        commands.spawn((
            Sprite::from_color(INK.with_alpha(0.7), Vec2::new(font::width(text) + 8.0, 14.0)),
            Anchor::TOP_LEFT,
            Transform::from_xyz(x - 4.0, y + 2.0, -0.1),
            ChildOf(hud),
        ));
        font.spawn_shadowed(commands, hud, text, Vec2::new(x, y), color);
    };
    let objective = (!story.objective.is_empty()).then(|| format!("> {}", story.objective));
    let purse = story
        .named()
        .then(|| format!("{}/{} HP   {} gold", story.hp, story.max_hp(), story.gold));
    let (lines, d) = hud_lines(objective.as_deref(), purse.as_deref(), &view);
    for (text, at, color) in lines {
        backed(&mut commands, &text, at.x, at.y, color);
    }
    depth.0 = d;
}

/// Where the objective and purse go (each line's top-left), and how far down from the top they reach.
fn hud_lines(objective: Option<&str>, purse: Option<&str>, view: &View) -> (Vec<(String, Vec2, Color)>, f32) {
    let left = view.left() + 5.0;
    // the top row stops short of the page's full-screen button (index.html) in the top-right corner
    let room = view.w - 10.0 - FULLSCREEN_BUTTON;
    let width = |t: Option<&str>| t.map_or(0.0, font::width);
    let mut lines = Vec::new();
    let mut y = view.top() - 4.0;
    if width(objective) + 16.0 + width(purse) <= room {
        // side by side: the objective on the left, the purse on the right
        if let Some(o) = objective {
            lines.push((o.to_string(), Vec2::new(left, y), GOLD));
        }
        if let Some(p) = purse {
            lines.push((p.to_string(), Vec2::new(left + room - font::width(p), y), BONE));
        }
        y -= 14.0;
    } else {
        // a narrow screen (a phone held upright): the objective wraps, the purse goes under it
        if let Some(o) = objective {
            for line in font::wrap(o, room - 8.0) {
                lines.push((line, Vec2::new(left, y), GOLD));
                y -= 14.0;
            }
        }
        if let Some(p) = purse {
            lines.push((p.to_string(), Vec2::new(left, y), BONE));
            y -= 14.0;
        }
    }
    (lines, view.top() - y)
}

#[allow(clippy::too_many_arguments)]
fn notes(
    mut commands: Commands,
    mut show: MessageReader<ShowNote>,
    mut waiting: Local<std::collections::VecDeque<String>>,
    time: Res<Time>,
    font: Res<Font>,
    view: Res<View>,
    depth: Res<HudDepth>,
    root: Single<Entity, With<UiRoot>>,
    mut q: Query<(Entity, &mut Note, &mut Transform)>,
) {
    // each note keeps its slot under the HUD, which can grow when a new goal wraps onto more lines
    let top = view.top() - depth.0;
    let mut showing = 0;
    for (e, mut note, mut t) in &mut q {
        note.left -= time.delta_secs();
        if note.left <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        showing += 1;
        if note.left < 0.4 {
            note.rise += 1.0;
        }
        t.translation.y = top - note.slot * 18.0 + note.rise;
    }
    // notes queue up: one is shown at a time, the next when it
    // has gone, each a little shorter when several are waiting
    waiting.extend(show.read().map(|ShowNote(text)| text.clone()));
    if showing == 0
        && let Some(text) = waiting.pop_front()
    {
        let w = font::width(&text) + 12.0;
        let p = panel(&mut commands, *root, Vec2::new(-(w / 2.0).floor(), top), Vec2::new(w, 15.0), 5.0);
        let left = if waiting.is_empty() { 2.2 } else { 1.4 };
        commands.entity(p).insert(Note { left, slot: 0.0, rise: 0.0 });
        font.spawn(&mut commands, p, &text, Vec2::new(6.0, -4.0), GOLD, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A note starts below every HUD line's strip (each strip runs from 2 px above its text to 12 px below), held either way
    /// up, however long the goal.
    #[test]
    fn notes_sit_below_the_hud() {
        let goals = [
            "",
            "Beat the training dummy",
            "Ask Farmer Dunn about Bess (by the paddock)",
            "Bring Mum ten boar rumps from Boarback Woods, then come home the long way round the river",
        ];
        for view in [
            View { w: 240.0, h: 520.0 },
            View { w: 520.0, h: 240.0 },
            View { w: 480.0, h: 270.0 },
        ] {
            for goal in goals {
                for purse in [None, Some("28/28 HP   1075 gold")] {
                    let objective = (!goal.is_empty()).then(|| format!("> {goal}"));
                    let (lines, depth) = hud_lines(objective.as_deref(), purse, &view);
                    let note_top = view.top() - depth;
                    for (text, at, _) in &lines {
                        assert!(
                            note_top <= at.y - 12.0,
                            "{text:?} in {view:?}: note at {note_top}, line at {}",
                            at.y
                        );
                        assert!(
                            at.x + font::width(text) <= view.right(),
                            "{text:?} runs off a {view:?} screen"
                        );
                    }
                }
            }
        }
    }
}
