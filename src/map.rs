//! Maps: the town and the rooms behind its doors. One is loaded at a time; going through a door swaps it.

mod data;
pub(crate) mod objects;

pub use data::{Exit, MAP_NAMES, MAPS, MapData, Thing, get};
pub use objects::{Body, DIRECTIONS, ExitSpot, Foe, Npc, ThingSpot, WANDER, block, body_sprite, face_towards};

use crate::nav::NavGrid;

/// Maps are laid out in tiles of this many pixels (the `blocked` rows have one character per tile).
pub const TILE: f32 = 16.0;
use crate::player::{self, Player};
use crate::save::SaveNow;
use crate::story::Story;
use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

/// The map being played and its size in pixels.
#[derive(Resource, Debug, Clone)]
pub struct CurrentMap {
    pub name: String,
    pub size: Vec2,
}

/// Everything that belongs to the loaded map, removed when it changes.
#[derive(Component)]
pub struct MapEntity;

/// Go to a map, with the hero's feet at `feet`.
#[derive(Message, Clone)]
pub struct GoTo {
    pub map: String,
    pub feet: Vec2,
}

/// Put the hero's feet on a spot of the loaded map (the story hides them behind something).
#[derive(Message, Clone)]
pub struct PlaceHero(pub Vec2);

/// Ask for the loaded map's people and foes to be placed again (the story moved someone).
#[derive(Message)]
pub struct Recast;

/// Runs at startup once the map and its walking grid exist.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct MapBuilt;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(NavGrid::new(1, 1))
            .insert_resource(CurrentMap {
                name: String::new(),
                size: Vec2::ONE,
            })
            .add_message::<GoTo>()
            .add_message::<Recast>()
            .add_message::<PlaceHero>()
            .configure_sets(Startup, MapBuilt)
            .add_systems(Startup, first_map.before(MapBuilt))
            .add_systems(Update, (go_to, objects::recast).chain())
            .add_systems(Update, place_hero)
            .add_systems(Update, objects::wander.run_if(in_state(crate::Mode::Explore)))
            .add_systems(Update, (objects::twinkle, objects::turn, objects::flow));
    }
}

fn first_map(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut nav: ResMut<NavGrid>,
    mut current: ResMut<CurrentMap>,
    story: Res<Story>,
) {
    load(&mut commands, &asset_server, &mut nav, &mut current, &story.map, &story);
}

fn load(
    commands: &mut Commands,
    asset_server: &AssetServer,
    nav: &mut NavGrid,
    current: &mut CurrentMap,
    name: &str,
    story: &Story,
) {
    let map = get(name);
    *current = CurrentMap {
        name: if MAPS.contains_key(name) { name } else { "hearthvale" }.to_string(),
        size: Vec2::new(map.width, map.height),
    };
    *nav = NavGrid::for_size(Vec2::new(map.width, map.height));
    objects::spawn(commands, asset_server, nav, &current.name, map, story);
    edges(commands, current.size);
}

#[allow(clippy::too_many_arguments)]
fn go_to(
    mut requests: MessageReader<GoTo>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut nav: ResMut<NavGrid>,
    mut current: ResMut<CurrentMap>,
    mut story: ResMut<Story>,
    old: Query<Entity, With<MapEntity>>,
    player: Single<(&mut Transform, &mut player::Route, &mut Velocity), With<Player>>,
    mut save: MessageWriter<SaveNow>,
) {
    let Some(GoTo { map, feet }) = requests.read().last().cloned() else {
        return;
    };
    for e in &old {
        commands.entity(e).despawn();
    }
    story.map = map.clone();
    load(&mut commands, &asset_server, &mut nav, &mut current, &map, &story);
    let (mut transform, mut route, mut velocity) = player.into_inner();
    transform.translation = (feet - player::FEET).extend(transform.translation.z);
    *route = player::Route::default();
    velocity.linear = Vec2::ZERO;
    story.position = (feet - player::FEET).to_array();
    save.write(SaveNow);
}

fn place_hero(
    mut requests: MessageReader<PlaceHero>,
    player: Single<(&mut Transform, &mut player::Route, &mut Velocity), With<Player>>,
) {
    let Some(PlaceHero(feet)) = requests.read().last().cloned() else {
        return;
    };
    let (mut transform, mut route, mut velocity) = player.into_inner();
    transform.translation = (feet - player::FEET).extend(transform.translation.z);
    *route = player::Route::default();
    velocity.linear = Vec2::ZERO;
}

