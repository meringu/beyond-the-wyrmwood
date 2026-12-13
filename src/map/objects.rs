use super::{MAP_HEIGHT, MAP_WIDTH};
use crate::door::Door;
use crate::nav::NavGrid;
use crate::z::ZSync;
use bevy::prelude::*;
use bevy_rapier2d::prelude::*;
use rand::RngExt;

struct ObjectDetails<'a> {
    count: usize,
    path: &'a str,
    size: Vec2,
    offset: Vec2,
    hitboxes: Vec<(Vec2, Vec2)>,
    doors: Vec<(Vec2, Collider)>,
}

pub fn setup(mut commands: Commands, asset_server: Res<AssetServer>, mut nav: ResMut<NavGrid>) {
    let objects = [
        ObjectDetails {
            count: 10,
            path: "textures/house.png",
            size: Vec2::new(80.0, 64.0),
            offset: Vec2::new(0.0, 0.0),
            hitboxes: vec![(Vec2::new(40.0, 22.0), Vec2::new(38.0, 20.0))],
            doors: vec![(Vec2::new(48.0, 19.0), Collider::cuboid(16.0, 16.0))],
        },
        ObjectDetails {
            count: 7,
            path: "textures/teepee.png",
            size: Vec2::new(48.0, 64.0),
            offset: Vec2::new(0.0, 0.0),
            hitboxes: vec![(Vec2::new(24.0, 8.0), Vec2::new(19.0, 8.0))],
            doors: vec![],
        },
        ObjectDetails {
            count: 1,
            path: "textures/double_teepee.png",
            size: Vec2::new(96.0, 64.0),
            offset: Vec2::new(0.0, 0.0),
            hitboxes: vec![(Vec2::new(48.0, 8.0), Vec2::new(40.0, 8.0))],
            doors: vec![],
        },
        ObjectDetails {
            count: 20,
            path: "textures/oak_tree.png",
            size: Vec2::new(64.0, 80.0),
            offset: Vec2::new(0.0, 0.0),
            hitboxes: vec![(Vec2::new(30.0, 8.0), Vec2::new(8.0, 8.0))],
            doors: vec![],
        },
    ];

    let mut rng = rand::rng();

    let mut door_count = 0;

    for object in objects.iter() {
        let handle: Handle<Image> = asset_server.load(object.path);
        for _ in 0..object.count {
            let x = rng.random_range(0..MAP_WIDTH as u32) as f32;
            let y = rng.random_range(0..MAP_HEIGHT as u32) as f32;

            commands
                .spawn((Transform::from_xyz(x, y, 0.0), Visibility::default()))
                .with_children(|parent| {
                    parent.spawn((
                        Sprite::from_image(handle.clone()),
                        Transform::from_translation(
                            (object.size / 2.0 + object.offset).extend(0.0),
                        ),
                        ZSync::default(),
                    ));
                });

            for (offset, half) in object.hitboxes.iter() {
                let position = object.offset + *offset + Vec2::new(x, y);
                nav.block_rect(position, *half);
                commands.spawn((
                    Transform::from_translation(position.extend(0.0)),
                    RigidBody::Fixed,
                    Collider::cuboid(half.x, half.y),
                ));
            }

            for (offset, shape) in object.doors.iter() {
                let position = object.offset + *offset + Vec2::new(x, y);
                commands.spawn((
                    Transform::from_translation(position.extend(0.0)),
                    shape.clone(),
                    Door(door_count),
                ));

                door_count += 1;
            }
        }
    }
}
