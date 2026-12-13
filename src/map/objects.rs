//! Spawns a map: the ground image, every object and person standing on it, and what blocks walking.

use super::{HEARTHVALE, MapData};
use crate::door::Door;
use crate::nav::{CELL, NavGrid};
use crate::z::ZSync;
use bevy::{prelude::*, sprite::Anchor};
use bevy_rapier2d::prelude::*;

/// A townsperson standing about. Talking comes next.
#[derive(Component)]
pub struct Npc;

const FEET_RADIUS: f32 = 5.0;

/// Mark everything a map blocks on the walking grid; returns the solid rectangles (centre, half size).
pub fn block(map: &MapData, nav: &mut NavGrid) -> Vec<(Vec2, Vec2)> {
    let mut solid = vec![];
    for o in &map.objects {
        if let Some([x0, y0, x1, y1]) = o.foot {
            solid.push((
                Vec2::new(x0 + x1, y0 + y1) / 2.0,
                Vec2::new(x1 - x0, y1 - y0) / 2.0,
            ));
        }
    }
    // water: one rectangle per run of blocked cells in a row
    for (row, cells) in map.blocked.iter().enumerate() {
        let y = (row as f32 + 0.5) * CELL;
        let mut start = None;
        for (i, c) in cells.chars().chain(['.']).enumerate() {
            match (c == '#', start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    let half = (i - s) as f32 * CELL / 2.0;
                    solid.push((
                        Vec2::new(s as f32 * CELL + half, y),
                        Vec2::new(half, CELL / 2.0),
                    ));
                    start = None;
                }
                _ => {}
            }
        }
    }
    for p in &map.people {
        nav.block_rect(Vec2::new(p.x, p.y + 4.0), Vec2::splat(FEET_RADIUS));
    }
    for (centre, half) in &solid {
        nav.block_rect(*centre, *half);
    }
    solid
}

pub fn setup(mut commands: Commands, asset_server: Res<AssetServer>, mut nav: ResMut<NavGrid>) {
    let map = &*HEARTHVALE;
    commands.spawn((
        Sprite::from_image(asset_server.load(&map.ground)),
        Anchor::BOTTOM_LEFT,
        Transform::default(),
    ));

    let standing = |commands: &mut Commands, sprite: &str, at: Vec2| {
        commands
            .spawn((
                Transform::from_translation(at.extend(0.0)),
                Visibility::default(),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Sprite::from_image(asset_server.load(sprite.to_string())),
                    Anchor::BOTTOM_LEFT,
                    ZSync::default(),
                ));
            })
            .id()
    };

    let mut door_count = 0;
    for o in &map.objects {
        standing(&mut commands, &o.sprite, Vec2::new(o.x, o.y));
        for &[x, y] in &o.doors {
            commands.spawn((
                Transform::from_xyz(x, y, 0.0),
                Collider::cuboid(8.0, 6.0),
                Sensor,
                Door(door_count),
            ));
            door_count += 1;
        }
    }

    for p in &map.people {
        // character sprites are 32 px wide with the feet in the middle of the bottom row
        let id = standing(&mut commands, &p.sprite, Vec2::new(p.x - 16.0, p.y));
        commands.entity(id).insert(Npc).with_children(|parent| {
            parent.spawn((
                Transform::from_xyz(16.0, 4.0, 0.0),
                RigidBody::Fixed,
                Collider::ball(FEET_RADIUS),
            ));
        });
    }

    for (centre, half) in block(map, &mut nav) {
        commands.spawn((
            Transform::from_translation(centre.extend(0.0)),
            RigidBody::Fixed,
            Collider::cuboid(half.x, half.y),
        ));
    }
}
