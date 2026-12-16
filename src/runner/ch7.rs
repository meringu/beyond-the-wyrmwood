//! The Iron Door: past the Warden's thorns, the night clearing, the grey door in the cliff with its blinking lights,
//! the hiding bush, and the Curators who come out of the door and say what is going to happen to Hearthvale.

use super::{Area, Is, Run, Target};

pub const AREA: Area = Area {
    name: "ch7",
    play,
    goals: &[
        ("Follow the trail on, east past the stones", Target::Door("wyrmwood", "tangle")),
        ("Look at the grey door in the cliff", Target::Look("irondoor", "iron_door")),
        ("Hide in the bush", Target::Look("irondoor", "hiding_bush")),
        ("Stay down and listen", Target::Look("irondoor", "hiding_bush")),
        ("More of the story is on its way", Target::Done),
    ],
    bosses: &[],
    speakers: &[("Curator", &["curator"]), ("Curator Guard", &["guard_1", "guard_2"])],
    mentions: &[("Iron Door", Is::Map("irondoor")), ("Curator", Is::Person("curator")),
        ("Warden", Is::Foe("warden")),
        ("Purging", Is::Word),
        ("Guard", Is::Word),],
};

fn play(r: &mut Run) {
    // home again, out by the south road to the stones: the thorns that held the trail shut have gone grey
    r.go("cottage_blue").go("south").on("wyrmwood").goal("Follow the trail on, east past the stones");
    r.look("tangle").said("gone grey and brittle").pip(true);
    // the clearing: a reload there stays there; nobody stands by the door yet; the bush is only a bush
    r.go("tangle").on("irondoor").said("The only light is teal").has(&["door_seen"]).pip(true).checkpoint("irondoor");
    r.goal("Look at the grey door in the cliff").reload().on("irondoor");
    r.present("irondoor", "curator", false).present("irondoor", "guard_1", false).present("irondoor", "guard_2", false);
    r.look("hiding_bush").said("You don't need to yet");
    r.look("iron_door").said("Don't touch it").has(&["door_watched"]).goal("Hide in the bush").checkpoint("door-open");
    r.look("iron_door").said("The bush!");
    r.reload().on("irondoor").goal("Hide in the bush");
    // the bush: the door opens and the Curators come out (a reload there still finds them), then they say what they
    // mean to do and go down the trail; the door shuts
    r.look("hiding_bush").said("The door grinds open").has(&["curators_out"]).lacks(&["ch7_done"]);
    r.goal("Stay down and listen (the bush)").present("irondoor", "curator", true).present("irondoor", "guard_1", true);
    r.present("irondoor", "guard_2", true).checkpoint("curators-out");
    r.look("iron_door").said("The bush!");
    r.reload().on("irondoor").present("irondoor", "curator", true).goal("Stay down and listen (the bush)");
    r.look("hiding_bush").said("Proceed with purging").has(&["ch7_done"]);
    r.present("irondoor", "curator", false).present("irondoor", "guard_1", false).present("irondoor", "guard_2", false);
    r.goal("More of the story is on its way").pip(true).checkpoint("irondoor-end");
    r.look("iron_door").said("settle back").look("hiding_bush").said("still bent");
    r.reload().on("irondoor").has(&["ch7_done"]);
    // back the way you came: the trail is open both ways
    r.go("tangle").on("wyrmwood").go("tangle").on("irondoor");
}
