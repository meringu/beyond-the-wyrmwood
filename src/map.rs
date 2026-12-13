mod data;
mod objects;

pub use data::{HEARTHVALE, MapData};

use crate::nav::{CELL, NavGrid};
use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

/// The town's size; `the_map_file_matches` keeps it in step with assets/maps/hearthvale.json.
pub const MAP_WIDTH: f32 = 768.0;
pub const MAP_HEIGHT: f32 = 480.0;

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
        .add_systems(Startup, (objects::setup, edges).before(MapBuilt));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_map_file_matches() {
        let map = &*HEARTHVALE;
        assert_eq!((map.width, map.height), (MAP_WIDTH, MAP_HEIGHT));
        assert_eq!(map.blocked.len() as f32, MAP_HEIGHT / CELL);
        assert!(
            map.blocked
                .iter()
                .all(|r| r.len() as f32 == MAP_WIDTH / CELL)
        );
    }

    #[test]
    fn every_sprite_the_map_names_exists() {
        let map = &*HEARTHVALE;
        let sprites = map.objects.iter().map(|o| &o.sprite);
        for path in sprites
            .chain(map.people.iter().map(|p| &p.sprite))
            .chain([&map.ground])
        {
            assert!(std::path::Path::new("assets").join(path).exists(), "{path}");
        }
    }

    #[test]
    fn the_hero_starts_on_open_ground() {
        let mut nav = NavGrid::new((MAP_WIDTH / CELL) as i32, (MAP_HEIGHT / CELL) as i32);
        objects::block(&HEARTHVALE, &mut nav);
        let spawn = Vec2::from_array(HEARTHVALE.spawn);
        assert!(nav.walkable(nav.cell_at(spawn - Vec2::Y * 5.5)));
    }
}
