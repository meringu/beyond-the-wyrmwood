//! The Vats: down the Undercroft's second hatch into the cloning tanks, two coolant valves that hold down the shutter to
//! row nine, the next you and the next Dad asleep in it, Hilde in the third tank from the bright one, the Thirty-Seven
//! (everyone who was ever reset) out of the drain, and Hilde awake; then the lift up to the Archive.

use super::{Area, Boss, Is, Run, Target};

pub const AREA: Area = Area {
    name: "ch12",
    play,
    goals: &[
        ("Find the shutter to row nine", Target::Look("vats", "shutter")),
        ("Shut the two coolant valves", Target::Look("vats", "valve_west")),
        ("Shut the other coolant valve (the east", Target::Look("vats", "valve_east")),
        ("Shut the other coolant valve (the west", Target::Look("vats", "valve_west")),
        ("Go through to row nine", Target::Door("vats", "row_nine")),
        ("Find Mum's tank", Target::Look("row_nine", "vat_hilde")),
        ("Get past the Thirty-Seven", Target::Fight("row_nine", &["thirty_seven"])),
        ("Open Mum's tank", Target::Look("row_nine", "vat_hilde")),
        ("Talk to Mum (row nine)", Target::Talk("row_nine", &["hilde_row"])),
        ("Look at the lift", Target::Look("row_nine", "lift")),
        ("More of the story is on its way", Target::Done),
    ],
    bosses: &[Boss { fight: "thirty_seven", map: "row_nine", remains: None, leaves: "slides away down the drain" }],
    speakers: &[("Seven", &["seven_vats", "seven_row"]), ("Hilde", &["hilde_row"])],
    mentions: &[
        ("Vats", Is::Map("vats")),
        ("Archive", Is::Absent("the next area: the lift has a button for it")),
        ("Dunns", Is::Word),
        ("That", Is::Word),
        ("All", Is::Word),
        ("Thirty-Seven", Is::Foe("thirty_seven")),
        ("The Thirty-Seven", Is::Foe("thirty_seven")),
    ],
};

fn play(r: &mut Run) {
    // down the second hatch, into the tanks; Seven has gone ahead
    r.on("undercroft").goal("Go down the hatch to the Vats (the north tunnel)");
    r.go("vats_ladder").on("vats").said("smells of salt water").said("two Dunns").has(&["vats_seen"]).pip(true);
    r.present("vats", "seven_vats", true).present("undercroft", "seven_door", false);
    r.goal("Find the shutter to row nine (the east wing)").checkpoint("vats");
    r.reload().on("vats").goal("Find the shutter to row nine (the east wing)");
    // what stands about
    r.look("vat_farmer").said("TEMPLATE F");
    r.look("vat_broken").said("let themselves out");
    r.look("specimen_cart").said("ARMS, SMITH, 3");
    r.look("terminal").said("ITERATION 39, GROWING");
    r.talk("seven_vats").said("sent soup").said("east wing");
    r.fight("vats_drones").said("asleep").foe("vats_drones", false);
    // the shutter is held down by both lines
    r.present("vats", "shutter_up", false);
    r.look("shutter").said("ACCESS WITHDRAWN").has(&["shutter_seen"]);
    r.goal("Shut the two coolant valves (one in each wing)").checkpoint("shutter");
    r.bump("row_nine").said("Both valves still hold it");
    // the west valve: tapping it with the clones there starts their fight, and then it turns
    r.look("valve_west").said("They have turned round").foe("vats_west", false).lacks(&["valve_west"]);
    r.reload().on("vats").foe("vats_west", false);
    r.present("vats", "valve_west_shut", false);
    r.look("valve_west").said("stops humming").said("other wing").has(&["valve_west"]).present("vats", "valve_west_shut", true);
    r.goal("Shut the other coolant valve (the east wing)").checkpoint("valve-west");
    r.look("shutter").said("the east one, still holds it");
    r.look("valve_west").said("cold and quiet");
    r.talk("seven_vats").said("Health and potions restored");
    r.fight("vats_east").said("slides off under the tanks");
    r.look("valve_east").said("The shutter rattles up").has(&["valve_east"]);
    r.present("vats", "valve_east_shut", true).present("vats", "shutter_up", true);
    r.goal("Go through to row nine (the open shutter, east wing)").checkpoint("shutter-up");
    r.reload().on("vats").present("vats", "shutter_up", true);
    // row nine
    r.go("row_nine").on("row_nine").said("lamp on").has(&["row_seen"]).pip(true);
    r.present("row_nine", "seven_row", true).present("vats", "seven_vats", false);
    r.present("row_nine", "hilde_row", false).foe("thirty_seven", false);
    r.goal("Find Mum's tank (third from the bright one)").checkpoint("row-nine");
    r.reload().on("row_nine");
    r.look("vat_bright").said("SUBJECT 39");
    r.look("vat_pip").said("mouth open");
    r.look("vat_bram").said("TEMPLATE B, 39");
    r.look("reset_terminal").said("NEXT: FAMILY");
    r.look("drain").said("breathing");
    r.look("lift").said("without Mum");
    r.talk("seven_row").said("Health and potions restored");
    // her tank is let out, and what was poured away comes up
    r.look("vat_hilde").said("SUBJECT H").said("Hands come up").has(&["drain_started"]).foe("thirty_seven", true);
    r.goal("Get past the Thirty-Seven (the drain in the floor)").checkpoint("thirty-seven");
    r.reload().on("row_nine").foe("thirty_seven", true);
    r.look("vat_hilde").said("going down, slowly");
    r.fight("thirty_seven").said("slides away down the drain").foe("thirty_seven", false);
    r.goal("Open Mum's tank (row nine)").checkpoint("thirty-seven-gone");
    r.reload().on("row_nine").foe("thirty_seven", false).present("row_nine", "tank_drained", false);
    r.look("drain").said("Nothing is breathing");
    // Mum
    r.look("vat_hilde").said("you catch her").has(&["hilde_free"]);
    r.present("row_nine", "hilde_row", true).present("row_nine", "tank_drained", true);
    r.goal("Talk to Mum (row nine)").checkpoint("hilde-free");
    r.reload().on("row_nine").present("row_nine", "hilde_row", true);
    r.talk("seven_row").said("helps them remember");
    r.talk("hilde_row").said("what goes in it").said("Where's your father").said("on a shelf").has(&["hilde_met"]);
    r.talk("hilde_row").said("It was carrots");
    r.talk("seven_row").said("She said thank you");
    r.look("reset_terminal").said("STOPPED AT 74");
    r.goal("Look at the lift (the east end of row nine)").checkpoint("hilde");
    r.look("lift").said("ARCHIVE, SURFACE").has(&["ch12_done"]).present("row_nine", "lift_open", true);
    r.goal("More of the story is on its way (up the lift to the Archive)").checkpoint("vats-end");
    r.reload().on("row_nine").present("row_nine", "lift_open", true);
    r.look("lift").said("not yet");
    // and back up to the camp, both ways
    r.travel("undercroft").on("undercroft");
    r.talk("elder").said("came back with your mother");
    r.travel("row_nine").on("row_nine");
}
