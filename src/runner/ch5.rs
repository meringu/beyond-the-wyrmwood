//! The Old Mine: the spit, the permit and the guard, Cobb and his pick, the deep mine and the golem, the feast,
//! the duel with Pip, Dad in private (what tools/playtest.cjs walked as its fifth segment).

use super::{Area, Boss, Is, Run, Target};

pub const AREA: Area = Area {
    name: "ch5",
    play,
    goals: &[
        ("See Smith Harl about the spit", Target::Talk("smithy", &["smith"])),
        ("Ask Mayor Gorrin to open the mine", Target::Talk("hall", &["gorrin"])),
        ("Show the guard your permit", Target::Talk("hearthvale", &["guard_north"])),
        ("Take the mine road north", Target::Door("hearthvale", "north")),
        ("Talk to the old miner", Target::Talk("mine_road", &["cobb"])),
        ("Find Cobb's pick", Target::Talk("mine", &["pick"])),
        ("Climb down the old shaft", Target::Door("mine", "shaft")),
        ("Find what clanks in the deep mine", Target::Fight("mine_deep", &["golem"])),
        ("Take the metal to Smith Harl", Target::Talk("smithy", &["smith"])),
        ("Go to the Harvest Feast", Target::Map("inn")),
        ("Meet Pip at the training dummy", Target::Look("hearthvale", "training_dummy")),
        ("Talk to Dad, in private", Target::Talk("home", &["bram"])),
    ],
    // the golem kneels where it fell, a maintenance drone with its hatch open
    bosses: &[Boss { fight: "golem", map: "mine_deep", remains: Some("drone"), leaves: "" }],
    speakers: &[("Cobb", &["cobb"])],
    mentions: &[
        ("Old Mine", Is::Map("mine")),
        ("Mine", Is::Map("mine")),
        ("Cobb", Is::Person("cobb")),
        ("Harvest Feast", Is::Flag("feast")),
        ("Harvest Tournament", Is::Foe("pip_duel")),
        ("The Management", Is::Absent("whoever signed the mine's notice: nobody remembers who shut the mine")),
    ],
};

fn play(r: &mut Run) {
    // Harl (iron in the mine), the closed road, the Mayor (a permit)
    r.go("inn").go("smithy").checkpoint("smithy").talk("smith").said("no iron left in the valley");
    r.goal("Ask Mayor Gorrin to open the mine (the hall)").look("forge").look("weapon_rack").look("anvil");
    r.go("smithy").bump("south").said("Underlined twice").bump("north").said("Unless you have a permit");
    r.go("mayors_hall").checkpoint("hall").talk("gorrin").said("a permit").has(&["permit"]);
    r.goal("Show the guard your permit (the north road)").look("bookshelf").look("desk");
    // the guard reads the permit, then up the north road
    r.go("mayors_hall").bump("north").said("reads the permit twice").has(&["permit_shown"]);
    r.goal("Take the mine road north (from the square)");
    r.go("north").on("mine_road").said("An old man stands by it").checkpoint("mine-road");
    r.goal("Talk to the old miner (outside the mine)").look("signpost").look("mine_cart").look("ore_rock");
    r.talk("cobb").said("Forty years?").goal("Find Cobb's pick (the mine's west gallery)");
    r.fight("slimes_road");
    // the mine: a reload there stays there (Henry 2026-12-15), the closed shaft, bats and the pick, slimes
    r.go("mine_mouth").said("Cold, dark and dripping").checkpoint("mine").reload().on("mine");
    r.bump("shaft").said("You'd need a pick");
    r.fight("bats_west").talk("pick").said("'C.C.'").present("mine", "pick", false);
    r.goal("Climb down the old shaft (the mine's north end)");
    r.look("notice").look("mine_cart").look("scrap").look("ore_rock").look("crate").fight("slimes_east");
    // the deep mine: a rest, the golem; what's left of it stays (Henry 2026-12-15: it vanished when talked to)
    r.go("shaft").on("mine_deep").said("It's the 38th").goal("Find what clanks in the deep mine").checkpoint("deep-mine");
    r.look("dome_wall").said("The golem won't let you near it");
    r.fight("bats_deep").look("bedroll").checkpoint("golem");
    r.fight("golem").said("sinks to its knees").has(&["metal"]).foe("golem", false).present("mine_deep", "drone", true);
    r.goal("Take the metal to Smith Harl (the smithy)").checkpoint("golem-beaten");
    r.talk("drone").said("MAINTENANCE UNIT M-4").present("mine_deep", "drone", true);
    r.look("dome_wall").said("open a crack");
    r.reload().on("mine_deep").present("mine_deep", "drone", true).talk("drone").said("ITERATION 38");
    // back up and home: Harl mends the spit
    r.travel("smithy").talk("smith").said("This isn't iron").has(&["spit_mended"]);
    r.goal("Go to the Harvest Feast (the inn)");
    // walking in on the feast starts it: the table laid, the guests sat round it, away from their places
    r.go("smithy").present("hearthvale", "farmer", false).go("inn").said("The Harvest Feast.").has(&["feast"]);
    r.present("inn", "feast_table", true).present("home", "bram", false).checkpoint("feast");
    r.talk("feast_table").said("mostly gone").talk("spit_roast").talk("gorrin_feast").talk("farmer_feast");
    r.talk("smith_feast").talk("bram_feast").talk("hilde").said("Pip's been stretching");
    r.goal("Meet Pip at the training dummy (the yard)");
    // the tournament (it can be lost: the story goes on), then Dad, in private
    r.go("inn").checkpoint("duel").look("training_dummy").has(&["pip_duel"]).said("He wants a word.");
    r.present("inn", "feast_table", false).present("hearthvale", "farmer", true);
    r.goal("Talk to Dad, in private (home)");
    r.go("cottage_blue").pip(false).checkpoint("dad").talk("bram").said("Go past the Wyrmwood").has(&["ch5_done"]);
    r.goal("Take the south road to the Wyrmwood (past the pond)").checkpoint("act-one-end");
}
