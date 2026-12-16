//! The Surface: out of the hatch under a real sky, a trail past frost things to the Spire's door, the dome from
//! outside, and the stones the first humans piled up (the hidden ending needs them).

use super::{Area, Boss, Is, Run, Target};

pub const AREA: Area = Area {
    name: "ch14",
    play,
    goals: &[
        ("Follow the trail to the Spire", Target::Fight("surface", &["frost_big"])),
        ("Open the Spire's door", Target::Look("surface", "spire_door")),
        ("Go into the Spire", Target::Door("surface", "spire_gate")),
    ],
    bosses: &[Boss { fight: "frost_big", map: "surface", remains: None, leaves: "digs itself down into the frost" }],
    speakers: &[("Seven", &["seven_frost", "seven_spire"]), ("Hilde", &["hilde_frost", "hilde_spire"])],
    mentions: &[("Spire", Is::Map("spire")), ("Surface", Is::Map("surface"))],
};

fn play(r: &mut Run) {
    r.go("surface_lift").on("surface").said("There are two moons in it").said("only the Director can open the dome");
    r.has(&["surface_seen"]).pip(true).present("surface", "hilde_frost", true).present("archive", "hilde_shelf", false);
    r.goal("Follow the trail to the Spire (the white tower, north-east)").checkpoint("surface");
    r.reload().on("surface");
    r.talk("hilde_frost").said("Wrap up").talk("seven_frost").said("Health and potions restored");
    r.look("dome_out").said("That's Hearthvale");
    r.look("spire_door").said("can't reach it").lacks(&["ch14_done"]);
    r.fight("frost_pair").said("miss boars").foe("frost_pair", false);
    r.look("cairn").said("They went that way").has(&["cairn"]);
    r.fight("frost_pack").said("checking all frost").foe("frost_pack", false);
    r.talk("seven_frost").said("Something big is asleep").checkpoint("frost");
    r.fight("frost_big").said("digs itself down").foe("frost_big", false).present("surface", "hilde_frost", false);
    r.goal("Open the Spire's door (north-east)").checkpoint("frost-big-gone");
    r.reload().on("surface").present("surface", "hilde_spire", true);
    r.talk("hilde_spire").said("Try it on the door").talk("seven_spire").said("Elder Nine will want the flask back");
    r.look("spire_door").said("warm white light").has(&["ch14_done"]).present("surface", "spire_door_open", true);
    r.goal("Go into the Spire (the white tower, north-east)").talk("hilde_spire").said("right behind you").checkpoint("surface-end");
    r.reload().on("surface").present("surface", "spire_door_open", true);
    r.travel("archive").on("archive").travel("surface").on("surface");
}
