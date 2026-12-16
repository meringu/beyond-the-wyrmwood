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
    /// What is drawn into the ground (a hatch, a bridge, the ring's window): nothing to spawn, but tapped like the rest.
    #[serde(default)]
    pub flat: Vec<Object>,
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
    /// Things that move while the story says so (the mill wheel, the millstones): frames laid over an object.
    #[serde(default)]
    pub animations: Vec<Anim>,
    /// A river's channel, where ripples run while it flows.
    #[serde(default)]
    pub stream: Option<Stream>,
}

#[derive(Deserialize)]
pub struct Anim {
    /// What moves, for `Story::animated`.
    pub name: String,
    /// The frames' bottom-left corner.
    pub x: f32,
    pub y: f32,
    /// The base of the object it lies over, for its depth.
    pub base: f32,
    /// Frame 0 is the thing standing still.
    pub frames: Vec<String>,
}

#[derive(Deserialize)]
pub struct Stream {
    /// The open water's left and right edges.
    pub x: [f32; 2],
    /// Rows where something flat lies over the water (a bridge, lily pads): no ripples there.
    pub skip: Vec<[f32; 2]>,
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
    /// The picture's width, 32 for most people; the Director and a table are wider.
    #[serde(default = "person_width")]
    pub w: f32,
}

fn person_width() -> f32 {
    32.0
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
    "wyrmwood",
    "irondoor",
    "burning",
    "corridor",
    "ring",
    "undercroft",
    "vats",
    "row_nine",
    "archive",
    "surface",
    "spire",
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
