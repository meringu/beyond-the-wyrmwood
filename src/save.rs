//! Saves: three slots stored in the browser (a folder on desktop builds). The game autosaves on every area
//! change and after fights; until there are areas, it also saves while the hero walks.

use crate::player::Player;
use crate::story::Story;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub const SLOTS: usize = 3;
/// 2: the story (chapter 1). 3: XP, Pip's health, chapter 2 (a version 2 save is brought up to date). Older
/// saves were a position on a map that has since changed; they start afresh.
const VERSION: u32 = 3;
const AUTOSAVE_SECONDS: f32 = 5.0;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SaveData {
    pub version: u32,
    #[serde(default)]
    pub story: Story,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: VERSION,
            story: Story::default(),
        }
    }
}

impl SaveData {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("save data serialises")
    }

    /// Reads a save, refusing ones from a newer version of the game or that don't parse. Saves from before
    /// the story start a new game.
    pub fn from_json(text: &str) -> Option<Self> {
        let mut data: Self = serde_json::from_str(text).ok()?;
        match data.version {
            v if v > VERSION => None,
            2 => {
                data.story.from_chapter_one();
                data.version = VERSION;
                Some(data)
            }
            v if v < VERSION => Some(Self::default()),
            _ => {
                // saves from when the game had chapters kept goal lines like "Chapter 5, the Old Mine, is on its
                // way": the goal line is worked out again from the story
                if data.story.has("pip_joined") {
                    data.story.objective = data.story.goal();
                }
                data.story.settle();
                Some(data)
            }
        }
    }
}

/// The game saved in a slot, if there is one that loads.
pub fn read(slot: usize) -> Option<SaveData> {
    storage::read(slot).and_then(|t| SaveData::from_json(&t))
}

/// Whether there's a game to continue: a save that has got anywhere.
pub fn has_save() -> bool {
    storage::read(0)
        .and_then(|t| SaveData::from_json(&t))
        .is_some_and(|d| d.story != Story::default())
}

/// The slot being played.
#[derive(Resource)]
pub struct Save {
    pub slot: usize,
    /// The save names a map this game doesn't have (it was made by a newer game, and an old copy of the page
    /// loaded): play on, but never write over it, so the newer game finds it as it was.
    pub keep: bool,
}

/// Ask for the game to be saved now.
#[derive(Message)]
pub struct SaveNow;

/// Start again from the beginning, wiping the slot.
#[derive(Message)]
pub struct NewGame;

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        // the game plays slot 0; the title screen continues it or starts over
        let slot = 0;
        let loaded = storage::read(slot)
            .and_then(|t| SaveData::from_json(&t))
            .unwrap_or_default();
        let keep = !crate::map::MAP_NAMES.contains(&loaded.story.map.as_str());
        app.insert_resource(Save { slot, keep })
            .insert_resource(loaded.story)
            .add_message::<SaveNow>()
            .add_message::<NewGame>()
            .add_systems(Update, (autosave.run_if(not(in_state(crate::Mode::Title))), write).chain());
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
    mut story: ResMut<Story>,
    player: Single<&Transform, With<Player>>,
) {
    if requests.read().count() == 0 || save.keep {
        return;
    }
    story.position = player.translation.truncate().to_array();
    let data = SaveData {
        version: VERSION,
        story: story.clone(),
    };
    if let Err(e) = storage::write(save.slot, &data.to_json()) {
        warn!("could not save: {e}");
    }
}

#[cfg(not(test))]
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

/// In tests the slots are in memory, each test thread its own: playthroughs side by side don't share a save.
#[cfg(test)]
pub mod storage {
    use std::{cell::RefCell, collections::HashMap};

    thread_local!(static SLOTS: RefCell<HashMap<usize, String>> = RefCell::default());

    pub fn read(slot: usize) -> Option<String> {
        SLOTS.with_borrow(|s| s.get(&slot).cloned())
    }

    pub fn write(slot: usize, text: &str) -> Result<(), String> {
        SLOTS.with_borrow_mut(|s| s.insert(slot, text.to_string()));
        Ok(())
    }

    pub fn clear() {
        SLOTS.with_borrow_mut(HashMap::clear);
    }
}

#[cfg(all(not(target_arch = "wasm32"), not(test)))]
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
        let mut data = SaveData::default();
        data.story.position = [12.5, 300.0];
        data.story.flags.insert("dummy".into());
        data.story.gold = 12;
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

    #[test]
    fn a_chapter_one_save_carries_on_into_chapter_two() {
        let old = r#"{"version":2,"story":{"map":"hearthvale","position":[900.0,300.0],"name":"Wren","class":"Mage","hp":20,"potions":2,"gold":40,"flags":["dummy","rats_1","rats_2","rat_king","rats_reported","pip_joined"],"objective":"Chapter 2, the Fields, is on its way"}}"#;
        let s = SaveData::from_json(old).unwrap().story;
        assert_eq!(s.xp, 43);
        assert_eq!(s.pip_hp, s.pip_max_hp());
        assert!(s.has("herbs_quest"));
        assert_eq!(s.objective, "Ask Farmer Dunn about Bess (by the paddock)");
    }

    /// A game saved in the town, the inn or the mine after the Curators spoke at the Iron Door (before the burnt
    /// town existed) wakes in the burnt street: the place it was saved in is gone.
    #[test]
    fn a_save_in_a_place_the_purge_took_wakes_in_the_burnt_town() {
        for map in ["hearthvale", "inn", "mine", "fields"] {
            let mut data = SaveData::default();
            data.story.map = map.into();
            data.story.flags.extend(["pip_joined", "ch7_done"].map(String::from));
            let loaded = SaveData::from_json(&data.to_json()).unwrap().story;
            assert_eq!(loaded.map, "burning", "{map}");
            assert_eq!(loaded.objective, "Hurry home through the Wyrmwood (the south trail)");
        }
        let mut data = SaveData::default();
        data.story.map = "hall".into();
        data.story.flags.extend(["pip_joined", "ch7_done"].map(String::from));
        assert_eq!(SaveData::from_json(&data.to_json()).unwrap().story.map, "hall");
    }

    #[test]
    fn saves_from_before_the_story_start_afresh() {
        let old = r#"{"version":1,"area":"hearthvale","position":[300.0,200.0]}"#;
        assert_eq!(SaveData::from_json(old), Some(SaveData::default()));
    }
}
