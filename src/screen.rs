//! The virtual screen: the game draws at least 480 × 270 virtual pixels, scaled up by the largest whole number
//! that fits, and fills the rest of the window with more of the world. The only border is the leftover of less
//! than one scale step, in ink (docs/design/art-direction.md §3).

use crate::map;
use crate::player::Player;
use bevy::{
    camera::{ScalingMode, Viewport, visibility::RenderLayers},
    prelude::*,
    transform::TransformSystems,
};

pub const MIN_HEIGHT: u32 = 270;
pub const MIN_WIDTH: u32 = 480;
/// The palette's darkest colour, used for the border around the virtual screen.
pub const INK: Color = Color::srgb_u8(0x14, 0x10, 0x1a);

/// How the virtual screen sits in a window: `scale` physical pixels per virtual pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fit {
    pub scale: u32,
    pub width: u32,
    pub height: u32,
}

/// Fit the virtual screen into a window of `width` × `height` physical pixels.
pub fn fit(width: u32, height: u32) -> Fit {
    // the largest whole scale that still shows the narrowest screen
    let scale = (width / MIN_WIDTH).min(height / MIN_HEIGHT).max(1);
    Fit {
        scale,
        width: width / scale,
        height: height / scale,
    }
}

#[derive(Component)]
pub struct GameCamera;

/// Runs once the camera has been fitted to the window this frame.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FitCamera;

pub struct ScreenPlugin;

impl Plugin for ScreenPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(INK))
            .add_systems(Startup, setup)
            .add_systems(
                PostUpdate,
                (fit_camera, follow_player)
                    .chain()
                    .in_set(FitCamera)
                    .before(TransformSystems::Propagate),
            );
    }
}

fn setup(mut commands: Commands) {
    // paints the whole window ink, so the border around the viewport is never stale
    commands.spawn((
        Camera2d,
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(INK),
            ..default()
        },
        RenderLayers::layer(31),
    ));
    commands.spawn((
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(INK),
            ..default()
        },
        Projection::Orthographic(OrthographicProjection::default_2d()),
        Transform::default(),
        GameCamera,
        // the interface hangs off the camera, in front of the world
        children![(
            crate::ui::UiRoot,
            Transform::from_xyz(0.0, 0.0, 500.0),
            Visibility::default(),
        )],
    ));
}

fn fit_camera(
    window: Single<&Window>,
    camera: Single<(&mut Camera, &mut Projection), With<GameCamera>>,
) {
    let (width, height) = (window.physical_width(), window.physical_height());
    if width == 0 || height == 0 {
        return;
    }
    let f = fit(width, height);
    let size = UVec2::new(f.width * f.scale, f.height * f.scale);
    let viewport = Viewport {
        physical_position: (UVec2::new(width, height) - size) / 2,
        physical_size: size,
        ..default()
    };
    let (mut camera, mut projection) = camera.into_inner();
    if camera
        .viewport
        .as_ref()
        .map(|v| (v.physical_position, v.physical_size))
        != Some((viewport.physical_position, viewport.physical_size))
    {
        camera.viewport = Some(viewport);
    }
    if let Projection::Orthographic(ortho) = projection.as_mut() {
        let mode = ScalingMode::Fixed {
            width: f.width as f32,
            height: f.height as f32,
        };
        let same = matches!(ortho.scaling_mode, ScalingMode::Fixed { width, height }
            if width == f.width as f32 && height == f.height as f32);
        if !same {
            ortho.scaling_mode = mode;
        }
    }
}

/// Keep the player in the middle of the screen without showing past the map's edges.
fn follow_player(
    current: Res<map::CurrentMap>,
    camera: Single<(&mut Transform, &Projection), With<GameCamera>>,
    player: Single<&Transform, (With<Player>, Without<GameCamera>)>,
) {
    let (mut cam, projection) = camera.into_inner();
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    let ScalingMode::Fixed { width, height } = ortho.scaling_mode else {
        return;
    };
    let centre = |pos: f32, view: f32, size: f32| {
        if view >= size {
            size / 2.0
        } else {
            pos.clamp(view / 2.0, size - view / 2.0)
        }
    };
    // whole virtual pixels keep the ground tiles crisp
    cam.translation.x = centre(player.translation.x, width, current.size.x).round();
    cam.translation.y = centre(player.translation.y, height, current.size.y).round();
}

/// Where a point in the window (logical pixels, as touches and the cursor report) lands in the world.
pub fn window_to_world(camera: &Camera, transform: &GlobalTransform, point: Vec2) -> Option<Vec2> {
    let rect = camera.logical_viewport_rect()?;
    if !rect.contains(point) {
        return None;
    }
    camera
        .viewport_to_world_2d(transform, point - rect.min)
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phones_held_sideways() {
        // 20:9 phone
        assert_eq!(
            fit(2400, 1080),
            Fit {
                scale: 4,
                width: 600,
                height: 270
            }
        );
        // Pixel 7: 863 x 360 CSS pixels at 2.625
        assert_eq!(
            fit(2265, 945),
            Fit {
                scale: 3,
                width: 755,
                height: 315
            }
        );
        // iPhone 15: 852 x 393 at 3
        assert_eq!(
            fit(2556, 1179),
            Fit {
                scale: 4,
                width: 639,
                height: 294
            }
        );
    }

    #[test]
    fn desktop_windows_use_whole_scales() {
        assert_eq!(
            fit(2560, 1440),
            Fit {
                scale: 5,
                width: 512,
                height: 288
            }
        );
        assert_eq!(
            fit(1366, 768),
            Fit {
                scale: 2,
                width: 683,
                height: 384
            }
        );
    }

    #[test]
    fn tiny_windows_are_never_scaled_below_one() {
        assert_eq!(
            fit(320, 200),
            Fit {
                scale: 1,
                width: 320,
                height: 200
            }
        );
    }

    #[test]
    fn the_screen_fills_the_window_to_within_one_step() {
        for w in (480..4000).step_by(37) {
            for h in (270..2500).step_by(41) {
                let f = fit(w, h);
                let (dw, dh) = (w - f.width * f.scale, h - f.height * f.scale);
                assert!(dw < f.scale && dh < f.scale, "{w}x{h}: {f:?}");
                assert!(
                    f.width >= MIN_WIDTH && f.height >= MIN_HEIGHT,
                    "{w}x{h}: {f:?}"
                );
            }
        }
    }
}
