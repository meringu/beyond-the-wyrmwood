//! Spawns a map: the ground image, every object and person standing on it, its doors and things to look at,
//! the foes the story puts there, and what blocks walking.

use super::{CurrentMap, Exit, MapData, MapEntity, Recast};
use super::TILE;
use crate::nav::NavGrid;
use crate::story::Story;
use crate::z::ZSync;
use bevy::{prelude::*, sprite::Anchor};
use bevy_rapier2d::prelude::*;

/// Someone to talk to.
#[derive(Component)]
pub struct Npc {
    /// Who they are in the story ("pip"; a second spot for the same person is "pip_gate").
    pub name: String,
    /// Their sprite without the direction: "textures/hearthvale/characters/pip".
    pub sprite: String,
    pub feet: Vec2,
    /// Their picture's width: 32 for most, more for the Director. Tapped anywhere on it.
    pub width: f32,
}

impl Npc {
    pub fn who(&self) -> &str {
        self.name.split('_').next().unwrap_or(&self.name)
    }
}

/// A door, ladder or road's end. `rect` is the building to tap, if it has one.
#[derive(Component, Clone)]
pub struct ExitSpot {
    pub exit: Exit,
    pub rect: Option<Rect>,
}

/// Something to look at.
#[derive(Component)]
pub struct ThingSpot {
    pub name: String,
    pub at: Vec2,
    /// The sprite of the object it is about, if it has one: tapping it looks too.
    pub picture: Option<Rect>,
}

/// A foe standing on the map: touching it starts its fight.
#[derive(Component)]
pub struct Foe {
    pub id: String,
    pub feet: Vec2,
    /// Its picture's width: drawn with the feet in the middle, and tapped anywhere on it.
    pub width: f32,
}

/// A foe that walks about its spot: to a point near `home`, a pause, then another.
#[derive(Component)]
pub struct Wander {
    pub home: Vec2,
    pub to: Vec2,
    /// Seconds left to stand still.
    pub wait: f32,
    /// How many points it has walked to (picks the next one).
    pub n: u32,
}

/// How far a foe strays from its spot (tools/art/levels.py keeps this much room round it).
pub const WANDER: f32 = 12.0;
const WANDER_SPEED: f32 = 10.0;

/// The `n`th point a foe from `home` walks to: within WANDER of home, on open ground, else home.
pub fn wander_target(home: Vec2, n: u32, seed: u32, nav: &NavGrid) -> Vec2 {
    let h = (n.wrapping_mul(2_654_435_761) ^ seed.wrapping_mul(40_503)).rotate_left(13);
    let angle = (h % 360) as f32 * std::f32::consts::PI / 180.0;
    let r = WANDER * (0.4 + 0.6 * ((h / 360) % 100) as f32 / 100.0);
    let to = (home + Vec2::new(angle.cos(), angle.sin()) * r).round();
    if nav.walkable(nav.cell_at(to)) { to } else { home }
}

/// Foes walk about their spots while you explore.
pub fn wander(
    time: Res<Time>,
    nav: Res<NavGrid>,
    mut foes: Query<(&mut Foe, &mut Wander, &mut Transform, &Children)>,
    mut bodies: Query<&mut Sprite, With<Body>>,
) {
    let dt = time.delta_secs();
    for (mut foe, mut w, mut tf, children) in &mut foes {
        if w.wait > 0.0 {
            w.wait -= dt;
            continue;
        }
        let d = w.to - foe.feet;
        let step = WANDER_SPEED * dt;
        if d.length() <= step {
            foe.feet = w.to;
            w.n += 1;
            let seed = (w.home.x as u32) * 31 + w.home.y as u32;
            w.to = wander_target(w.home, w.n, seed, &nav);
            w.wait = 0.8 + ((w.n * 7 + seed) % 5) as f32 * 0.5;
        } else {
            foe.feet += d.normalize() * step;
            // foes face left as drawn; walking right, they turn round
            for &c in children {
                if let Ok(mut s) = bodies.get_mut(c) {
                    s.flip_x = d.x > 0.0;
                }
            }
        }
        let at = (foe.feet - Vec2::new(foe.width / 2.0, 0.0)).round();
        tf.translation.x = at.x;
        tf.translation.y = at.y;
    }
}

/// The sprite of a person or foe (a child of their entity).
#[derive(Component)]
pub struct Body;

/// Cast members (people and foes), placed again when the story moves someone.
#[derive(Component)]
pub struct Cast;

