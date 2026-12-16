//! Hearthvale Burning: the run home through the Wyrmwood, the town the Curators have purged (the same street,
//! burnt: Hearthvale's roads and doors lead here from now on), Dad's last words, and what the purge took out of
//! the game (the town's rooms, the Fields, the woods, the river and the mine; only the Mayor's hall is left whole).

use super::{Area, Is, Run, Target};
use crate::story::Class;

pub const AREA: Area = Area {
    name: "ch8",
    play,
    goals: &[
        ("Hurry home through the Wyrmwood", Target::Door("wyrmwood", "south")),
        ("Find Dad", Target::Talk("burning", &["bram_last"])),
    ],
    bosses: &[],
    speakers: &[("Bram", &["bram_last", "bram_still"])],
    mentions: &[
        ("Subject", Is::Word),
        ("Iteration", Is::Word),
        ("Purge", Is::Word),
        ("Customs", Is::Word),
        ("Smiling", Is::Word),
        ("Vess", Is::Absent("Dad names Captain Vess before anyone has met him: the guards' captain, who shows his face in Act 3")),
        ("Captain Vess", Is::Absent("Dad names Captain Vess before anyone has met him: the guards' captain, who shows his face in Act 3")),
    ],
};

fn play(r: &mut Run) {
    // from the Iron Door: the Curators have gone and the goal sends you home. The trail is open both ways.
    r.goal("Hurry home through the Wyrmwood (the south trail)").on("irondoor").pip(true);
    r.go("tangle").on("wyrmwood").said("wrong colour").has(&["smoke_seen"]).pip(true);
    r.goal("Hurry home through the Wyrmwood (the south trail)").checkpoint("smoke-over-the-trees");
    r.reload().on("wyrmwood");
    // the purge has taken the town's rooms, the Fields, the woods, the river and the mine out of the story; the
    // Wyrmwood, the Iron Door, the burnt street and the Mayor's hall are what is left
    r.expect("the old town is gone", |s| {
        s.destination("hearthvale") == "burning"
            && ["hearthvale", "home", "inn", "cellar", "pips_house", "smithy", "lodge", "fields", "woods", "river", "mill", "mine_road", "mine", "mine_deep"]
                .iter()
                .all(|m| s.lost(m))
            && ["hall", "burning", "wyrmwood", "irondoor"].iter().all(|m| !s.lost(m))
    });
    // nobody of Hearthvale is left standing where they stood
    for (map, who) in [("hearthvale", "guard"), ("hearthvale", "guard_north"), ("hearthvale", "farmer"), ("home", "bram"), ("inn", "hilde"),
                       ("lodge", "wenna"), ("smithy", "smith"), ("hall", "gorrin")] {
        r.present(map, who, false);
    }
    r.go("south").on("burning").said("Hearthvale is on fire").has(&["purge_seen"]).pip(true);
    r.goal("Find Dad (the west end of the street)").checkpoint("burning");
    r.present("burning", "bram_last", true).reload().on("burning").goal("Find Dad (the west end of the street)");

    // every road out of the burnt town but the south trail is shut, and the walls of fire say so
    r.bump("east_road").said("wall of smoke");
    r.bump("west").said("no road to the Millrun");
    r.bump("north").said("fire on both sides");
    // the town, as the purge left it: the same spots, each told as it is
    r.look("ruin_home").said("Your dad's round the side");
    r.look("ruin_pips_house").said("That was my house");
    r.look("inn").said("Don't go in").goal("Find Dad (the west end of the street)");
    r.look("smithy").said("No sign of Smith Harl");
    r.look("elders_lodge").said("scorched black and empty");
    r.look("quest_board").said("Right to the end");
    r.look("well").said("black with ash");
    r.look("training_dummy").said("never did get my rematch");
    r.look("signpost").said("Every arm points into smoke");
    r.look("market_stall").said("scorched and torn");
    r.look("warning_sign").said("They did say");
    // the one building the fire missed: the hall. Gorrin is gone, his book is on the desk
    r.look("hall_front").said("Why does it get to be fine").checkpoint("burning-street");
    r.go("mayors_hall").on("hall").said("whole").has(&["hall_seen"]).present("hall", "gorrin", false).pip(true);
    r.reload().on("hall");
    r.look("desk").said("ITERATION 38 COMPROMISED").checkpoint("hall-desk");
    r.look("bookshelf").said("Volume 2 is missing");
    r.go("mayors_hall").on("burning");

    // the way back is the way you came, both ways
    r.go("south").on("wyrmwood").go("south").on("burning");

    // Dad: his last words, and he stays where he lies
    r.pick(&["Where did"]).talk("bram_last").said("Captain Vess").said("grey door in the hill").has(&["bram_gone", "ch8_done"]);
    r.goal("Go back to the Iron Door (the south trail, then east)").present("burning", "bram_still", true).present("burning", "bram_last", false).pip(true);
    r.reload().on("burning").present("burning", "bram_still", true).has(&["ch8_done"]);
    r.talk("bram_still").said("do it properly");
    r.look("inn").said("Alive. He said alive");
    r.look("ruin_home").said("nothing in them you could carry out");
    r.reload().on("burning").checkpoint("burning-end");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The other answer Dad can be given: the same words after it, the same end.
    #[test]
    fn dads_other_answer_ends_the_same() {
        for class in Class::ALL {
            let mut r = Run::at("burning", class);
            r.pick(&["Stay with me"]).talk("bram_last").said("only ever take me home").said("Proud of you");
            r.has(&["bram_gone", "ch8_done"]).goal("Go back to the Iron Door (the south trail, then east)");
        }
    }

    /// Blacking out after the purge wakes you in the burnt street, with Pip, not at a home that is gone; from the
    /// Undercroft on, in the Discards' camp.
    #[test]
    fn blacking_out_after_the_purge_wakes_in_the_burnt_street() {
        let mut story = Run::at("burning-end", Class::Fighter).story.clone();
        assert_eq!(story.home_map(), "burning");
        story.flags.insert("under_seen".into());
        assert_eq!(story.home_map(), "undercroft");
        story.flags.remove("under_seen");
        story.flags.remove("ch7_done");
        assert_eq!(story.home_map(), "home");
    }
}
