//! For browser tests only: with `#test` at the end of the address, the game writes where things are to local
//! storage ("beyond-the-wyrmwood/test") a few times a second, so a test can tap on people and doors.

use crate::Mode;
use crate::map::CurrentMap;
use crate::player::{FEET, Player};
use crate::screen::GameCamera;
use crate::story::Story;
use bevy::prelude::*;

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        if enabled() {
            app.add_systems(Update, write);
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn enabled() -> bool {
    web_sys::window().and_then(|w| w.location().hash().ok()).is_some_and(|h| h == "#test")
}

#[cfg(not(target_arch = "wasm32"))]
fn enabled() -> bool {
    false
}

#[allow(clippy::too_many_arguments)]
fn write(
    time: Res<Time>,
    mut since: Local<f32>,
    current: Res<CurrentMap>,
    mode: Res<State<Mode>>,
    story: Res<Story>,
    player: Single<&Transform, With<Player>>,
    camera: Single<(&Camera, &GlobalTransform), With<GameCamera>>,
    view: Res<crate::ui::View>,
    talk: Res<crate::talk::Talk>,
    battle: Res<crate::battle::Battle>,
    foes: Query<&crate::map::Foe>,
    tapped: Res<crate::player::LastTap>,
) {
    *since += time.delta_secs();
    if *since < 0.2 {
        return;
    }
    *since = 0.0;
    let (camera, cam) = *camera;
    let Some(rect) = camera.logical_viewport_rect() else {
        return;
    };
    let feet = player.translation.truncate() + FEET;
    let r = battle.readout();
    let c = cam.translation();
    let foes: Vec<String> = foes.iter().map(|f| format!(r#"["{}",{},{}]"#, f.id, f.feet.x, f.feet.y)).collect();
    let text = format!(
        r#"{{"map":"{}","mode":"{:?}","feet":[{},{}],"cam":[{},{}],"view":[{},{}],"rect":[{},{},{},{}],"hp":{},"gold":{},"xp":{},"level":{},"objective":"{}","choice":{},"danger":{},"focus":{},"waiting":{},"hero":{:?},"class":"{}","heroes":{},"foes":[{}],"tap":[{},{},"{}"],"flags":{:?}}}"#,
        current.name, mode.get(), feet.x, feet.y, c.x, c.y, view.w, view.h,
        rect.min.x, rect.min.y, rect.max.x, rect.max.y, story.hp, story.gold, story.xp, story.level(), story.objective,
        talk.choosing(),
        r.danger,
        r.focus,
        r.waiting,
        r.hero,
        r.class,
        r.heroes,
        foes.join(","),
        tapped.0.x,
        tapped.0.y,
        tapped.1,
        story.flags.iter().collect::<Vec<_>>()
    );
    #[cfg(target_arch = "wasm32")]
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = s.set_item("beyond-the-wyrmwood/test", &text);
    }
    let _ = text;
}
