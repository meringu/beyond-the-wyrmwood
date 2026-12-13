//! A map as tools/art/maps.py writes it: pixels from the bottom-left corner, y up.

use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct MapData {
    pub width: f32,
    pub height: f32,
    /// The ground drawn as one image.
    pub ground: String,
    /// Where a new game puts the hero.
    pub spawn: [f32; 2],
    /// 16 px cells nothing walks on, bottom row first: '#' blocked, '.' open.
    pub blocked: Vec<String>,
    pub objects: Vec<Object>,
    pub people: Vec<Person>,
}

#[derive(Deserialize)]
pub struct Object {
    pub name: String,
    pub sprite: String,
    /// Bottom-left corner of the sprite.
    pub x: f32,
    pub y: f32,
    /// The ground it stands on: [x0, y0, x1, y1]. Flat things (a jetty, flowers) have none.
    pub foot: Option<[f32; 4]>,
    /// Spots in front of its doors.
    #[serde(default)]
    pub doors: Vec<[f32; 2]>,
}

#[derive(Deserialize)]
pub struct Person {
    pub name: String,
    pub sprite: String,
    /// Where their feet are.
    pub x: f32,
    pub y: f32,
}

pub static HEARTHVALE: LazyLock<MapData> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/maps/hearthvale.json"))
        .expect("hearthvale.json")
});
