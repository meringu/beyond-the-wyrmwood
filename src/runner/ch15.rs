//! The Spire: a white hall, its guards, today's schedule, a pair of boots, and the Director at the end of it. The
//! Director offers you Hearthvale back; refused and beaten, it asks you what happens now. Three endings.

use super::{Area, Boss, Is, Run, Target};

pub const AREA: Area = Area {
    name: "ch15",
    play,
    goals: &[
        ("Talk to the Director", Target::Talk("spire", &["director_waits"])),
        ("Get past the Director", Target::Fight("spire", &["director"])),
        ("Tell the Director", Target::Talk("spire", &["director_sat"])),
        ("The end", Target::Done),
    ],
    bosses: &[Boss { fight: "director", map: "spire", remains: Some("director_sat"), leaves: "" }],
    speakers: &[
        ("Seven", &["seven_hall", "seven_end"]),
        ("Hilde", &["hilde_hall", "hilde_end"]),
        ("The Director", &["director_waits", "director_sat"]),
    ],
    mentions: &[("Director", Is::Foe("director"))],
};

fn play(r: &mut Run) {
    r.go("spire_gate").on("spire").said("One long white hall").has(&["spire_seen"]).pip(true);
    r.goal("Talk to the Director (the north end of the hall)").checkpoint("spire");
    r.reload().on("spire");
    r.talk("hilde_hall").said("right behind you").look("schedule").said("THE SUBJECT SAYS YES");
    r.fight("spire_guards_west").said("nearly bowed back").foe("spire_guards_west", false);
    r.talk("seven_hall").said("Health and potions restored");
    r.fight("spire_guards_east").said("wipe my feet").foe("spire_guards_east", false);
    r.talk("seven_hall").checkpoint("spire-hall");
    // the Director: the offer, refused
    r.pick(&["No."]).talk("director_waits").said("Thirty-eight times").said("No. It says here that you say yes");
    r.said("sits down on the step").has(&["director_met", "director"]).foe("director", false).present("spire", "director_sat", true);
    r.goal("Tell the Director what happens now (the north end of the hall)").checkpoint("director-beaten");
    r.reload().on("spire").present("spire", "hilde_end", true).present("spire", "hilde_hall", false);
    r.talk("hilde_end").said("You decide").talk("seven_end").said("flask");
    r.pick(&["Not yet."]).talk("director_sat").said("It never has");
    // the dome opened
    r.pick(&["Open the dome."]).talk("director_sat").said("What's over there?").has(&["seen_open"]);
    r.goal("The end (talk to the Director to choose again)").checkpoint("ending-open");
    r.reload().on("spire");
    // the hidden one, once the boots are found too
    r.look("boots_case").said("Spares").has(&["boots"]);
    r.pick(&["They never died out."]).talk("director_sat").said("They go and look").has(&["seen_free"]).checkpoint("ending-free");
    r.reload().on("spire").travel("surface").on("surface").travel("spire").on("spire");
}
