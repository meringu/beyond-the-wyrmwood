use crate::Mode;
use crate::interact::{Aim, Goal, Targets};
use crate::map::{CurrentMap, MapBuilt};
use crate::nav::NavGrid;
use crate::screen::{self, GameCamera};
use crate::story::Story;
use crate::z::ZSync;
use bevy::{ecs::system::SystemParam, prelude::*, sprite::Anchor};
use bevy_rapier2d::prelude::*;

pub const WALKING_SPEED: f32 = 75.0;
/// While a finger or button is held, the route is redrawn this often as it moves.
const REROUTE_SECONDS: f32 = 0.15;
/// A waypoint counts as reached within this many pixels.
const ARRIVED: f32 = 1.5;
/// Give up on a route when walking into something for this long.
const STUCK_SECONDS: f32 = 0.4;

/// The hero's sprites: `hero_<direction>.png` standing, `hero_walk.png` walking (an 8-direction PixelLab
/// character, like Pip).
pub const SPRITES: &str = "textures/hearthvale/characters/hero";
/// The sprites have three empty rows under the soles; this puts the soles on the feet.
const SOLE: f32 = 3.0;
pub const SPRITE_WIDTH: f32 = 12.0;
pub const SPRITE_HEIGHT: f32 = 23.0;
/// The feet: the walking collider's centre, relative to the player's position.
pub const FEET: Vec2 = Vec2::new(0.0, (SPRITE_WIDTH - SPRITE_HEIGHT) / 2.0);
/// How far the player's position is above the feet.
pub const FEET_ABOVE: f32 = (SPRITE_HEIGHT - SPRITE_WIDTH) / 2.0;
/// Smaller than the body: routes are planned to pass things with this much room (see `nav::ROUTE_ROOM`).
const FEET_RADIUS: f32 = crate::nav::ROUTE_ROOM;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LastTap>().add_systems(Startup, setup.after(MapBuilt)).add_systems(
            Update,
            (
                let_go.run_if(not(in_state(Mode::Explore))),
                pointer.run_if(in_state(Mode::Explore)),
                walk,
                animate,
            )
                .chain()
                .in_set(Walked),
        );
    }
}

/// Runs once the hero has moved this frame.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct Walked;


#[derive(Component)]
pub struct Player;

/// Where the hero is walking to, as world-space waypoints for the feet (the next one last).
#[derive(Component, Default)]
pub struct Route {
    pub points: Vec<Vec2>,
    /// What the walk is for: someone to talk to, a door...
    pub goal: Option<Goal>,
    stuck: f32,
    /// The finger that is down went down on the map, so holding it leads the hero. One that went down on a talk or a
    /// fight and is still there when it closes doesn't.
    led: bool,
}

