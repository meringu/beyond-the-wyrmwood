//! The Wyrmwood: out of the south gate, the trail through the forest (wisps, rot wolves, a thorn beast), the tree
//! with a letter in it, the mushroom ring, the stone circle and the Thorn Warden, the tangle where the trail ends,
//! and home again.

use super::{Area, Boss, Is, Run, Target};

pub const AREA: Area = Area {
    name: "ch6",
    play,
    goals: &[
        ("Take the south road to the Wyrmwood", Target::Door("hearthvale", "south")),
        ("Follow the trail through the Wyrmwood", Target::Fight("wyrmwood", &["warden"])),
        ("More of the story is on its way", Target::Done),
    ],
    // the Warden crumples to dry thorns and the moss takes it
    bosses: &[Boss { fight: "warden", map: "wyrmwood", remains: None, leaves: "crumples into a heap of dry thorns" }],
    speakers: &[],
    mentions: &[("Thorn Warden", Is::Foe("warden"))],
};

fn play(r: &mut Run) {
    // out of Dad's door to the south road: the sign at its start, and the road is open now (it was shut before)
    r.go("cottage_blue").on("hearthvale").checkpoint("south-gate");
    r.goal("Take the south road to the Wyrmwood (past the pond)").pip(true);
    r.look("warning_sign").said("Really, don't");
    // the edge of the wood: a reload there stays there, the sign that faces out
    r.go("south").on("wyrmwood").said("The light is wrong").has(&["wyrm_seen"]).pip(true).checkpoint("wyrmwood");
    r.goal("Follow the trail through the Wyrmwood to its end").reload().on("wyrmwood");
    r.look("signpost").said("TURN BACK");
    // the trail: wisps (level 8 comes with the first fight), the tree with the letter, wolves, a place to rest
    r.fight("wisps_edge").said("Twice round").expect("level 8", |s| s.level() >= 8);
    r.look("carved_tree").said("a B, deep and square");
    r.fight("wolves_trail").checkpoint("trail");
    r.look("mushroom_ring").said("Health and potions restored").checkpoint("mushroom-ring");
    r.fight("thorns_hollow").said("mostly bush").fight("wolves_bog");
    r.look("mushroom_ring_east").said("Health and potions restored");
    // the stone circle: the Warden (a stand in the middle of the stones until it is beaten)
    r.foe("warden", true).look("stone_circle").said("hum").look("tangle").said("teal light").checkpoint("warden");
    r.fight("warden").said("crumples into a heap of dry thorns").has(&["ch6_done"]).foe("warden", false);
    r.expect("level 9", |s| s.level() >= 9).goal("More of the story is on its way").checkpoint("warden-beaten");
    r.look("stone_circle").said("Moss grows on every side");
    r.reload().on("wyrmwood").foe("warden", false).look("tangle").said("goes out, comes back");
    // home again, both ways: the Mayor notices, and Dad is glad of it
    r.go("south").on("hearthvale").pip(true);
    r.go("mayors_hall").talk("gorrin").said("Moss on your boots");
    r.go("mayors_hall").go("cottage_blue").pip(false).talk("bram").said("Back in one piece");
    r.checkpoint("wyrmwood-end");
}
