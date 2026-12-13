mod objects;
mod tiles;

use crate::nav::{CELL, NavGrid};
use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

const SPRITE_SIZE: f32 = 32.0;
pub const MAP_WIDTH: f32 = 32.0 * SPRITE_SIZE;
pub const MAP_HEIGHT: f32 = 32.0 * SPRITE_SIZE;

/// Runs at startup once the map and its walking grid exist.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct MapBuilt;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(NavGrid::new(
            (MAP_WIDTH / CELL) as i32,
            (MAP_HEIGHT / CELL) as i32,
        ))
        .configure_sets(Startup, MapBuilt)
        .add_systems(
            Startup,
            (objects::setup, tiles::setup, edges).before(MapBuilt),
        );
    }
}

/// Walls just outside the map so the hero can't walk off it.
fn edges(mut commands: Commands) {
    let (w, h, t) = (MAP_WIDTH / 2.0, MAP_HEIGHT / 2.0, 8.0);
    for (x, y, hx, hy) in [
        (w, -t, w, t),
        (w, MAP_HEIGHT + t, w, t),
        (-t, h, t, h),
        (MAP_WIDTH + t, h, t, h),
    ] {
        commands.spawn((
            Transform::from_xyz(x, y, 0.0),
            RigidBody::Fixed,
            Collider::cuboid(hx, hy),
        ));
    }
}
