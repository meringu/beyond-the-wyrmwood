//! Pip walks behind you once Pip has joined: along the trail your feet leave, a step behind, turning the way
//! Pip walks.

use crate::map::CurrentMap;
use crate::player::{FEET, Player};
use crate::story::Story;
use crate::z::ZSync;
use bevy::{prelude::*, sprite::Anchor};
use std::collections::VecDeque;

/// How far behind your feet Pip walks, along the way you went.
const GAP: f32 = 18.0;
/// How far to the side Pip stands on arriving somewhere.
const SIDE: f32 = 14.0;
const SPRITES: &str = "textures/hearthvale/characters/pip";
/// A walk sheet (`<name>_walk.png`): one row per direction in `WALK_ROWS` order, `WALK_FRAMES` 32 px frames a row
/// (tools/art/walks.py). The still sprites are `<name>_<direction>.png`.
const WALK_ROWS: [&str; 8] = ["south", "south-west", "west", "north-west", "north", "north-east", "east", "south-east"];
const WALK_FRAMES: usize = 6;
/// Seconds a walk frame shows.
const FRAME: f32 = 0.1;
/// How near Pip stops to someone's feet: no closer, so Pip never stands over them.
const KEEP_OFF: f32 = 14.0;

#[derive(Component)]
pub struct Follower {
    /// Where your feet have been, oldest first.
    trail: VecDeque<Vec2>,
    pub feet: Vec2,
    dir: &'static str,
    /// The direction the sprite shows.
    shown: &'static str,
    map: String,
    walked: f32,
}

pub struct FollowPlugin;

impl Plugin for FollowPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, follow.after(crate::player::Walked));
    }
}

/// The 8-way direction of a step, as the character sprites name them.
pub fn direction(d: Vec2) -> &'static str {
    let angle = d.y.atan2(d.x).to_degrees();
    match angle {
        a if (-22.5..22.5).contains(&a) => "east",
        a if (22.5..67.5).contains(&a) => "north-east",
        a if (67.5..112.5).contains(&a) => "north",
        a if (112.5..157.5).contains(&a) => "north-west",
        a if (-67.5..-22.5).contains(&a) => "south-east",
        a if (-112.5..-67.5).contains(&a) => "south",
        a if (-157.5..-112.5).contains(&a) => "south-west",
        _ => "west",
    }
}

/// The point `gap` pixels back along a trail from its newest end (or its oldest point, if it's shorter).
pub fn behind(trail: &VecDeque<Vec2>, gap: f32) -> Option<Vec2> {
    let mut left = gap;
    let mut it = trail.iter().rev();
    let mut at = *it.next()?;
    for &p in it {
        let d = at.distance(p);
        if d >= left {
            return Some(at.lerp(p, left / d));
        }
        left -= d;
        at = p;
    }
    Some(at)
}

#[allow(clippy::too_many_arguments)]
fn follow(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    story: Res<Story>,
    current: Res<CurrentMap>,
    player: Single<&Transform, With<Player>>,
    people: Query<&crate::map::Npc>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut walk_layout: Local<Option<Handle<TextureAtlasLayout>>>,
    mut pips: Query<(Entity, &mut Follower, &mut Transform, &mut Sprite), Without<Player>>,
) {
    let me = player.translation.truncate() + FEET;
    let joined = story.has("pip_joined");
    // beside you, on the side towards the nearer edge of the map (where you most likely came from), so Pip
    // never stands over you
    let beside = me + Vec2::new(if me.x < current.size.x / 2.0 { -SIDE } else { SIDE }, 1.0);
    let Ok((e, mut f, mut tf, mut sprite)) = pips.single_mut() else {
        if joined {
            let feet = beside;
            commands.spawn((
                Follower { trail: VecDeque::from([feet, me]), feet, dir: "east", shown: "east", map: current.name.clone(), walked: 0.0 },
                Sprite::from_image(asset_server.load(format!("{SPRITES}_east.png"))),
                Anchor::BOTTOM_CENTER,
                Transform::from_translation(feet.extend(0.0)),
                ZSync::default(),
            ));
        }
        return;
    };
    if !joined {
        commands.entity(e).despawn();
        return;
    }
    if f.map != current.name {
        // through a door: Pip comes through right behind you
        f.map = current.name.clone();
        f.trail = VecDeque::from([beside, me]);
        f.feet = beside;
    }
    if f.trail.back().is_none_or(|b| b.distance(me) > 1.0) {
        f.trail.push_back(me);
    }
    while f.trail.len() > 200 {
        f.trail.pop_front();
    }
    // a step behind you, or further back if that's where someone stands
    let feet: Vec<Vec2> = people.iter().map(|n| n.feet).collect();
    let to = clear_of(&f.trail, &feet).unwrap_or(f.feet);
    let step = to - f.feet;
    let was_walking = f.walked > 0.0;
    if step.length() > 0.3 {
        f.dir = direction(step);
        f.walked += time.delta_secs();
    } else {
        f.walked = 0.0;
    }
    f.feet = to;
    let at = f.feet.round();
    tf.translation.x = at.x;
    tf.translation.y = at.y;
    let (dir, walked) = (f.dir, f.walked);
    show(SPRITES, dir, walked, was_walking, &mut f.shown, &mut sprite, &asset_server, &mut layouts, &mut walk_layout);
}

