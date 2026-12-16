//! The Undercroft: down the ring's hatch into the Discards' camp (a stall, a fire, four-eyed cows), the elder who
//! explains what the Threshold Test is from the other side, Seven (a Curator technician who has been watching you for
//! years) who comes with you, a lost calf and the failed clones in the north tunnel, and the hatch at the tunnel's end,
//! down to the Vats.

use super::{Area, Is, Run, Target};

pub const AREA: Area = Area {
    name: "ch11",
    play,
    goals: &[
        ("Talk to the elder", Target::Talk("undercroft", &["elder"])),
        ("Find the Curator in grey", Target::Talk("undercroft", &["seven"])),
        ("Open the hatch down to the Vats", Target::Look("undercroft", "vats_hatch")),
        ("Go down the hatch to the Vats", Target::Door("undercroft", "vats_ladder")),
    ],
    bosses: &[],
    speakers: &[
        ("Elder Nine", &["elder"]),
        ("Tally", &["trader"]),
        ("Wick", &["kid"]),
        ("Seven", &["seven", "seven_door"]),
    ],
    mentions: &[
        ("Undercroft", Is::Map("undercroft")),
        ("Discards", Is::Word),
        ("Seven", Is::Person("seven")),
        ("Elder Nine", Is::Person("elder")),
        ("Nine", Is::Person("elder")),
        ("Tally", Is::Person("trader")),
        ("Wick", Is::Person("kid")),
        ("Clover", Is::Person("calf")),
        ("Row", Is::Word),
        ("Curators", Is::Person("curator")),
    ],
};

fn play(r: &mut Run) {
    // down the hatch: the Discards' camp
    r.on("ring").goal("Go down the hatch (the east end)");
    r.go("under_hatch").on("undercroft").said("wide concrete tunnel").has(&["under_seen"]).pip(true);
    r.goal("Talk to the elder by the fire (the Discards' camp)").checkpoint("undercroft");
    r.reload().on("undercroft").goal("Talk to the elder by the fire (the Discards' camp)");
    // who is where: Seven at his lamp, the calf lost up the tunnel, the Vats' hatch shut
    r.present("undercroft", "seven", true).present("undercroft", "seven_door", false);
    r.present("undercroft", "calf", true).present("undercroft", "calf_home", false);
    r.present("undercroft", "vats_hatch_open", false);
    r.foe("strays", true);
    // things to look at
    r.look("cow_1").said("four eyes");
    r.look("teepee").said("HEARTHVALE 3 MILES");
    r.look("fire").said("four mugs").said("mug");
    r.look("hay").said("COW, 4-EYED");
    r.look("vats_hatch").said("Curator's hand");
    r.bump("vats_ladder").said("wants a Curator's hand");
    // the shut road up, and the stall
    r.talk("trader").said("Never stolen").has(&["trader_met"]).pick(&["Scrap blade"]);
    // Wick's calf
    r.talk("kid").said("Clover").has(&["kid_quest"]);
    r.talk("calf").said("clones are between");
    // the elder: what the Test is, from the other side
    r.talk("elder").said("Thirty-seven").has(&["elder_met"]);
    r.goal("Find the Curator in grey (the camp's east end)").checkpoint("elder");
    r.reload().on("undercroft").has(&["elder_met", "kid_quest"]);
    // the strays in the north tunnel (optional), and the calf behind them
    r.fight("strays").said("quiet").foe("strays", false).checkpoint("strays");
    r.reload().on("undercroft").foe("strays", false);
    r.talk("calf").said("halter").has(&["calf_found"]);
    r.present("undercroft", "calf", false).present("undercroft", "calf_home", true);
    r.talk("calf_home").said("Clover chews");
    r.reload().on("undercroft").present("undercroft", "calf_home", true).present("undercroft", "calf", false);
    r.talk("kid").said("everything in the tin").has(&["kid_paid"]);
    r.talk("kid").said("won't leave");
    // Seven: the name in the margin, and he comes with you
    r.talk("seven").said("typed your name").has(&["seven_met"]);
    r.present("undercroft", "seven", false).present("undercroft", "seven_door", true);
    r.goal("Open the hatch down to the Vats (the end of the north tunnel)").checkpoint("seven");
    r.reload().on("undercroft").present("undercroft", "seven_door", true).present("undercroft", "seven", false);
    r.talk("seven_door").said("right behind you");
    r.talk("elder").said("He's going with you");
    // the hatch opens on his hand
    r.look("vats_hatch").said("That logs me").has(&["ch11_done"]).present("undercroft", "vats_hatch_open", true);
    r.goal("Go down the hatch to the Vats (the north tunnel)").checkpoint("undercroft-end");
    r.reload().on("undercroft").present("undercroft", "vats_hatch_open", true).present("undercroft", "seven_door", true);
    r.talk("seven_door").said("It's open");
    // the road back up the ladder, both ways
    r.go("under_hatch").on("ring").go("under_hatch").on("undercroft");
    r.travel("corridor").on("corridor");
    r.travel("undercroft").on("undercroft");
}
