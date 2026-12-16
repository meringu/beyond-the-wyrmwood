//! For browser tests only: with `#test` at the end of the address, the game writes where things are to local
//! storage ("beyond-the-wyrmwood/test") a few times a second, so a test can tap on people and doors. It also
//! takes one order at a time from "beyond-the-wyrmwood/do" while you are walking about (tools/playtest.cjs's smoke
//! test, which loads saved states and looks at them): `talk:<person>` (they turn to you, as on a tap),
//! `look:<thing>` or `fight:<foe>` on the map you are on, wherever you stand, and `load`: the game in slot 0, as if
//! the page were reloaded and Continued, without reloading it (seconds instead of a minute under a software GPU).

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
            app.add_systems(Update, (write, act));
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

/// Take an order from the smoke test ("talk:drone", "look:wheel", "fight:golem") and do it.
#[allow(clippy::too_many_arguments)]
fn act(
    mode: Res<State<Mode>>,
    mut story: ResMut<Story>,
    current: Res<CurrentMap>,
    player: Single<&Transform, With<Player>>,
    mut goto: MessageWriter<crate::map::GoTo>,
    people: Query<(&crate::map::Npc, &Children)>,
    mut bodies: Query<&mut Sprite, With<crate::map::Body>>,
    asset_server: Res<AssetServer>,
    mut talk: ResMut<crate::talk::StartTalk>,
    mut fight: MessageWriter<crate::battle::StartFight>,
    mut next: ResMut<NextState<Mode>>,
    mut loading: Local<(u32, Option<crate::save::SaveData>)>,
) {
    // a load may leave a fight (the smoke test looks at a fight's opening, then loads the next state)
    let fighting = *mode.get() == Mode::Battle;
    if *mode.get() != Mode::Explore && !fighting {
        return;
    }
    if loading.0 > 0 {
        // a few frames on, home is loaded: now the save
        loading.0 -= 1;
        if loading.0 == 0
            && let Some(data) = loading.1.take()
        {
            *story = data.story;
            let map = story.map.clone();
            goto.write(crate::map::GoTo { feet: Vec2::from_array(story.position) + FEET, map: map.clone() });
            // whatever the map has to say on arriving, as on Continue
            talk.0.extend(story.arrive(&map, ""));
        }
        return;
    }
    let Some(order) = take_order() else {
        return;
    };
    if fighting && order != "load" {
        warn!("test order {order:?} in a fight");
        return;
    }
    let feet = player.translation.truncate() + FEET;
    if order == "load" {
        // read now: going home saves over slot 0
        let Some(data) = crate::save::read(0) else {
            warn!("test order load: no save in slot 0");
            return;
        };
        *loading = (10, Some(data));
        // by way of the (foeless) home, so that stepping onto the save's spot never touches a foe of the map
        // being left, before it is cleared away
        goto.write(crate::map::GoTo { feet: Vec2::from_array(crate::map::get("home").spawn), map: "home".into() });
        next.set(Mode::Explore);
        return;
    }
    match order.split_once(':') {
        Some(("talk", who)) => {
            // they turn to face you, as when you walk up to them
            for (npc, children) in &people {
                if npc.name == who
                    && let Some(turned) = crate::map::face_towards(npc, feet)
                {
                    for &c in children {
                        if let Ok(mut sprite) = bodies.get_mut(c) {
                            sprite.image = asset_server.load(turned.clone());
                        }
                    }
                }
            }
            talk.0.extend(story.talk(who));
        }
        Some(("look", what)) => talk.0.extend(story.look(what, &current.name)),
        Some(("fight", id)) => {
            // the battle plugin opens the screen itself (setting the mode here too made it leave and re-enter
            // Battle a frame later, which clears the fight: the screenshot showed the map)
            fight.write(crate::battle::StartFight(id.to_string()));
        }
        Some(("end", id)) => {
            let id = crate::story::ENDINGS.iter().map(|e| e.0).find(|e| *e == id).expect("an ending");
            talk.0.push(crate::story::Step::End(id));
        }
        _ => warn!("unknown test order {order:?}"),
    }
}

#[cfg(target_arch = "wasm32")]
fn take_order() -> Option<String> {
    let s = web_sys::window()?.local_storage().ok()??;
    let order = s.get_item("beyond-the-wyrmwood/do").ok()??;
    let _ = s.remove_item("beyond-the-wyrmwood/do");
    Some(order)
}

#[cfg(not(target_arch = "wasm32"))]
fn take_order() -> Option<String> {
    None
}
