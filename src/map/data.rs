//! Maps as tools/art/maps.py writes them: pixels from the bottom-left corner, y up.

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct MapData {
    pub width: f32,
    pub height: f32,
    /// The ground drawn as one image, flat things (rugs, fences, the jetty) included.
    pub ground: String,
    /// Where the hero's feet go when nothing else says.
    pub spawn: [f32; 2],
    /// 16 px cells nothing walks on, bottom row first: '#' blocked, '.' open.
    pub blocked: Vec<String>,
    pub objects: Vec<Object>,
    pub people: Vec<Person>,
    #[serde(default)]
    pub exits: Vec<Exit>,
    #[serde(default)]
    pub things: Vec<Thing>,
    /// Foes standing on the map: their fight's id, a sprite, where their feet are. The story says which are
    /// still there.
    #[serde(default)]
    pub foes: Vec<Person>,
    /// A dark map's (a mine's) dark: one sheet over everything on it, ground and whoever stands there, clear round
    /// its lanterns.
    #[serde(default)]
    pub dark: Option<String>,
}

#[derive(Deserialize)]
pub struct Object {
    pub name: String,
    pub sprite: String,
    /// Bottom-left corner of the sprite.
    pub x: f32,
    pub y: f32,
    /// The sprite's size.
    pub w: f32,
    pub h: f32,
    /// The ground it stands on: [x0, y0, x1, y1].
    pub foot: Option<[f32; 4]>,
}

#[derive(Deserialize, Clone)]
pub struct Person {
    pub name: String,
    pub sprite: String,
    /// Where their feet are.
    pub x: f32,
    pub y: f32,
}

/// A spot that leads somewhere: a door, a ladder, or the end of a road (`to` empty: closed for now).
#[derive(Deserialize, Clone)]
pub struct Exit {
    pub x: f32,
    pub y: f32,
    pub to: String,
    /// The door's name, the same on both sides (a building's name in town).
    pub door: String,
    /// Where the hero's feet land in `to`.
    pub arrive: Option<[f32; 2]>,
}

/// Something to tap and look at.
#[derive(Deserialize, Clone)]
pub struct Thing {
    pub name: String,
    pub x: f32,
    pub y: f32,
}

macro_rules! maps {
    ($($name:literal),*) => {
        pub const MAP_NAMES: &[&str] = &[$($name),*];
        pub static MAPS: LazyLock<HashMap<&'static str, MapData>> = LazyLock::new(|| {
            HashMap::from([$((
                $name,
                serde_json::from_str(include_str!(concat!("../../assets/maps/", $name, ".json")))
                    .expect($name),
            )),*])
        });
    };
}

maps!(
    "hearthvale",
    "fields",
    "woods",
    "river",
    "mine_road",
    "mine",
    "mine_deep",
    "home",
    "inn",
    "cellar",
    "hall",
    "pips_house",
    "smithy",
    "lodge",
    "mill"
);

pub fn get(name: &str) -> &'static MapData {
    MAPS.get(name).unwrap_or_else(|| &MAPS["hearthvale"])
}