/// Walls just outside the map so the hero can't walk off it.
fn edges(commands: &mut Commands, size: Vec2) {
    let (w, h, t) = (size.x / 2.0, size.y / 2.0, 8.0);
    for (x, y, hx, hy) in [
        (w, -t, w, t),
        (w, size.y + t, w, t),
        (-t, h, t, h),
        (size.x + t, h, t, h),
    ] {
        commands.spawn((
            MapEntity,
            Transform::from_xyz(x, y, 0.0),
            RigidBody::Fixed,
            Collider::cuboid(hx, hy),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(map: &MapData) -> NavGrid {
        let mut nav = NavGrid::for_size(Vec2::new(map.width, map.height));
        // (the rocks over the mine's shaft are dug away before anybody can come up it)
        objects::block(map, &mut nav, &|who| who != "rockfall");
        nav
    }

    #[test]
    fn every_map_file_matches_its_size() {
        for name in MAP_NAMES {
            let map = get(name);
            assert_eq!(map.blocked.len() as f32, map.height / TILE, "{name}");
            assert!(
                map.blocked
                    .iter()
                    .all(|r| r.len() as f32 == map.width / TILE),
                "{name}"
            );
        }
    }

    #[test]
    fn every_sprite_a_map_names_exists() {
        for name in MAP_NAMES {
            let map = get(name);
            let sprites = map.objects.iter().map(|o| &o.sprite);
            for path in sprites
                .chain(map.people.iter().map(|p| &p.sprite))
                .chain([&map.ground])
                .chain(map.dark.as_ref())
            {
                assert!(
                    std::path::Path::new("assets").join(path).exists(),
                    "{name}: {path}"
                );
            }
        }
    }

    /// Henry 2026-12-15: the mine's lanterns lit only the ground (the rails), never who stood by them. Underground
    /// maps are dark, with a dark sheet drawn over everyone (map::objects::DARK_Z) and lit by lanterns.
    /// tools/art/maps.py checks the sheet is clear round each flame and that each lantern stands on floor.
    #[test]
    fn dark_maps_are_lit_by_their_lanterns_and_light_whoever_is_there() {
        for name in ["mine", "mine_deep"] {
            assert!(get(name).dark.is_some(), "{name} is underground, so dark");
        }
        for name in MAP_NAMES {
            let map = get(name);
            let Some(dark) = &map.dark else { continue };
            assert!(std::path::Path::new("assets").join(dark).exists(), "{name}");
            assert!(map.objects.iter().any(|o| o.name == "lantern" || o.name == "iron_door" || o.name == "vat" || o.name == "log_shelf"), "{name}: dark with no light");
        }
    }

    /// A spot to look at on top of a door would take the tap meant for the door (the deep mine's ladder did: you
    /// read about its rungs instead of climbing it).
    #[test]
    fn no_look_spot_sits_on_a_door() {
        for name in MAP_NAMES {
            let map = get(name);
            for t in &map.things {
                for e in &map.exits {
                    let d = Vec2::new(t.x, t.y).distance(Vec2::new(e.x, e.y));
                    assert!(d > 16.0, "{name}: {} is on the door {}", t.name, e.door);
                }
            }
        }
    }

    /// Henry 2026-12-15: reloading in the mine put him back in town. A game saved anywhere on any map (where you
    /// arrive through each door, the map's spawn, even standing on a door) loads back onto that map, on free
    /// ground, off every door, so it neither bounces through one nor sticks in a wall.
    #[test]
    fn a_game_saved_on_any_map_loads_back_there() {
        use crate::save::SaveData;
        for name in MAP_NAMES {
            let map = get(name);
            let nav = grid(map);
            let arrivals = MAP_NAMES
                .iter()
                .flat_map(|m| get(m).exits.iter())
                .filter(|e| e.to == *name)
                .filter_map(|e| e.arrive.map(Vec2::from_array));
            let doors = map.exits.iter().map(|e| Vec2::new(e.x, e.y));
            for feet in arrivals.chain(doors).chain([Vec2::from_array(map.spawn)]) {
                let mut data = SaveData::default();
                data.story.map = name.to_string();
                data.story.position = (feet - crate::player::FEET).to_array();
                data.story.flags.insert("pip_joined".into());
                let loaded = SaveData::from_json(&data.to_json()).expect("loads");
                assert_eq!(loaded.story.map, *name);
                let at = crate::player::restore_feet(loaded.story.position, &loaded.story.map, &nav);
                assert!(nav.walkable(nav.cell_at(at)), "{name}: saved at {feet}, loads into a wall at {at}");
                for e in &map.exits {
                    let d = Vec2::new(e.x, e.y).distance(at);
                    assert!(d > crate::interact::EXIT_RADIUS, "{name}: saved at {feet}, loads on the door {}", e.door);
                }
            }
        }
    }

    /// Henry 2026-12-17: the fires across the burnt town's roads could be walked over. Nobody walks on the road under one,
    /// and the spot that says why the road is shut is before the fire, close enough to see it.
    #[test]
    fn nobody_walks_through_the_fires_on_the_roads() {
        let map = get("burning");
        let nav = grid(map);
        for (fire, door) in [("fire_west", "west"), ("fire_east", "east_road"), ("fire_north", "north")] {
            let o = map.objects.iter().find(|o| o.name == fire).expect(fire);
            let road = get("hearthvale").exits.iter().find(|e| e.door == door).unwrap();
            let here = map.exits.iter().find(|e| e.door == door).unwrap();
            let (from, to) = (Vec2::new(here.x, here.y), Vec2::new(road.x, road.y));
            assert!(nav.walkable(nav.cell_at(from)), "{door}: its spot is in the fire");
            let nearest = from.clamp(Vec2::new(o.x, o.y), Vec2::new(o.x + o.w, o.y + o.h));
            assert!(nearest.distance(from) < 24.0, "{door}: its spot is {} px from the fire", nearest.distance(from));
            for side in [-12.0, 0.0, 12.0] {
                let side = if door == "north" { Vec2::new(side, 0.0) } else { Vec2::new(0.0, side) };
                let shut = (0..=40).any(|i| !nav.walkable(nav.cell_at(from.lerp(to, i as f32 / 40.0) + side)));
                assert!(shut, "{door}: a way through the fire");
            }
        }
    }

    /// After the purge every road into Hearthvale leads to the burnt town (`Story::destination`), arriving where it
    /// arrived in the old one: that must be open ground there too, off the door back.
    #[test]
    fn every_road_into_the_town_arrives_on_open_ground_in_the_burnt_town_too() {
        let burnt = get("burning");
        let nav = grid(burnt);
        let mut story = Story::default();
        story.flags.insert("ch7_done".into());
        assert!(story.purged());
        for name in MAP_NAMES {
            if story.lost(name) {
                continue; // nobody is there to come back from it, and its road ends in fire
            }
            for e in get(name).exits.iter().filter(|e| e.to == "hearthvale") {
                let arrive = Vec2::from_array(e.arrive.expect("arrive"));
                assert!(nav.walkable(nav.cell_at(arrive)), "{name} -> burning by {}: arrives on a blocked cell", e.door);
                for back in burnt.exits.iter().filter(|b| b.door == e.door) {
                    assert!(
                        arrive.distance(Vec2::new(back.x, back.y)) > crate::interact::EXIT_RADIUS + 4.0,
                        "{name} -> burning by {}: arrives on the door back", e.door
                    );
                }
            }
        }
    }

    #[test]
    fn every_door_leads_to_open_ground() {
        for name in MAP_NAMES {
            let map = get(name);
            let nav = grid(map);
            assert!(
                nav.walkable(nav.cell_at(Vec2::from_array(map.spawn))),
                "{name}: spawn"
            );
            for exit in map.exits.iter().filter(|e| !e.to.is_empty()) {
                let to = get(&exit.to);
                let arrive = Vec2::from_array(exit.arrive.expect("arrive"));
                assert!(
                    grid(to).walkable(grid(to).cell_at(arrive)),
                    "{name} -> {}: arrives on a blocked cell",
                    exit.to
                );
                // and arriving doesn't put the hero straight back on the way out
                for back in to.exits.iter().filter(|e| e.door == exit.door) {
                    assert!(
                        arrive.distance(Vec2::new(back.x, back.y)) > crate::interact::EXIT_RADIUS + 4.0,
                        "{name} -> {}: arrives on the exit back",
                        exit.to
                    );
                }
            }
        }
    }

    #[test]
    fn everyone_and_everything_can_be_reached_from_the_spawn() {
        for name in MAP_NAMES {
            let map = get(name);
            let nav = grid(map);
            let start = nav.cell_at(Vec2::from_array(map.spawn));
            let spots = map
                .people
                .iter()
                .filter(|p| p.name != "alarm_light") // the light along the ring's wall: nobody walks up to it
                .map(|p| (p.name.clone(), Vec2::new(p.x, p.y)))
                .chain(map.things.iter().map(|t| (t.name.clone(), Vec2::new(t.x, t.y))))
                .chain(map.exits.iter().map(|e| (e.door.clone(), Vec2::new(e.x, e.y))));
            for (what, at) in spots {
                let (goal, _) = nav.reach(nav.centre(start), at, crate::interact::REACH).unwrap();
                assert!(
                    nav.centre(goal).distance(at) <= crate::interact::REACH,
                    "{name}: {what} has no open ground within reach of the spawn"
                );
            }
        }
    }

    #[test]
    fn walking_along_the_street_stays_on_it() {
        // from home's path to the smithy's, the route follows the road instead of cutting over the grass
        let map = get("hearthvale");
        let nav = grid(map);
        let road_y = map.height - 18.0 * TILE - 8.0; // the street's middle in game coordinates
        let route = nav.route(Vec2::new(120.0, road_y), Vec2::new(900.0, road_y));
        assert!(!route.is_empty());
        let mut at = Vec2::new(120.0, road_y);
        for p in route {
            assert!((p.y - road_y).abs() <= TILE, "the route leaves the street at {p}");
            at = p;
        }
        assert!(at.distance(Vec2::new(900.0, road_y)) < 1.0);
    }

    #[test]
    fn the_wharf_walks_out_over_the_pond() {
        // from the end of the path down to the wharf's end, where only water is on either side
        let map = get("hearthvale");
        let nav = grid(map);
        let (top, end) = (Vec2::new(192.0, map.height - 388.0), Vec2::new(192.0, map.height - 470.0));
        assert!(!nav.walkable(nav.cell_at(end + Vec2::new(24.0, 0.0))), "the pond beside the wharf");
        let route = nav.route(top, end);
        assert!(route.last().is_some_and(|p| p.distance(end) < 2.0), "{route:?}");
    }
}
