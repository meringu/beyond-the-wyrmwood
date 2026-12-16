//! The Observation Ring: through the corridor's sealed door onto a long dark walkway with a window in the floor
//! onto the dome, drones on patrol, three consoles that tell what the town was for (the third sounds the alarm and
//! a big drone drops in front of the hatch), and the hatch down at the east end.

use super::{Area, Boss, Is, Run, Target};
use crate::story::Class;

pub const AREA: Area = Area {
    name: "ch10",
    play,
    goals: &[
        ("Go through the sealed door", Target::Door("corridor", "ring_door")),
        ("Look through the window", Target::Look("ring", "window")),
        ("Read the consoles", Target::Look("ring", "console_1")),
        ("Get past the drone at the hatch", Target::Fight("ring", &["sentry"])),
        ("Look at the hatch", Target::Look("ring", "hatch")),
        ("Go down the hatch (", Target::Door("ring", "under_hatch")),
    ],
    bosses: &[Boss { fight: "sentry", map: "ring", remains: Some("sentry_down"), leaves: "" }],
    speakers: &[],
    mentions: &[
        ("Subject", Is::Word),
        ("Template", Is::Word),
        ("Threshold Test", Is::Word),
        ("Vats", Is::Map("vats")),
    ],
};

fn play(r: &mut Run) {
    const GO: &str = "Go through the sealed door (the east end)";
    // the corridor's end door stands open once the squares are done, and the way through is the exit at its foot
    r.goal(GO).on("corridor").present("corridor", "sealed_door_open", true);
    r.go("ring_door").on("ring").said("long dark walkway").has(&["ring_seen"]).pip(true);
    r.goal("Look through the window (the glass in the floor)").checkpoint("ring");
    r.reload().on("ring").goal("Look through the window (the glass in the floor)");
    // nothing out of the sentry's hiding yet; the hatch is shut
    r.foe("sentry", false).foe("drones_west", true).foe("drones_east", true);
    r.present("ring", "sentry_down", false).present("ring", "hatch_open", false);
    r.look("hatch").said("NO SUBJECTS");
    r.look("planter").said("exactly the height");
    // the window: the whole lie at once (a cut-in), and the goal moves on
    r.look("window").said("size of a bowl").has(&["window_seen"]);
    r.goal("Read the consoles along the wall (the north wall)").checkpoint("window");
    r.look("window").said("Looking again");
    r.look("viewer").said("eyepiece is warm");
    r.reload().on("ring").has(&["window_seen"]);
    // the walkway's drones, optional
    r.fight("drones_west").said("humming").foe("drones_west", false);
    r.checkpoint("drones-west");
    r.fight("drones_east").said("settles").foe("drones_east", false);
    // the consoles, in any order: the last one sounds the alarm
    r.look("console_1").said("typed a name").has(&["console_1"]).lacks(&["alarm"]);
    r.look("console_1").said("nothing new");
    r.look("console_2").said("Thirty-seven reset").has(&["console_2"]).lacks(&["alarm"]);
    r.foe("sentry", false);
    r.checkpoint("consoles");
    r.look("console_3").said("Vats").said("polite").has(&["console_3", "alarm"]);
    r.foe("sentry", true);
    r.goal("Get past the drone at the hatch (the east end)").checkpoint("alarm");
    r.reload().on("ring").foe("sentry", true).goal("Get past the drone at the hatch (the east end)");
    r.look("hatch").said("hanging between");
    // the big drone: a fight, and it lies where it fell
    r.fight("sentry").said("hatch").foe("sentry", false);
    r.present("ring", "sentry_down", true).goal("Look at the hatch (the east end)").checkpoint("sentry-down");
    r.talk("sentry_down").said("lies on its side");
    r.reload().on("ring").present("ring", "sentry_down", true).foe("sentry", false);
    r.look("hatch").said("a cow").has(&["hatch_open", "ch10_done"]).present("ring", "hatch_open", true);
    r.goal("Go down the hatch (the east end)").checkpoint("ring-end");
    r.reload().on("ring").present("ring", "hatch_open", true).present("ring", "sentry_down", true);
    r.look("hatch").said("way down is the hatch");
    // the road back both ways
    r.go("ring_door").on("corridor").go("ring_door").on("ring");
    r.travel("irondoor").on("irondoor");
    r.travel("ring").on("ring");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The telescope shows the dome as the window does, if you try it first (Henry 2026-12-16: it did nothing).
    #[test]
    fn the_telescope_works_too() {
        let mut r = Run::at("ring", Class::Mage);
        r.look("viewer").said("It isn't").said("size of a bowl").has(&["window_seen"]);
        r.goal("Read the consoles along the wall (the north wall)");
    }

    /// A save made in the ring at any point loads back there, and the sentry is only there once the alarm has gone.
    #[test]
    fn the_sentry_comes_with_the_alarm() {
        for class in Class::ALL {
            let mut r = Run::at("consoles", class);
            r.foe("sentry", false);
            let mut r = Run::at("alarm", class);
            r.foe("sentry", true);
        }
    }
}