/// Draws an 8-direction character: walking, the walk sheet's frame for the way it goes (`walked` seconds in);
/// standing, the still sprite. `shown` is the still direction on screen ("" while walking).
#[allow(clippy::too_many_arguments)]
pub fn show(
    name: &str,
    dir: &'static str,
    walked: f32,
    was_walking: bool,
    shown: &mut &'static str,
    sprite: &mut Sprite,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    walk_layout: &mut Option<Handle<TextureAtlasLayout>>,
) {
    if walked > 0.0 {
        let layout = walk_layout
            .get_or_insert_with(|| {
                layouts.add(TextureAtlasLayout::from_grid(UVec2::splat(32), WALK_FRAMES as u32, WALK_ROWS.len() as u32, None, None))
            })
            .clone();
        let row = WALK_ROWS.iter().position(|d| *d == dir).unwrap_or(0);
        let index = row * WALK_FRAMES + (walked / FRAME) as usize % WALK_FRAMES;
        if !was_walking || sprite.texture_atlas.is_none() {
            sprite.image = asset_server.load(format!("{name}_walk.png"));
        }
        sprite.texture_atlas = Some(TextureAtlas { layout, index });
        *shown = "";
    } else if *shown != dir {
        *shown = dir;
        sprite.texture_atlas = None;
        sprite.image = asset_server.load(format!("{name}_{dir}.png"));
    }
}

/// Where Pip goes: a step behind you along your trail, or further back while that spot is on someone's feet.
pub fn clear_of(trail: &VecDeque<Vec2>, people: &[Vec2]) -> Option<Vec2> {
    let free = |p: Vec2| people.iter().all(|q| q.distance(p) >= KEEP_OFF);
    (0..8).filter_map(|k| behind(trail, GAP + k as f32 * 6.0)).find(|&p| free(p)).or_else(|| behind(trail, GAP))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pip_keeps_a_step_behind_along_the_way_you_went() {
        // you walked east, then turned north: Pip is on the corner's east leg, not cutting across
        let trail = VecDeque::from([Vec2::new(0.0, 0.0), Vec2::new(10.0, 0.0), Vec2::new(10.0, 10.0)]);
        assert!(behind(&trail, 18.0).unwrap().distance(Vec2::new(2.0, 0.0)) < 1e-4);
        assert_eq!(behind(&trail, 50.0), Some(Vec2::ZERO));
        assert_eq!(direction(Vec2::new(0.0, -1.0)), "south");
    }

    #[test]
    fn pip_never_stops_on_someone() {
        // you walked east past the vet, close by: Pip drops back rather than stand on the vet's feet
        let trail: VecDeque<Vec2> = (0..=40).map(|x| Vec2::new(x as f32 * 2.0, 0.0)).collect();
        let vet = Vec2::new(62.0, 4.0);
        let at = clear_of(&trail, &[vet]).unwrap();
        assert!(at.distance(vet) >= KEEP_OFF, "Pip at {at} on the vet at {vet}");
        assert_eq!(clear_of(&trail, &[]), behind(&trail, GAP));
    }

    #[test]
    fn the_walk_sheets_have_every_direction() {
        // tools/art/walks.py packs them; a missing row would show someone walking the wrong way
        for who in ["pip", "hero"] {
            let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/textures/hearthvale/characters/");
            let png = std::fs::read(format!("{dir}{who}_walk.png")).unwrap();
            let size = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
            assert_eq!((size(16), size(20)), (32 * WALK_FRAMES as u32, 32 * WALK_ROWS.len() as u32), "{who}");
            for d in WALK_ROWS {
                assert!(std::path::Path::new(&format!("{dir}{who}_{d}.png")).exists(), "no standing sprite {who}_{d}");
            }
        }
    }
}
