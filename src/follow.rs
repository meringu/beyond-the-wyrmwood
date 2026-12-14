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
    let to = behind(&f.trail, GAP).unwrap_or(f.feet);
    let step = to - f.feet;
    if step.length() > 0.3 {
        f.dir = direction(step);
        f.walked += time.delta_secs();
    } else {
        f.walked = 0.0;
    }
    f.feet = to;
    // a pixel's bob as Pip walks
    let bob = if f.walked > 0.0 && (f.walked / 0.15) as i32 % 2 == 1 { 1.0 } else { 0.0 };
    let at = (f.feet + Vec2::new(0.0, bob)).round();
    tf.translation.x = at.x;
    tf.translation.y = at.y;
    if f.shown != f.dir {
        f.shown = f.dir;
        sprite.image = asset_server.load(format!("{SPRITES}_{}.png", f.dir));
    }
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
}
