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
    /// The sprite of the object it is about, if there is one by that name nearby: tapping it looks too.
    pub rect: Option<Rect>,
}

/// A foe standing on the map: touching it starts its fight.
#[derive(Component)]
pub struct Foe {
    pub id: String,
    pub feet: Vec2,
}

/// The sprite of a person or foe (a child of their entity).
#[derive(Component)]
pub struct Body;

/// Cast members (people and foes), placed again when the story moves someone.
#[derive(Component)]
pub struct Cast;

const FEET_RADIUS: f32 = 5.0;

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

fn standing(commands: &mut Commands, asset_server: &AssetServer, sprite: &str, at: Vec2) -> Entity {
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
                ZSync::default(),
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
    for o in &map.objects {
        standing(commands, asset_server, &o.sprite, Vec2::new(o.x, o.y));
    }
    for e in &map.exits {
        // in town, tapping the building goes in by its door
        let rect = map
            .objects
            .iter()
            .find(|o| o.name == e.door)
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
    for t in &map.things {
        commands.spawn((
            MapEntity,
            ThingSpot {
                name: t.name.clone(),
                at: Vec2::new(t.x, t.y),
                rect: thing_rect(map, &t.name, Vec2::new(t.x, t.y)),
            },
        ));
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

/// The sprite rectangle of the object a thing to look at is about: the nearest one of that name.
fn thing_rect(map: &MapData, name: &str, at: Vec2) -> Option<Rect> {
    map.objects
        .iter()
        .filter(|o| o.name == name)
        .map(|o| Rect::new(o.x, o.y, o.x + o.w, o.y + o.h))
        .filter(|r| r.center().distance(at) <= 48.0)
        .min_by(|a, b| a.center().distance(at).total_cmp(&b.center().distance(at)))
}

/// The people and foes the story has on this map right now.
fn cast(commands: &mut Commands, asset_server: &AssetServer, name: &str, map: &MapData, story: &Story) {
    for p in map.people.iter().filter(|p| story.present(name, &p.name)) {
        // character sprites are 32 px wide with the feet in the middle of the bottom row
        let id = standing(commands, asset_server, &p.sprite, Vec2::new(p.x - 16.0, p.y));
        let base = p.sprite.rsplit_once('_').map_or(p.sprite.as_str(), |(b, _)| b);
        commands
            .entity(id)
            .insert((
                Cast,
                Npc {
                    name: p.name.clone(),
                    sprite: base.to_string(),
                    feet: Vec2::new(p.x, p.y),
                },
            ))
            .with_children(|parent| {
                parent.spawn((
                    Transform::from_xyz(16.0, 4.0, 0.0),
                    RigidBody::Fixed,
                    Collider::ball(FEET_RADIUS),
                ));
            });
    }
    for f in story.foes(name) {
        let id = standing(commands, asset_server, f.sprite, f.feet - Vec2::new(16.0, 0.0));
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
        commands.entity(id).insert((
            Cast,
            Foe {
                id: f.id.to_string(),
                feet: f.feet,
            },
        ));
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

/// Turn a person to look at a point.
pub fn face_towards(npc: &Npc, at: Vec2) -> String {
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
    format!("{}_{dir}.png", npc.sprite)
}

