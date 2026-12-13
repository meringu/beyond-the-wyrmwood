//! Saves: three slots stored in the browser (a folder on desktop builds). The game autosaves on every area
//! change and after fights; until there are areas, it also saves while the hero walks.

use crate::player::Player;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub const SLOTS: usize = 3;
const VERSION: u32 = 1;
const AUTOSAVE_SECONDS: f32 = 5.0;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SaveData {
    pub version: u32,
    pub area: String,
    pub position: [f32; 2],
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: VERSION,
            area: "hearthvale".into(),
            position: [crate::map::MAP_WIDTH / 2.0, crate::map::MAP_HEIGHT / 2.0],
        }
    }
}

impl SaveData {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("save data serialises")
    }

    /// Reads a save, refusing ones from a newer version of the game or that don't parse.
    pub fn from_json(text: &str) -> Option<Self> {
        let data: Self = serde_json::from_str(text).ok()?;
        (data.version <= VERSION).then_some(data)
    }
}

/// The slot being played and what it held when the game started.
#[derive(Resource)]
pub struct Save {
    pub slot: usize,
    pub loaded: SaveData,
}

/// Ask for the game to be saved now.
#[derive(Message)]
pub struct SaveNow;

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        // the slot picker comes with the title screen; until then the game plays slot 0
        let slot = 0;
        let loaded = storage::read(slot)
            .and_then(|t| SaveData::from_json(&t))
            .unwrap_or_default();
        app.insert_resource(Save { slot, loaded })
            .add_message::<SaveNow>()
            .add_systems(Update, (autosave, write).chain());
    }
}

fn autosave(
    time: Res<Time>,
    mut since: Local<f32>,
    mut last: Local<Option<Vec2>>,
    player: Single<&Transform, With<Player>>,
    mut save: MessageWriter<SaveNow>,
) {
    *since += time.delta_secs();
    let pos = player.translation.truncate();
    if *since >= AUTOSAVE_SECONDS && last.is_none_or(|l| l.distance(pos) > 1.0) {
        *since = 0.0;
        *last = Some(pos);
        save.write(SaveNow);
    }
}

fn write(
    mut requests: MessageReader<SaveNow>,
    save: Res<Save>,
    player: Single<&Transform, With<Player>>,
) {
    if requests.read().count() == 0 {
        return;
    }
    let data = SaveData {
        position: player.translation.truncate().to_array(),
        ..save.loaded.clone()
    };
    if let Err(e) = storage::write(save.slot, &data.to_json()) {
        warn!("could not save: {e}");
    }
}

fn key(slot: usize) -> String {
    format!("beyond-the-wyrmwood/slot{slot}")
}

#[cfg(target_arch = "wasm32")]
mod storage {
    fn local() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn read(slot: usize) -> Option<String> {
        local()?.get_item(&super::key(slot)).ok()?
    }

    pub fn write(slot: usize, text: &str) -> Result<(), String> {
        local()
            .ok_or("no local storage")?
            .set_item(&super::key(slot), text)
            .map_err(|e| format!("{e:?}"))
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use std::path::PathBuf;

    fn path(slot: usize) -> PathBuf {
        PathBuf::from("saves").join(format!("{}.json", super::key(slot).replace('/', "-")))
    }

    pub fn read(slot: usize) -> Option<String> {
        std::fs::read_to_string(path(slot)).ok()
    }

    pub fn write(slot: usize, text: &str) -> Result<(), String> {
        let path = path(slot);
        std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let data = SaveData {
            position: [12.5, 300.0],
            ..default()
        };
        assert_eq!(SaveData::from_json(&data.to_json()), Some(data));
    }

    #[test]
    fn refuses_garbage_and_newer_saves() {
        assert_eq!(SaveData::from_json("not json"), None);
        let newer = SaveData {
            version: VERSION + 1,
            ..default()
        };
        assert_eq!(SaveData::from_json(&newer.to_json()), None);
    }
}
