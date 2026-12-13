pub mod door;
pub mod map;
pub mod music;
pub mod nav;
pub mod player;
pub mod save;
pub mod screen;
pub mod z;

use bevy::{asset::AssetMetaCheck, prelude::*};
use bevy_rapier2d::prelude::*;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Beyond the Wyrmwood".to_string(),
                        // fill the browser window
                        fit_canvas_to_parent: true,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins((
            bevy_kira_audio::AudioPlugin,
            RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(32.0),
            music::MusicPlugin,
            screen::ScreenPlugin,
            save::SavePlugin,
            map::MapPlugin,
            player::PlayerPlugin,
            door::DoorPlugin,
            z::ZPlugin,
        ))
        // physics follows real time, so the hero walks at the same speed on a slow phone
        .insert_resource(TimestepMode::Variable {
            max_dt: 1.0 / 15.0,
            time_scale: 1.0,
            substeps: 2,
        })
        .run();
}
