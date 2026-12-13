//! The ground: 16 px cells, mostly the plain tile with a detailed one now and then. Same rule and hash as the
//! art mocks (tools/art/ground.py), so the game looks like them.

use super::{MAP_HEIGHT, MAP_WIDTH};
use crate::nav::CELL;
use bevy::prelude::*;

const GRASS: &str = "textures/tiles/grass_variants.png";
/// Tiles in a variants strip, plainest first.
const VARIANTS: u32 = 6;
/// Share of cells that use the plain tile (Henry: "the vast majority should be plain green, and only the odd
/// tuft"). Keep in step with PLAIN_SHARE in tools/art/ground.py.
const PLAIN_SHARE: f32 = 0.85;

pub fn cell_hash(x: u32, y: u32) -> u32 {
    let h = x
        .wrapping_mul(374761393)
        .wrapping_add(y.wrapping_mul(668265263));
    let h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}

/// Which tile of a variants strip a plain cell uses.
pub fn variant(x: u32, y: u32) -> usize {
    let h = cell_hash(x, y);
    if (h % 1000) < (PLAIN_SHARE * 1000.0) as u32 {
        0
    } else {
        1 + ((h / 1000) % (VARIANTS - 1)) as usize
    }
}

pub fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let image = asset_server.load(GRASS);
    let layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(CELL as u32),
        VARIANTS,
        1,
        None,
        None,
    ));
    for x in 0..(MAP_WIDTH / CELL) as u32 {
        for y in 0..(MAP_HEIGHT / CELL) as u32 {
            let position = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * CELL;
            commands.spawn((
                Sprite::from_atlas_image(
                    image.clone(),
                    TextureAtlas {
                        layout: layout.clone(),
                        index: variant(x, y),
                    },
                ),
                Transform::from_translation(position.extend(0.0)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_hash_as_the_mocks() {
        // values from tools/art/ground.py cell_hash
        assert_eq!(cell_hash(0, 0), 0);
        assert_eq!(cell_hash(3, 7), 260807386);
    }

    #[test]
    fn the_vast_majority_of_ground_is_plain() {
        let (mut plain, mut total) = (0, 0);
        let mut used = [false; VARIANTS as usize];
        for x in 0..64 {
            for y in 0..64 {
                let v = variant(x, y);
                used[v] = true;
                plain += (v == 0) as u32;
                total += 1;
            }
        }
        let share = plain as f32 / total as f32;
        assert!((0.8..0.9).contains(&share), "{share}");
        assert!(
            used.iter().all(|u| *u),
            "every detailed tile turns up somewhere"
        );
    }
}
