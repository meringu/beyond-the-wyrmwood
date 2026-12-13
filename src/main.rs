pub mod battle;
pub mod debug;
pub mod font;
pub mod interact;
pub mod map;
pub mod music;
pub mod nav;
pub mod player;
pub mod save;
pub mod screen;
pub mod story;
pub mod talk;
pub mod ui;
pub mod z;

/// What the player's taps are doing: walking about, talking, or fighting.
#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Mode {
    #[default]
    Explore,
    Talk,
    Battle,
}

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
            z::ZPlugin,
        ))
        .add_plugins((
            font::FontPlugin,
            ui::UiPlugin,
            talk::TalkPlugin,
            interact::InteractPlugin,
            battle::BattlePlugin,
            debug::DebugPlugin,
        ))
        .init_state::<Mode>()
        .add_systems(Update, opening.run_if(run_once))
        // physics follows real time, so the hero walks at the same speed on a slow phone
        .insert_resource(TimestepMode::Variable {
            max_dt: 1.0 / 15.0,
            time_scale: 1.0,
            substeps: 2,
        })
        .run();
}

/// A new game opens with the story's first scene; a loaded one with whatever the map has to say.
fn opening(story: Res<story::Story>, mut talk: ResMut<talk::StartTalk>) {
    talk.0.extend(story.arrive(&story.map));
}
