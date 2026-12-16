//! The Archive of Iterations: up the lift from the Vats to every Hearthvale there has been. Three logs of earlier Brams,
//! each getting further; two more in crates; Captain Vess, who lets you look and then doesn't let you leave; Dad's log.

use super::{Area, Boss, Is, Run, Target};

pub const AREA: Area = Area {
    name: "ch13",
    play,
    goals: &[
        ("Play the logs of the old towns", Target::Look("archive", "log_1")),
        ("Talk to Captain Vess", Target::Talk("archive", &["vess_waits"])),
        ("Get past Captain Vess", Target::Fight("archive", &["vess"])),
        ("Play Dad's log", Target::Look("archive", "dad_shelf")),
        ("Open the lift to the surface", Target::Look("archive", "lift_up")),
        ("Go up in the lift", Target::Door("archive", "surface_lift")),
    ],
    bosses: &[Boss { fight: "vess", map: "archive", remains: None, leaves: "walks away between the shelves" }],
    speakers: &[("Seven", &["seven_arch", "seven_vess", "seven_shelf"]), ("Hilde", &["hilde_arch", "hilde_vess", "hilde_shelf"]), ("Captain Vess", &["vess_waits"])],
    mentions: &[("Archive", Is::Map("archive")), ("Captain Vess", Is::Foe("vess")), ("Rewrite", Is::Flag("rewrite")), ("Thirty-eight", Is::Word)],
};

fn play(r: &mut Run) {
    r.go("archive_lift").on("archive").said("Every cube is a log").has(&["archive_seen"]).pip(true);
    r.present("archive", "hilde_arch", true).present("archive", "seven_arch", true).present("row_nine", "hilde_row", false);
    r.goal("Play the logs of the old towns (0 of 3)").checkpoint("archive");
    r.reload().on("archive");
    // Vess lets you look; the way out and Dad's shelf are behind him
    r.talk("vess_waits").said("Play the logs, by all means").lacks(&["vess_met"]);
    r.look("dad_shelf").said("stays between you and the shelf").lacks(&["dad_log"]);
    r.look("lift_up").said("captain's badge");
    r.look("archive_terminal").said("LOGS WATCHED: NONE");
    r.talk("hilde_arch").said("when you find him");
    // the three logs, and what they teach
    r.pick(&["Tough Skin"]).look("log_1").said("takes one step in").has(&["log_1", "perk_tough"]).said("Quick Start");
    r.goal("Play the logs of the old towns (1 of 3)");
    r.look("log_1").said("takes one step into");
    r.fight("sentries_west").said("Librarians").foe("sentries_west", false);
    r.look("log_2").said("B on the dead tree").has(&["log_2"]).lacks(&["rewrite"]).checkpoint("log-two");
    r.look("log_4").said("Elder Nine").has(&["log_4"]);
    r.fight("sentries_east").said("shhh").foe("sentries_east", false);
    r.look("log_5").said("Best of three").has(&["log_5"]);
    r.look("log_3").said("send the child").said("learned to Rewrite").has(&["log_3", "rewrite"]);
    r.goal("Talk to Captain Vess (the lift at the east end)");
    r.talk("seven_vess").said("Health and potions restored").talk("hilde_vess").said("never once told me").checkpoint("logs");
    r.reload().on("archive").has(&["rewrite"]);
    // Vess
    r.talk("vess_waits").said("I burned the town").has(&["vess_met", "vess"]);
    r.said("walks away between the shelves").foe("vess", false).present("archive", "vess_waits", false);
    r.goal("Play Dad's log (the shelf with the gold light)").checkpoint("vess-gone");
    r.reload().on("archive").present("archive", "hilde_shelf", true).present("archive", "hilde_arch", false);
    r.talk("hilde_shelf").said("hands are shaking").talk("seven_shelf").said("gold light");
    r.look("lift_up").said("still on its shelf").lacks(&["ch13_done"]);
    // Dad
    r.look("dad_shelf").said("best thing about us").said("blue jug").has(&["dad_log"]).present("archive", "dad_shelf_bare", true);
    r.look("dad_shelf").said("empty shelf").talk("hilde_shelf").said("apron pocket").talk("seven_shelf").said("Health and potions restored");
    r.goal("Open the lift to the surface (the east end)").checkpoint("dad-log");
    r.look("lift_up").said("cold air").has(&["ch13_done"]).present("archive", "lift_up_open", true);
    r.goal("Go up in the lift (the east end)").checkpoint("archive-end");
    r.reload().on("archive").present("archive", "lift_up_open", true);
    r.travel("undercroft").on("undercroft").travel("archive").on("archive");
}