/// Where the last tap landed in the world and what it was taken for (a person, a foe, the ground...): the test
/// readout shows it, so a tap that didn't take can be told from one that missed.
#[derive(Resource, Default)]
pub struct LastTap(pub Vec2, pub &'static str);

/// Which way the hero's sprite faces, and how long the hero has been walking.
#[derive(Component)]
pub struct Pose {
    dir: &'static str,
    shown: &'static str,
    walked: f32,
}

/// Where the hero's feet go when a saved game is loaded on `map`: where they were, moved to the nearest free spot
/// if that is blocked (the map may have changed under the save), the map's spawn if off the map, and stepped off a
/// door (towards the middle of the map) so loading never walks you through one (Henry 2026-12-15: a reload in the
/// mine put him back in town).
pub fn restore_feet(position: [f32; 2], map: &str, nav: &NavGrid) -> Vec2 {
    let data = crate::map::get(map);
    let size = Vec2::new(data.width, data.height);
    let mut feet = Vec2::from_array(position) + FEET;
    if feet.cmplt(Vec2::ZERO).any() || feet.cmpge(size).any() {
        feet = Vec2::from_array(data.spawn);
    }
    let free = |feet: Vec2| {
        nav.nearest_walkable(nav.cell_at(feet)).map_or(feet, |c| if c == nav.cell_at(feet) { feet } else { nav.centre(c) })
    };
    let mut feet = free(feet);
    for _ in 0..8 {
        let Some(door) = data.exits.iter().map(|e| Vec2::new(e.x, e.y)).find(|d| d.distance(feet) <= crate::interact::DOOR_KEEP)
        else {
            break;
        };
        let away = (feet - door).normalize_or(size / 2.0 - feet).normalize_or_zero();
        feet = free(door + away * (crate::interact::DOOR_KEEP + 8.0));
    }
    feet
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    story: Res<Story>,
    current: Res<CurrentMap>,
    nav: Res<NavGrid>,
) {

    let feet = restore_feet(story.position, &current.name, &nav);
    commands
        .spawn((
            Player,
            Route::default(),
            Transform::from_translation((feet - FEET).extend(0.0)),
            Visibility::default(),
            RigidBody::Dynamic,
            GravityScale(0.0),
            LockedAxes::ROTATION_LOCKED,
            Velocity::default(),
            // This collider can be used to detect collisions with the full height of the player
            Collider::capsule(
                Vec2::new(0.0, (SPRITE_HEIGHT - SPRITE_WIDTH) / 2.0),
                Vec2::new(0.0, (SPRITE_WIDTH - SPRITE_HEIGHT) / 2.0),
                SPRITE_WIDTH / 2.0,
            ),
            Sensor,
        ))
        .with_children(|parent| {
            parent.spawn((
                Sprite::from_image(asset_server.load(format!("{SPRITES}_south.png"))),
                Anchor::BOTTOM_CENTER,
                Transform::from_translation((FEET - Vec2::new(0.0, SOLE)).extend(0.0)),
                Pose { dir: "south", shown: "south", walked: 0.0 },
                ZSync(-SPRITE_HEIGHT / 2.0),
            ));
            // This collider is used for collision when walking
            parent.spawn((
                Collider::ball(FEET_RADIUS),
                Transform::from_translation(FEET.extend(0.0)),
            ));
        });
}

#[derive(SystemParam)]
pub struct PointerInput<'w, 's> {
    window: Single<'w, 's, &'static Window>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    touches: Res<'w, Touches>,
}

impl PointerInput<'_, '_> {
    /// Where the first finger or the held mouse button is (logical window pixels), and whether it went
    /// down this frame.
    pub fn held(&self) -> Option<(Vec2, bool)> {
        // a quick tap can go down and up between two frames, so it is only ever "just pressed"
        if let Some(t) = self.touches.iter_just_pressed().next() {
            Some((t.position(), true))
        } else if let Some(t) = self.touches.iter().next() {
            Some((t.position(), false))
        } else if self.mouse.pressed(MouseButton::Left)
            || self.mouse.just_pressed(MouseButton::Left)
        {
            Some((
                self.window.cursor_position()?,
                self.mouse.just_pressed(MouseButton::Left),
            ))
        } else {
            None
        }
    }
}

/// Away from the map (a talk, a fight), no finger leads the hero.
fn let_go(mut player: Single<&mut Route, With<Player>>) {
    player.led = false;
}

/// Tap, click or hold somewhere to walk there. A tap on someone or something walks up to it.
#[allow(clippy::too_many_arguments)]
fn pointer(
    time: Res<Time>,
    input: PointerInput,
    targets: Targets,
    camera: Single<(&Camera, &GlobalTransform), With<GameCamera>>,
    nav: Res<NavGrid>,
    player: Single<(&Transform, &mut Route), With<Player>>,
    mut tapped: ResMut<LastTap>,
    // seconds since the last reroute, and the cell it went to
    mut last: Local<(f32, Option<IVec2>)>,
) {
    let (since, last_target) = &mut *last;
    let Some((point, just)) = input.held() else {
        *last_target = None;
        return;
    };
    *since += time.delta_secs();
    let (camera, cam_transform) = *camera;
    let Some(target) = screen::window_to_world(camera, cam_transform, point) else {
        return;
    };
    let (transform, mut route) = player.into_inner();
    if just {
        route.led = true;
    } else if !route.led {
        return;
    }
    let cell = nav.cell_at(target);
    if !just && (*since < REROUTE_SECONDS || *last_target == Some(cell)) {
        return;
    }
    *since = 0.0;
    *last_target = Some(cell);
    let feet = transform.translation.truncate() + FEET;
    route.goal = if just { targets.pick(target) } else { route.goal };
    if just {
        // for the test readout: where the last tap landed in the world, and what it was taken for
        let aim = route.goal.map_or("ground", |g| match g.aim {
            crate::interact::Aim::Person(_) => "person",
            crate::interact::Aim::Thing(_) => "thing",
            crate::interact::Aim::Exit(_) => "exit",
            crate::interact::Aim::Foe(_) => "foe",
        });
        *tapped = LastTap(target, aim);
    }
    let walk = |nav: &NavGrid| match route.goal {
        // walk up to whoever or whatever was tapped, on the near side, even when they stand where nobody can
        // get right next to them (behind a counter)
        Some(Goal { aim: Aim::Person(_) | Aim::Thing(_), at }) => nav.route_near(feet, at, crate::interact::NEAR),
        Some(g) => nav.route(feet, g.at),
        None => nav.route(feet, target),
    };
    // pass other doors by rather than stepping through them; if that leaves no way, walk anyway
    let doors = targets.doors_but(route.goal);
    let mut points = walk(&nav.avoiding(&doors, crate::interact::DOOR_KEEP, feet));
    if points.is_empty() {
        points = walk(&nav);
    }
    route.points = points;
    route.points.reverse();
    route.stuck = 0.0;
}

fn walk(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mode: Res<State<Mode>>,
    player: Single<(&Transform, &mut Route, &mut Velocity), With<Player>>,
) {
    let (transform, mut route, mut velocity) = player.into_inner();
    if *mode.get() != Mode::Explore {
        velocity.linear = Vec2::ZERO;
        return;
    }
    let key = |a: KeyCode, b: KeyCode| keyboard.pressed(a) || keyboard.pressed(b);
    let axis = |neg: bool, pos: bool| (pos as i32 - neg as i32) as f32;
    let keys = Vec2::new(
        axis(
            key(KeyCode::KeyA, KeyCode::ArrowLeft),
            key(KeyCode::KeyD, KeyCode::ArrowRight),
        ),
        axis(
            key(KeyCode::KeyS, KeyCode::ArrowDown),
            key(KeyCode::KeyW, KeyCode::ArrowUp),
        ),
    );
    if keys != Vec2::ZERO {
        route.points.clear();
        velocity.linear = keys.normalize() * WALKING_SPEED;
        return;
    }

    let feet = transform.translation.truncate() + FEET;
    while route
        .points
        .last()
        .is_some_and(|p| p.distance(feet) <= ARRIVED)
    {
        route.points.pop();
    }
    let Some(&next) = route.points.last() else {
        velocity.linear = Vec2::ZERO;
        return;
    };
    let dt = time.delta_secs();
    // slow down for the last step so the hero doesn't overshoot it
    let speed = WALKING_SPEED.min(next.distance(feet) / dt.max(1e-3));
    let wanted = (next - feet).normalize() * speed;
    // walking into something: the body moved much less than asked last frame
    let moving = velocity.linear.length();
    if moving > 0.0 && moving < speed * 0.25 {
        route.stuck += dt;
    } else {
        route.stuck = 0.0;
    }
    if route.stuck > STUCK_SECONDS {
        route.points.clear();
        velocity.linear = Vec2::ZERO;
        return;
    }
    velocity.linear = wanted;
}

#[allow(clippy::too_many_arguments)]
fn animate(
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut walk_layout: Local<Option<Handle<TextureAtlasLayout>>>,
    story: Res<crate::story::Story>,
    current: Res<crate::map::CurrentMap>,
    player: Single<(&Velocity, &Children, &Transform), With<Player>>,
    mut sprites: Query<(&mut Pose, &mut Sprite)>,
) {
    let (velocity, children, at) = player.into_inner();
    let hiding = story.hiding(&current.name, at.translation.truncate() + FEET);
    let velocity = velocity.linear;
    for &child in children {
        let Ok((mut pose, mut sprite)) = sprites.get_mut(child) else {
            continue;
        };
        if velocity.length() > 1.0 {
            pose.dir = crate::follow::direction(velocity);
            pose.walked += time.delta_secs();
        } else {
            pose.walked = 0.0;
            if hiding {
                pose.dir = "north-west"; // peeping at the door
            }
        }
        let (dir, walked) = (pose.dir, pose.walked);
        crate::follow::show(SPRITES, dir, walked, &mut pose.shown, &mut sprite, &asset_server, &mut layouts, &mut walk_layout);
    }
}
