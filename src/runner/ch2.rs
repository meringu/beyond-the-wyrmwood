//! Hearthvale Fields: Bess and the vet, Whiskers and the Scarecrow, the sage for dinner
//! (what tools/playtest.cjs walked as its second segment).

use super::{Area, Boss, Is, Run, Target};

pub const AREA: Area = Area {
    name: "ch2",
    play,
    goals: &[
        ("Ask Farmer Dunn about Bess", Target::Talk("hearthvale", &["farmer"])),
        ("Find the vet in the Fields", Target::Talk("fields", &["vet"])),
        ("Find Whiskers in the crop field", Target::Fight("fields", &["scarecrow"])),
        ("Bring Whiskers back to the vet", Target::Talk("fields", &["vet"])),
        ("Ask the vet about Bess", Target::Talk("fields", &["vet"])),
        ("Give Bess the tonic", Target::Look("hearthvale", "cow")),
        ("Pick wild sage in the Fields", Target::Talk("fields", &["sage_1", "sage_2", "sage_3"])),
        ("Take the sage to Mum", Target::Talk("inn", &["hilde"])),
    ],
    bosses: &[Boss { fight: "scarecrow", map: "fields", remains: None, leaves: "falls apart" }],
    speakers: &[("Vet Hollis", &["vet"])],
    mentions: &[
        ("Fields", Is::Map("fields")),
        ("Vet Hollis", Is::Person("vet")),
        ("Hollis", Is::Person("vet")),
        ("Whiskers", Is::Person("whiskers")),
        ("Specimen", Is::Word),
    ],
};

fn play(r: &mut Run) {
    r.talk("farmer").said("She's gone off her hay").goal("Find the vet in the Fields (east road)");
    r.go("east_road").on("fields").said("Hearthvale Fields").pip(true).checkpoint("fields");
    r.look("signpost").look("barn").look("cow").look("vet_cottage").look("hay_bale");
    // crows by the road, sage in the meadow and its rats
    r.fight("crows_road").talk("sage_1").said("(1 of 3)").fight("rats_meadow").talk("sage_2").said("(2 of 3)");
    r.present("fields", "sage_1", false);
    // the vet and his cat
    r.talk("vet").said("Whiskers is missing").goal("Find Whiskers in the crop field (south of the road)");
    r.fight("crows_crops").checkpoint("scarecrow");
    r.fight("scarecrow").said("falls apart").said("WHISKERS").goal("Bring Whiskers back to the vet");
    r.present("fields", "whiskers", false).checkpoint("scarecrow-beaten");
    r.talk("vet").present("fields", "whiskers", true).has(&["whiskers_home", "tonic"]);
    r.talk("whiskers").said("four ears");
    r.goal("Give Bess the tonic (the paddock in town)");
    // the last sage by the pasture, then Bess and Mum
    r.fight("pasture").talk("sage_3").said("That's three");
    r.go("east_road").look("cow").said("She's mooing!").has(&["bess_cured"]).goal("Take the sage to Mum (the inn)");
    r.travel("inn").talk("hilde").said("Sage! Three bunches!").has(&["herbs_done", "ch2_done"]);
    r.said("I need ten boar rumps").goal("Find Rook's camp in Boarback Woods (east of the Fields)").checkpoint("fields-done");
}
