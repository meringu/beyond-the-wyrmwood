//! Hearthvale: the first morning, the naming, the dummy, the rats in the cellar, Pip at the gate
//! (what tools/playtest.cjs walked as its first segment).

use super::{Area, Boss, Is, Run, Target};

pub const AREA: Area = Area {
    name: "ch1",
    play,
    goals: &[
        ("See Elder Wenna at her lodge", Target::Talk("lodge", &["wenna"])),
        ("Beat the training dummy", Target::Look("hearthvale", "training_dummy")),
        ("Read the quest board", Target::Look("hearthvale", "quest_board")),
        ("Ask Mum about the rats", Target::Talk("inn", &["hilde"])),
        ("Clear the rats from the inn's cellar", Target::Fight("cellar", &["rats_1", "rats_2", "rat_king"])),
        ("Tell Mum the cellar is clear", Target::Talk("inn", &["hilde"])),
        ("Meet Pip at the east end of the street", Target::Talk("hearthvale", &["pip_gate"])),
    ],
    bosses: &[Boss { fight: "rat_king", map: "cellar", remains: None, leaves: "bolts into its hole" }],
    speakers: &[
        ("Bram", &["bram", "bram_feast"]),
        ("Hilde", &["hilde"]),
        ("Elder Wenna", &["wenna"]),
        ("Mayor Gorrin", &["gorrin", "gorrin_feast"]),
        ("Smith Harl", &["smith", "smith_feast"]),
        ("Farmer Dunn", &["farmer", "farmer_feast"]),
        ("Guard", &["guard", "guard_north"]),
        ("Pip", &["pip", "pip_gate"]),
    ],
    mentions: &[
        ("Hearthvale", Is::Map("hearthvale")),
        ("Pip", Is::Person("pip")),
        ("Bram", Is::Person("bram")),
        ("Dad", Is::Person("bram")),
        ("Hilde", Is::Person("hilde")),
        ("Mum", Is::Person("hilde")),
        ("Elder", Is::Person("wenna")),
        ("Elder Wenna", Is::Person("wenna")),
        ("Wenna", Is::Person("wenna")),
        ("Mayor", Is::Person("gorrin")),
        ("Mayor Gorrin", Is::Person("gorrin")),
        ("Gorrin", Is::Person("gorrin")),
        ("Smith Harl", Is::Person("smith")),
        ("Harl", Is::Person("smith")),
        ("Farmer Dunn", Is::Person("farmer")),
        ("Dunn", Is::Person("farmer")),
        ("Bess", Is::Thing("hearthvale", "cow")),
        ("Rat King", Is::Foe("rat_king")),
        ("Ordinary Human Customs", Is::Thing("hall", "bookshelf")),
        ("Wyrmwood", Is::Absent("south of town, past the teepees: the signpost points there; no road yet")),
        ("Test", Is::Word),
        ("Destiny", Is::Word),
        ("Day", Is::Word),
        ("Smiling", Is::Word),
        ("When", Is::Word),
        ("Vol", Is::Word),
        ("Obviously", Is::Word),
        ("And", Is::Word),
        ("For", Is::Word),
        ("Fine", Is::Word),
        ("Good", Is::Word),
        ("Here", Is::Word),
        ("More", Is::Word),
        ("Not", Is::Word),
        ("This", Is::Word),
        ("Very", Is::Word),
        ("Underneath", Is::Word),
    ],
};

fn play(r: &mut Run) {
    // the first morning at home
    r.on("home").said("Up you get").goal("See Elder Wenna at her lodge (south-east)").checkpoint("start");
    r.look("chest").said("For emergencies").expect("Dad's 10 gold", |s| s.gold == 10);
    r.look("bed").look("fireplace");
    r.go("cottage_blue").on("hearthvale").talk("pip").said("naming day");
    r.bump("east_road").said("Nobody goes to the Fields alone");
    r.bump("north").said("The Old Mine is closed");
    r.bump("west").said("The bridge is out again");
    r.look("signpost").look("well").look("cow").look("market_stall").look("fire_pit");
    r.look("training_dummy").said("see her first").lacks(&["dummy"]);
    // named, tested, a class
    r.go("elders_lodge").checkpoint("lodge");
    r.pick(&["Rowan", "Stand firm", "Read up", "Look away", "Six eggs", "Answers", "{class}"]).talk("wenna");
    r.said("Rowan! Yes.").expect("a name and the class picked", |s| s.name == "Rowan" && s.class.is_some());
    r.goal("Beat the training dummy (west of the paddock)").look("cauldron").look("herb_rack");
    r.go("elders_lodge").checkpoint("named");
    // the dummy, the board, Mum
    r.look("training_dummy").has(&["dummy"]).said("Not bad").goal("Read the quest board in the square");
    r.look("quest_board").said("RAT IN THE CELLAR").goal("Ask Mum about the rats (the inn)");
    r.go("inn").talk("hilde").said("Rats! In my cellar!").goal("Clear the rats from the inn's cellar (the trapdoor)");
    r.checkpoint("rats-job");
    // the cellar
    r.go("cellar_ladder").said("old cheese").checkpoint("cellar");
    r.fight("rats_1").fight("rats_2").said("Full health, 3 potions").fight("rat_king").said("bolts into its hole");
    r.look("rat_hole").goal("Tell Mum the cellar is clear (the inn)");
    r.go("cellar_ladder").talk("hilde").said("A crown? On a rat?").goal("Meet Pip at the east end of the street");
    r.go("inn").present("hearthvale", "pip", false).present("hearthvale", "pip_gate", true);
    // Pip's house, then Pip at the gate
    r.go("cottage_red").checkpoint("pips-house").look("chest").said("Pip's diary").look("bed").go("cottage_red");
    r.talk("pip_gate").has(&["pip_joined", "herbs_quest"]).said("Pip joins you!");
    r.goal("Ask Farmer Dunn about Bess (by the paddock)").pip(true).checkpoint("pip-joined");
}
