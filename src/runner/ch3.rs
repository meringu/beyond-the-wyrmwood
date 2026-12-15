//! Boarback Woods: Rook's camp, ten rumps, the Boar Chief (what tools/playtest.cjs walked as its third segment).

use super::{Area, Boss, Is, Run, Target};

pub const AREA: Area = Area {
    name: "ch3",
    play,
    goals: &[
        ("Find Rook's camp in Boarback Woods", Target::Talk("woods", &["rook"])),
        ("Hunt boars for rumps", Target::Fight("woods", &["boars_west", "boars_camp", "boars_hollow", "boars_ridge"])),
        ("Beat the Boar Chief", Target::Fight("woods", &["boar_chief"])),
        ("Take the rumps to Mum", Target::Talk("inn", &["hilde"])),
    ],
    // it lies switched off in its den, a set piece you can look at
    bosses: &[Boss { fight: "boar_chief", map: "woods", remains: Some("boar_chief_down"), leaves: "" }],
    speakers: &[("Rook", &["rook"])],
    mentions: &[
        ("Boarback Woods", Is::Map("woods")),
        ("Woods", Is::Map("woods")),
        ("Rook", Is::Person("rook")),
        ("Boar Chief", Is::Foe("boar_chief")),
        ("Chief", Is::Foe("boar_chief")),
        ("Boar Rumps", Is::Flag("ch3_done")),
    ],
};

fn play(r: &mut Run) {
    // east through the Fields into the woods (the road shut until the Fields' jobs were done)
    r.go("inn").bump("west").travel("woods").said("Boarback Woods.").checkpoint("woods");
    r.talk("rook").said("It's always ten").goal("Hunt boars for rumps (0 of 10)");
    r.look("teepee").look("fire_pit").look("drying_rack").look("den").said("hot metal").look("log");
    // the four herds (level 4 asks for an upgrade: the first one), then the Chief
    r.fight("boars_west").goal("Hunt boars for rumps (2 of 10)").fight("boars_camp").fight("boars_hollow");
    r.fight("boars_ridge").goal("Beat the Boar Chief in its den (north-east)");
    r.expect("an upgrade chosen at level 4", |s| s.level() >= 4 && !s.upgrades().is_empty());
    r.present("woods", "boar_chief_down", false).checkpoint("boar-chief");
    r.fight("boar_chief").said("It stays there.").foe("boar_chief", false).present("woods", "boar_chief_down", true);
    r.goal("Take the rumps to Mum (the inn)").checkpoint("boar-chief-beaten");
    // the Chief stays where it fell, looked at, and after a reload (Henry 2026-12-15: the golem vanished)
    r.talk("boar_chief_down").said("perfectly still").present("woods", "boar_chief_down", true);
    r.look("den").said("B-07").reload().present("woods", "boar_chief_down", true).talk("boar_chief_down");
    // home with the rumps
    r.travel("inn").talk("hilde").said("Ten rumps!").has(&["ch3_done", "letter"]);
    r.goal("Take the letter to the mill (east, past Rook's camp)").checkpoint("woods-done");
}