/// A twinkle over something a quest sends you to find, so it doesn't pass for scenery: one arm of a star (across
/// or up), and where in the cycle it starts.
#[derive(Component)]
pub struct Glint {
    phase: f32,
    across: bool,
}

/// Twinkle: a dot, a small star, a big star, a small star, a dot, then gone for a moment; every 1.6 s.
pub fn twinkle(time: Res<Time>, mut q: Query<(&Glint, &mut Transform, &mut Visibility)>) {
    for (g, mut tf, mut vis) in &mut q {
        let k = ((time.elapsed_secs() + g.phase) / 0.2) as usize % 8;
        let arm: f32 = [0.0, 1.0, 2.0, 1.0, 0.0, -1.0, -1.0, -1.0][k];
        *vis = if arm >= 0.0 { Visibility::Inherited } else { Visibility::Hidden };
        let len = 2.0 * arm.max(0.0) + 1.0;
        tf.scale = if g.across { Vec3::new(len, 1.0, 1.0) } else { Vec3::new(1.0, len, 1.0) };
    }
}

/// Something that moves while the story says so: its frames, stepped through at `FRAME_SECONDS` each.
#[derive(Component)]
pub struct Turning {
    pub what: String,
    pub frames: Vec<Handle<Image>>,
    pub shown: usize,
}

const FRAME_SECONDS: f32 = 0.12;

/// A ripple on a flowing river: a short light streak running down the channel, in whole pixels.
#[derive(Component)]
pub struct Ripple {
    x: f32,
    y: f32,
    speed: f32,
}

/// The frame each moving thing shows: stepping round while `Story::animated`, else frame 0 (standing still).
pub fn turn(time: Res<Time>, story: Res<Story>, current: Res<CurrentMap>, mut q: Query<(&mut Turning, &mut Sprite)>) {
    for (mut t, mut sprite) in &mut q {
        let k = if story.animated(&current.name, &t.what) {
            (time.elapsed_secs() / FRAME_SECONDS) as usize % t.frames.len()
        } else {
            0
        };
        if k != t.shown {
            t.shown = k;
            sprite.image = t.frames[k].clone();
        }
    }
}

/// Ripples run downstream (south) while the river flows, and are gone while it lies still.
pub fn flow(
    time: Res<Time>,
    story: Res<Story>,
    current: Res<CurrentMap>,
    mut q: Query<(&mut Ripple, &mut Transform, &mut Visibility)>,
) {
    let flowing = story.flowing(&current.name);
    let Some(stream) = super::get(&current.name).stream.as_ref() else {
        return;
    };
    for (mut r, mut tf, mut vis) in &mut q {
        if !flowing {
            *vis = Visibility::Hidden;
            continue;
        }
        r.y -= r.speed * time.delta_secs();
        if r.y < 0.0 {
            r.y += current.size.y;
        }
        let y = r.y.round();
        let hidden = stream.skip.iter().any(|[a, b]| y >= a - 2.0 && y <= b + 1.0);
        *vis = if hidden { Visibility::Hidden } else { Visibility::Inherited };
        tf.translation.x = r.x;
        tf.translation.y = y;
    }
}

const FEET_RADIUS: f32 = 5.0;
/// The z of a dark map's dark sheet: above anything standing (`z::depth` is about 10), below the interface (500).
pub const DARK_Z: f32 = 20.0;

/// Mark everything a map blocks on the walking grid; returns the solid rectangles (centre, half size).
pub fn block(map: &MapData, nav: &mut NavGrid, present: &dyn Fn(&str) -> bool) -> Vec<(Vec2, Vec2)> {
    let mut solid = vec![];
    for o in &map.objects {
        if let Some([x0, y0, x1, y1]) = o.foot {
            solid.push((
                Vec2::new(x0 + x1, y0 + y1) / 2.0,
                Vec2::new(x1 - x0, y1 - y0) / 2.0,
            ));
        }
    }
    // water, walls and fences: one rectangle per run of blocked cells in a row
    for (row, cells) in map.blocked.iter().enumerate() {
        let y = (row as f32 + 0.5) * TILE;
        let mut start = None;
        for (i, c) in cells.chars().chain(['.']).enumerate() {
            match (c == '#', start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    let half = (i - s) as f32 * TILE / 2.0;
                    solid.push((
                        Vec2::new(s as f32 * TILE + half, y),
                        Vec2::new(half, TILE / 2.0),
                    ));
                    start = None;
                }
                _ => {}
            }
        }
    }
    for p in map.people.iter().filter(|p| present(&p.name)) {
        nav.block_rect(Vec2::new(p.x, p.y + 4.0), Vec2::splat(FEET_RADIUS));
    }
    for (centre, half) in &solid {
        nav.block_rect(*centre, *half);
    }
    solid
}

