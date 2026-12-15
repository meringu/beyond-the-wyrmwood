//! Millrun River: the letter, Oswin and the still river, the bank, Old Snapper, home from the west
//! (what tools/playtest.cjs walked as its fourth segment).

use super::{Area, Boss, Is, Run, Target};

pub const AREA: Area = Area {
    name: "ch4",
    play,
    goals: &[
        ("Ask Mum what needs doing", Target::Talk("inn", &["hilde"])),
        ("Take the letter to the mill", Target::Talk("mill", &["oswin"])),
        ("Clear the crabs off Oswin's bank", Target::Fight("river", &["crabs_bank", "eels_reeds", "crabs_shallows"])),
        ("Beat Old Snapper on the bridge", Target::Fight("river", &["snapper"])),
        ("Tell Oswin the bridge is clear", Target::Talk("mill", &["oswin"])),
        ("Take the flour to Mum", Target::Talk("inn", &["hilde"])),
    ],
    bosses: &[Boss { fight: "snapper", map: "river", remains: None, leaves: "slides into the water" }],
    speakers: &[("Oswin", &["oswin"])],
    mentions: &[
        ("Millrun", Is::Map("river")),
        ("Oswin", Is::Person("oswin")),
        ("Old Snapper", Is::Foe("snapper")),
        ("Snapper", Is::Foe("snapper")),
        ("Tamsin", Is::Absent("the letter's name: there's no Tamsin, Oswin says, and the mill's marks say T")),
        ("Tamsin Reed", Is::Absent("the letter's name: there's no Tamsin, Oswin says")),
        ("Reed", Is::Absent("the letter's name")),
        ("Happy", Is::Word),
    ],
};

fn play(r: &mut Run) {
    // the west road is out (Mum said go round), so east through the Fields and the woods
    r.go("inn").bump("west").said("Your mum said go round");
    r.travel("river").said("Not a ripple").goal("Take the letter to the mill (east, past Rook's camp)");
    r.moving("river", "wheel", false).flowing("river", false).checkpoint("river");
    r.go("mill").checkpoint("mill").talk("oswin").said("Three days back the river stopped");
    r.goal("Clear the crabs off Oswin's bank (0 of 3)").moving("mill", "millstone", false);
    r.look("marks").said("a 'T' by some").look("millstone").said("sit still").look("sacks").look("bed");
    r.go("mill").look("wheel").said("stopped dead").look("bridge").said("sitting on the bridge");
    r.look("signpost").look("rowboat").look("reeds");
    // the bank (the third fight reaches level 6: the other upgrade), then Old Snapper on the bridge
    r.fight("eels_reeds").fight("crabs_bank").fight("crabs_shallows").said("That's the bank clear");
    r.goal("Beat Old Snapper on the bridge").checkpoint("snapper");
    r.expect("both upgrades at level 6", |s| s.level() >= 6 && s.upgrades().len() == 2);
    r.fight("snapper").said("slides into the water").said("starts to flow again");
    r.moving("river", "wheel", true).flowing("river", true).moving("mill", "millstone", true);
    r.goal("Tell Oswin the bridge is clear (the mill)").checkpoint("snapper-beaten");
    r.look("wheel").said("The wheel turns.").look("bridge").said("Number 38");
    // the flour, the eels by the pond, then home over the bridge, east
    r.go("mill").talk("oswin").said("East to Hearthvale").has(&["flour"]).look("millstone").said("grind away");
    r.go("mill").fight("eels_pond").goal("Take the flour to Mum (the inn)");
    r.go("west").on("hearthvale").said("Hearthvale's west gate").has(&["loop_seen"]);
    // a reload, and the west road still goes to the Millrun, where the wheel still turns (Henry 2026-12-15)
    r.reload().go("west").on("river").moving("river", "wheel", true).flowing("river", true).go("west");
    r.travel("inn").talk("hilde").said("Flour! Two whole sacks.").has(&["ch4_done", "spit"]);
    r.goal("See Smith Harl about the spit (the smithy)").checkpoint("river-done");
}
