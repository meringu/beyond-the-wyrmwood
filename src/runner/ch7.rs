//! The Iron Door: past the Warden's thorns, the night clearing, the grey door in the cliff with its blinking lights,
//! the hiding bush, and the Curators who come out of the door and say what is going to happen to Hearthvale.

use super::{Area, Is, Run, Target};
use bevy::prelude::Vec2;

pub const AREA: Area = Area {
    name: "ch7",
    play,
    goals: &[
        ("Follow the trail on, east past the stones", Target::Door("wyrmwood", "tangle")),
        ("Look at the grey door in the cliff", Target::Look("irondoor", "iron_door")),
        ("Hide in the bush", Target::Look("irondoor", "hiding_bush")),
        ("Stay down and listen", Target::Look("irondoor", "hiding_bush")),
    ],
    bosses: &[],
    speakers: &[("Curator", &["curator"]), ("Curator Guard", &["guard_1", "guard_2"])],
    mentions: &[("Iron Door", Is::Map("irondoor")), ("Curator", Is::Person("curator")),
        ("Warden", Is::Foe("warden")),
        ("Purging", Is::Word),
        ("Guard", Is::Word),],
};

/// The hero and Pip, hiding, are on open ground, no taller than the bush, and the bush stands between each of them
/// and every Curator.
fn hidden_behind_the_bush(story: &crate::story::Story) -> bool {
    let map = crate::map::get("irondoor");
    let bush = map.objects.iter().find(|o| o.name == "hiding_bush").unwrap();
    let me = Vec2::from_array(story.position) + crate::player::FEET;
    let mut nav = crate::nav::NavGrid::for_size(Vec2::new(map.width, map.height));
    crate::map::block(map, &mut nav, &|_| true);
    let in_bush = |p: Vec2| p.x > bush.x && p.x < bush.x + bush.w && p.y > bush.y && p.y < bush.y + bush.h;
    story.hiding("irondoor", me)
        && [me, Vec2::from(crate::story::PIP_HIDES_AT)].iter().all(|p| {
            nav.walkable(nav.cell_at(*p))
                && p.y + 26.0 < bush.y + bush.h
                && map.people.iter().filter(|c| ["curator", "guard_1", "guard_2"].contains(&c.name.as_str())).all(|c| {
                    (0..=100).any(|i| in_bush(p.lerp(Vec2::new(c.x, c.y), i as f32 / 100.0)))
                })
        })
}

fn play(r: &mut Run) {
    // home again, out by the south road to the stones: the thorns that held the trail shut have gone grey
    r.go("cottage_blue").go("south").on("wyrmwood").goal("Follow the trail on, east past the stones");
    r.look("tangle").said("gone grey").pip(true);
    // the clearing: a reload there stays there; nobody stands by the door yet; the bush is only a bush
    r.go("tangle").on("irondoor").said("The only light is teal").has(&["door_seen"]).pip(true).checkpoint("irondoor");
    r.goal("Look at the grey door in the cliff").reload().on("irondoor");
    // back the way you came: the trail is open both ways
    r.go("tangle").on("wyrmwood").go("tangle").on("irondoor");
    r.present("irondoor", "curator", false).present("irondoor", "guard_1", false).present("irondoor", "guard_2", false);
    r.look("hiding_bush").said("You don't need to yet");
    r.look("iron_door").said("Don't touch it").has(&["door_watched"]).goal("Hide in the bush").checkpoint("door-open");
    r.look("iron_door").said("The bush!");
    r.reload().on("irondoor").goal("Hide in the bush");
    // the bush: the door opens and the Curators come out (a reload there still finds them), then they say what they
    // mean to do and go down the trail; the door shuts
    r.look("hiding_bush").said("The door grinds open").has(&["curators_out"]).lacks(&["ch7_done"]).present("irondoor", "door_open", true);
    r.goal("Stay down and listen (the bush)").present("irondoor", "curator", true).present("irondoor", "guard_1", true);
    r.present("irondoor", "guard_2", true).expect("hero and Pip hide behind the bush", hidden_behind_the_bush);
    r.checkpoint("curators-out");
    r.reload().on("irondoor").present("irondoor", "curator", true).goal("Stay down and listen (the bush)");
    r.expect("still hidden after a reload, the Curators still out", hidden_behind_the_bush).pip(true);
    // wander off to the door and back: every look and talk still works, and the listening is from behind the bush
    r.look("iron_door").said("The bush!").reload().on("irondoor").present("irondoor", "curator", true);
    r.look("hiding_bush").said("Proceed with purging").has(&["ch7_done"]);
    r.expect("hidden while they talk", hidden_behind_the_bush);
    r.present("irondoor", "curator", false).present("irondoor", "guard_1", false).present("irondoor", "guard_2", false);
    r.goal("Hurry home through the Wyrmwood (the trail west)").pip(true).checkpoint("irondoor-end");
    r.look("iron_door").said("settle back").look("hiding_bush").said("still bent");
    r.reload().on("irondoor").has(&["ch7_done"]);
}