/// Roads whose way in is the picture of an object with another name (a door in a cliff or a wall).
/// The same road has another picture at its other end (a hatch above, a ladder below), so each lists both.
fn door_picture(door: &str) -> &'static [&'static str] {
    match door {
        "grey_door" => &["iron_door"],
        "ring_door" => &["sealed_door"],
        "under_hatch" => &["hatch", "ladder"],
        "vats_ladder" => &["vats_hatch", "ladder"],
        "row_nine" => &["shutter"],
        "archive_lift" => &["lift", "lift_down"],
        "surface_lift" => &["lift_up", "hull_hatch"],
        "spire_gate" => &["spire_door"],
        // the burnt town's roads: tapping the fire across one says why it is shut
        "west" => &["fire_west"],
        "east_road" => &["fire_east"],
        "north" => &["fire_north"],
        _ => &[],
    }
}

/// The roads whose way in has another picture (`door_picture`).
const PICTURED: [&str; 8] = ["grey_door", "ring_door", "under_hatch", "vats_ladder", "row_nine", "archive_lift", "surface_lift", "spire_gate"];

/// The road a thing to look at is the way into, if it is one.
pub(crate) fn door_of(thing: &str) -> Option<&'static str> {
    PICTURED.into_iter().find(|door| door_picture(door).contains(&thing))
}

/// The picture of a thing to look at, where it goes by another name. Henry 2026-12-16: the ring's window is the dome
/// seen through the glass, so only a spot 16 px wide in the middle of 800 px of window took a tap.
fn is_picture_of(object: &str, thing: &str) -> bool {
    object == match thing {
        "teepee" => return matches!(object, "teepee_red" | "scrap_teepee"),
        "ruin_home" => "cottage_blue",
        "ruin_pips_house" => "cottage_red",
        "window" => "dome_view",
        "sacks" => return matches!(object, "sacks" | "sacks_flat"),
        "cow_1" | "cow_2" | "cow_3" => "cow",
        "fire" => "oil_drum_fire",
        "hay" => "hay_crate",
        "console_1" | "console_2" | "console_3" => "console",
        "plate_1" | "plate_2" | "plate_3" => "floor_plate",
        _ => thing,
    }
}

/// Objects that hang in the air: drawn above everything standing, whatever their base. (The smoke over the burnt roofs
/// too: its base is up at the roof, so someone walking behind the house was drawn in front of it, Henry 2026-12-17.)
const FLYING: [&str; 2] = ["purge_drone", "smoke"];

fn standing(commands: &mut Commands, asset_server: &AssetServer, sprite: &str, at: Vec2) -> Entity {
    lifted(commands, asset_server, sprite, at, 0.0)
}

/// `standing`, drawn as if its base were `lift` lower on the screen (negative: nearer, so in front).
fn lifted(commands: &mut Commands, asset_server: &AssetServer, sprite: &str, at: Vec2, lift: f32) -> Entity {
    commands
        .spawn((
            MapEntity,
            Transform::from_translation(at.extend(0.0)),
            Visibility::default(),
        ))
        .with_children(|parent| {
            parent.spawn((
                Sprite::from_image(asset_server.load(sprite.to_string())),
                Anchor::BOTTOM_LEFT,
                ZSync(lift),
                Body,
            ));
        })
        .id()
}

