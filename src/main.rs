pub mod battle;
pub mod credits;
pub mod debug;
pub mod follow;
pub mod font;
pub mod interact;
pub mod keys;
pub mod map;
pub mod music;
pub mod nav;
pub mod player;
pub mod preload;
pub mod save;
pub mod screen;
pub mod story;
#[cfg(test)]
mod live;
#[cfg(test)]
mod runner;
pub mod talk;
pub mod title;
pub mod ui;
pub mod z;

/// What the player's taps and keys are doing: choosing on the title screen, walking about, talking, or fighting.
#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Mode {
    #[default]
    Title,
    Explore,
    Talk,
    Battle,
    /// An ending's last words and the credits.
    Credits,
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
        .add_plugins((bevy_kira_audio::AudioPlugin, music::MusicPlugin, GamePlugins))
        .run();
}

/// Everything the game does, apart from the window, the graphics and the sound (`main` adds those; the playthrough
/// test in `cargo test` runs without them, src/live.rs).
pub struct GamePlugins;

impl Plugin for GamePlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(32.0),
            screen::ScreenPlugin,
            save::SavePlugin,
            map::MapPlugin,
            player::PlayerPlugin,
            z::ZPlugin,
        ))
        .add_plugins((
            (font::FontPlugin, keys::KeysPlugin),
            ui::UiPlugin,
            talk::TalkPlugin,
            interact::InteractPlugin,
            battle::BattlePlugin,
            debug::DebugPlugin,
            follow::FollowPlugin,
            credits::CreditsPlugin,
            title::TitlePlugin,
            preload::PreloadPlugin,
        ))
        .init_state::<Mode>()
        // physics follows real time, so the hero walks at the same speed on a slow phone
        .insert_resource(TimestepMode::Variable {
            max_dt: 1.0 / 15.0,
            time_scale: 1.0,
            substeps: 2,
        });
    }
}