pub fn spawn(
    commands: &mut Commands,
    asset_server: &AssetServer,
    nav: &mut NavGrid,
    name: &str,
    map: &'static MapData,
    story: &Story,
) {
    commands.spawn((
        MapEntity,
        Sprite::from_image(asset_server.load(&map.ground)),
        Anchor::BOTTOM_LEFT,
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    if let Some(dark) = &map.dark {
        // over everything standing on the map (their z is about 10), under the interface
        commands.spawn((
            MapEntity,
            Sprite::from_image(asset_server.load(dark)),
            Anchor::BOTTOM_LEFT,
            Transform::from_xyz(0.0, 0.0, DARK_Z),
        ));
    }
    for o in &map.objects {
        // flying things are drawn over everyone, wherever they walk (Henry 2026-12-16: the hero was drawn on top of
        // the purge drone): their base is taken to be far below the map
        let lift = if FLYING.contains(&o.name.as_str()) { -2000.0 } else { 0.0 };
        lifted(commands, asset_server, &o.sprite, Vec2::new(o.x, o.y), lift);
    }
    for a in &map.animations {
        let frames: Vec<Handle<Image>> = a.frames.iter().map(|f| asset_server.load(f)).collect();
        commands.spawn((
            MapEntity,
            Sprite::from_image(frames[0].clone()),
            Anchor::BOTTOM_LEFT,
            // just in front of the object it lies over
            Transform::from_xyz(a.x, a.y, crate::z::depth(a.base) + 0.0005),
            Turning { what: a.name.clone(), frames, shown: 0 },
        ));
    }
    if let Some(stream) = &map.stream {
        // ripples spread down the channel, each at its own pace (fixed, so every visit looks the same)
        let n = (map.height / 24.0) as usize;
        for i in 0..n {
            let h = (i as u32).wrapping_mul(2_654_435_761);
            let x = (stream.x[0] + (h % 1000) as f32 / 1000.0 * (stream.x[1] - stream.x[0] - 4.0)).round();
            let y = i as f32 * map.height / n as f32 + (h >> 10) as f32 % 12.0;
            let len = 2.0 + (h >> 4) as f32 % 3.0;
            commands.spawn((
                MapEntity,
                Sprite::from_color(Color::srgb_u8(0xb8, 0xec, 0xf2), Vec2::new(1.0, len)),
                Anchor::BOTTOM_LEFT,
                Transform::from_xyz(x, y.round(), 0.5),
                Visibility::Hidden,
                Ripple { x, y, speed: 14.0 + (h >> 7) as f32 % 10.0 },
            ));
        }
    }
    for e in &map.exits {
        // in town, tapping the building goes in by its door
        // (the Iron Door's road is the cliff door's own picture)
        let named = |n: &str| map.objects.iter().chain(&map.flat).find(|o| o.name == n);
        let rect = named(&e.door)
            .or_else(|| door_picture(&e.door).iter().find_map(|n| named(n)))
            .map(|o| Rect::new(o.x, o.y, o.x + o.w, o.y + o.h));
        commands.spawn((
            MapEntity,
            Transform::from_xyz(e.x, e.y, 0.0),
            ExitSpot {
                exit: e.clone(),
                rect,
            },
        ));
    }
    for (name, at, picture) in things(map) {
        commands.spawn((MapEntity, ThingSpot { name, at, picture }));
    }
    let present = |who: &str| story.present(name, who);
    for (centre, half) in block(map, nav, &present) {
        commands.spawn((
            MapEntity,
            Transform::from_translation(centre.extend(0.0)),
            RigidBody::Fixed,
            Collider::cuboid(half.x, half.y),
        ));
    }
    cast(commands, asset_server, name, map, story);
}

/// Everything to look at on a map: its name, its spot and its picture. A thing drawn more than once (the ring's five
/// planters, a row of trees) can be looked at at every copy, from the same side (Henry 2026-12-16: only one of each took
/// a tap).
fn things(map: &MapData) -> Vec<(String, Vec2, Option<Rect>)> {
    let mut out: Vec<(String, Vec2, Option<Rect>)> = map
        .things
        .iter()
        .map(|t| {
            let at = Vec2::new(t.x, t.y);
            (t.name.clone(), at, picture_rect(map, &t.name, at))
        })
        .collect();
    let own = out.clone();
    for o in map.objects.iter().chain(&map.flat) {
        let r = Rect::new(o.x, o.y, o.x + o.w, o.y + o.h);
        if own.iter().any(|(_, _, p)| *p == Some(r)) {
            continue;
        }
        let like = own.iter().filter(|(n, _, p)| p.is_some() && is_picture_of(&o.name, n));
        let nearest = like.min_by(|a, b| a.1.distance(r.center()).total_cmp(&b.1.distance(r.center())));
        if let Some((name, at, Some(p))) = nearest {
            out.push((name.clone(), *at - p.min + r.min, Some(r)));
        }
    }
    out
}

/// The sprite rectangle of the object a thing to look at is about: the nearest one of its picture.
pub(crate) fn picture_rect(map: &MapData, name: &str, at: Vec2) -> Option<Rect> {
    map.objects
        .iter()
        .chain(&map.flat)
        .filter(|o| is_picture_of(&o.name, name))
        .map(|o| Rect::new(o.x, o.y, o.x + o.w, o.y + o.h))
        .filter(|r| edge_distance(r, at) <= 48.0)
        .min_by(|a, b| edge_distance(a, at).total_cmp(&edge_distance(b, at)))
}

/// How far a point is from a rectangle (0 inside it). A tall sprite's spot is at its foot, far from its middle: the
/// Iron Door's spot is 56 px below its middle, so by the middle its picture wasn't tappable (Henry 2026-12-16).
fn edge_distance(r: &Rect, p: Vec2) -> f32 {
    let nearest = p.clamp(r.min, r.max);
    nearest.distance(p)
}

/// The people and foes the story has on this map right now.
fn cast(commands: &mut Commands, asset_server: &AssetServer, name: &str, map: &MapData, story: &Story) {
    for p in map.people.iter().filter(|p| story.present(name, &p.name)) {
        // the feet are in the middle of the picture's bottom row, however wide it is
        let id = standing(commands, asset_server, &p.sprite, Vec2::new(p.x - p.w / 2.0, p.y));
        let base = body_sprite(&p.sprite);
        commands
            .entity(id)
            .insert((
                Cast,
                Npc {
                    name: p.name.clone(),
                    sprite: base.to_string(),
                    feet: Vec2::new(p.x, p.y),
                    width: p.w,
                },
            ))
            .with_children(|parent| {
                parent.spawn((
                    Transform::from_xyz(p.w / 2.0, 4.0, 0.0),
                    RigidBody::Fixed,
                    Collider::ball(FEET_RADIUS),
                ));
            });
        if story.wanted(&p.name) {
            // a star over it: two one-pixel arms, stretched by `twinkle`
            let phase = p.x * 0.013;
            for (across, z) in [(true, 0.0), (false, 0.1)] {
                commands.spawn((
                    Glint { phase, across },
                    Sprite::from_color(if across { crate::ui::GOLD } else { Color::WHITE }, Vec2::ONE),
                    Transform::from_xyz(p.w / 2.0 + 0.5, 19.5, 0.0),
                    ZSync(5.0 + z),
                    ChildOf(id),
                ));
            }
        }
    }
    for f in story.foes(name) {
        let id = standing(commands, asset_server, f.sprite, f.feet - Vec2::new(f.width / 2.0, 0.0));
        if f.id == "rat_king" {
            // the same crown it wears in the fight, so the boss can be told apart before you walk into it
            for (x, y, w, h) in [(6.0, 16.0, 9.0, 2.0), (6.0, 18.0, 1.0, 2.0), (10.0, 18.0, 1.0, 3.0), (14.0, 18.0, 1.0, 2.0)] {
                commands.spawn((
                    Sprite::from_color(crate::ui::GOLD, Vec2::new(w, h)),
                    Anchor::BOTTOM_LEFT,
                    Transform::from_xyz(x, y, 0.0),
                    ZSync(-0.5),
                    ChildOf(id),
                ));
            }
        }
        if f.id == "scarecrow" {
            // Whiskers, stuck on its hat
            commands.spawn((
                Sprite::from_image(asset_server.load("textures/fields/whiskers.png")),
                Anchor::BOTTOM_LEFT,
                Transform::from_xyz(0.0, 25.0, 0.0),
                ZSync(-1.0),
                ChildOf(id),
            ));
        }
        commands.entity(id).insert((
            Cast,
            Foe {
                id: f.id.to_string(),
                feet: f.feet,
                width: f.width,
            },
        ));
        if f.wanders {
            commands.entity(id).insert(Wander {
                home: f.feet,
                to: f.feet,
                wait: (f.feet.x as u32 % 7) as f32 * 0.3,
                n: 0,
            });
        }
    }
}

/// Place the cast again after the story moved someone (a person blocks a different cell now).
pub fn recast(
    mut requests: MessageReader<Recast>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    current: Res<CurrentMap>,
    story: Res<Story>,
    mut nav: ResMut<NavGrid>,
    cast_q: Query<Entity, With<Cast>>,
) {
    if requests.read().count() == 0 {
        return;
    }
    for e in &cast_q {
        commands.entity(e).despawn();
    }
    let map = super::get(&current.name);
    *nav = NavGrid::for_size(Vec2::new(map.width, map.height));
    let present = |who: &str| story.present(&current.name, who);
    block(map, &mut nav, &present);
    cast(&mut commands, &asset_server, &current.name, map, &story);
}

/// The directions a person can be drawn facing (`<name>_<direction>.png`).
pub const DIRECTIONS: [&str; 8] = ["south", "south-west", "west", "north-west", "north", "north-east", "east", "south-east"];

/// A person's sprite for `Npc::sprite`: without the direction if they are drawn facing several ways
/// ("textures/hearthvale/characters/pip" for "pip_west.png"), else the one sprite as it is. Henry 2026-12-15: talking
/// to the beaten golem made it vanish: "drone_wreck.png" was taken for a "drone" facing "wreck", turned to
/// "drone_south.png", which doesn't exist (the Boar Chief's remains and the feast's table and spit the same).
pub fn body_sprite(sprite: &str) -> String {
    match sprite.strip_suffix(".png").and_then(|s| s.rsplit_once('_')) {
        Some((base, dir)) if DIRECTIONS.contains(&dir) => base.to_string(),
        _ => sprite.to_string(),
    }
}

/// Turn a person to look at a point: their sprite for that direction, if they have sprites by direction.
pub fn face_towards(npc: &Npc, at: Vec2) -> Option<String> {
    if npc.sprite.ends_with(".png") {
        return None; // one sprite (a cat, a bush)
    }
    let d = at - npc.feet;
    let angle = d.y.atan2(d.x).to_degrees();
    let dir = match angle {
        a if (-22.5..22.5).contains(&a) => "east",
        a if (22.5..67.5).contains(&a) => "north-east",
        a if (67.5..112.5).contains(&a) => "north",
        a if (112.5..157.5).contains(&a) => "north-west",
        a if (-67.5..-22.5).contains(&a) => "south-east",
        a if (-112.5..-67.5).contains(&a) => "south",
        a if (-157.5..-112.5).contains(&a) => "south-west",
        _ => "west",
    };
    Some(format!("{}_{dir}.png", npc.sprite))
}

#[cfg(test)]
mod tests {
    /// Henry 2026-12-16: tapping the grey door in the cliff did nothing, because its spot is at its foot, too far from
    /// the picture's middle for the picture to count. Everything looked at that is drawn as an object of its own name
    /// within reach of its spot is tappable on that object.
    #[test]
    fn a_tall_thing_is_tapped_on_its_picture() {
        let map = crate::map::get("irondoor");
        let t = map.things.iter().find(|t| t.name == "iron_door").unwrap();
        let at = Vec2::new(t.x, t.y);
        let rect = picture_rect(map, "iron_door", at).expect("the door's picture is not tappable").union_point(at);
        let o = map.objects.iter().find(|o| o.name == "iron_door").unwrap();
        assert!(rect.contains(Vec2::new(o.x + o.w / 2.0, o.y + o.h / 2.0)));
        // and the ground between the picture and the spot, where the road's own spot also is
        assert!(rect.contains(Vec2::new(t.x, t.y + 18.0)), "a tap just above the spot is not on the door");
    }

    use super::*;

    /// A wandering foe stays within its patch and on open ground: it never walks onto a road's edge, a fence or
    /// a tree, nor out of reach of where the map put it.
    #[test]
    fn wandering_foes_keep_to_their_patch() {
        for name in super::super::MAP_NAMES {
            let map = super::super::get(name);
            let mut nav = NavGrid::for_size(Vec2::new(map.width, map.height));
            // the people there at the start (a beaten boss's remains stand on its spot only once it's beaten)
            let story = crate::story::Story::default();
            // (someone who talks before they fight stands where the foe will)
            let foe_to_be = |n: &str| map.people.iter().any(|p| p.name == n && map.foes.iter().any(|f| (f.x, f.y) == (p.x, p.y)));
            block(map, &mut nav, &|n| story.present(name, n) && !foe_to_be(n));
            for f in &map.foes {
                let home = Vec2::new(f.x, f.y);
                assert!(nav.walkable(nav.cell_at(home)), "{name}: {} stands on a blocked cell", f.name);
                for n in 0..200 {
                    let to = wander_target(home, n, (home.x as u32) * 31 + home.y as u32, &nav);
                    assert!(to.distance(home) <= WANDER + 0.8, "{name}: {} wanders to {to}", f.name);
                    assert!(nav.walkable(nav.cell_at(to)), "{name}: {} wanders onto a blocked cell", f.name);
                }
            }
        }
    }
}

