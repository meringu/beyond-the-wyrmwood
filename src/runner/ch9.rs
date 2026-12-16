//! The Long Corridor: back up the trail after the burnt town, the Curator left to lock up the Iron Door (a fight),
//! his hand on the post's plate to open the door, and the long white hall beyond it, where three pale squares bring
//! back flashes of how the hero was made. It ends Act 2 at the sealed door.

use super::{Area, Boss, Is, Run, Target};
use crate::story::Class;

pub const AREA: Area = Area {
    name: "ch9",
    play,
    goals: &[
        ("Go back to the Iron Door", Target::Map("irondoor")),
        ("Get past the Curator at the door", Target::Fight("irondoor", &["straggler"])),
        ("Open the grey door", Target::Look("irondoor", "scanner")),
        ("Go through the grey door", Target::Door("irondoor", "grey_door")),
        ("Walk down the corridor", Target::Look("corridor", "plate_1")),
        ("Walk on (the second", Target::Look("corridor", "plate_2")),
        ("Walk on (the last", Target::Look("corridor", "plate_3")),
        ("Go to the sealed door", Target::Look("corridor", "sealed_door")),
        ("More of the story is on its way", Target::Done),
    ],
    // the Curator stays where he fell, by the post, until the end
    bosses: &[Boss { fight: "straggler", map: "irondoor", remains: Some("straggler_down"), leaves: "" }],
    speakers: &[],
    mentions: &[
        ("Template", Is::Word),
        ("Threshold Test", Is::Word),
        ("Iterations", Is::Word),
        ("Halt", Is::Word),
        ("Subjects", Is::Word),
    ],
};

fn play(r: &mut Run) {
    const BACK: &str = "Go back to the Iron Door (the south trail, then east)";
    // from the burnt street: Dad is gone, and the goal sends you back up the trail to the door
    r.goal(BACK).pip(true).foe("straggler", false);
    r.go("south").on("wyrmwood").said("Neither of you runs").has(&["return_seen"]).pip(true);
    r.goal(BACK).checkpoint("trail-back");
    r.reload().on("wyrmwood").goal(BACK);

    // the Iron Door: one Curator was left to lock up; the door is shut, the post by it has a plate
    r.go("tangle").on("irondoor").said("lock up").has(&["straggler_seen"]).pip(true);
    r.goal("Get past the Curator at the door (the Iron Door)").foe("straggler", true);
    r.present("irondoor", "straggler_down", false).present("irondoor", "door_open", false);
    r.checkpoint("straggler");
    r.reload().on("irondoor").foe("straggler", true).goal("Get past the Curator at the door (the Iron Door)");
    r.bump("grey_door").said("isn't going to start");
    r.look("scanner").said("It isn't for you");
    // he won't let you by: the fight (Pip beside you), then he lies where he fell
    r.look("iron_door").said("Halt").said("Curator's rod").has(&["straggler"]).foe("straggler", false);
    r.goal("Open the grey door (the post beside it)").present("irondoor", "straggler_down", true);
    r.checkpoint("straggler-down");
    r.talk("straggler_down").said("You leave him be");
    r.reload().on("irondoor").present("irondoor", "straggler_down", true).foe("straggler", false);
    r.look("iron_door").said("doesn't know your hand");
    r.bump("grey_door");
    // his hand on the plate opens the door, drawn open
    r.look("scanner").said("grind aside").has(&["door_open"]).present("irondoor", "door_open", true);
    r.goal("Go through the grey door (the Iron Door)").checkpoint("door-opened");
    r.talk("straggler_down").said("palm up");
    r.look("scanner").said("The door has what it wanted").look("iron_door").said("isn't in any hurry");
    r.reload().on("irondoor").present("irondoor", "door_open", true).has(&["door_open"]);

    // the corridor
    r.go("grey_door").on("corridor").said("smells of nothing").has(&["corridor_seen"]).pip(true);
    r.goal("Walk down the corridor (the first pale square)").checkpoint("corridor");
    r.reload().on("corridor").goal("Walk down the corridor (the first pale square)");
    // nothing out of order: the squares and the door wait their turn
    r.look("plate_2").said("hasn't finished with you");
    r.look("sealed_door").said("pale squares come first");
    r.look("plate_1").said("Subject thirty-eight").said("38").has(&["flash_1"]).lacks(&["flash_2"]);
    r.goal("Walk on (the second pale square)").checkpoint("flash-one");
    r.reload().on("corridor");
    r.look("plate_1").said("just a square");
    r.look("plate_3").said("second one comes first");
    r.look("plate_2").said("Template").has(&["flash_2"]).goal("Walk on (the last pale square)").checkpoint("flash-two");
    r.look("plate_3").said("Threshold Test").has(&["flash_3"]).lacks(&["ch9_done"]);
    r.goal("Go to the sealed door (the east end)").checkpoint("flash-three");
    r.look("sealed_door").said("end of a sentence").said("the dome").has(&["ch9_done"]);
    r.goal("More of the story is on its way (beyond the sealed door)").checkpoint("corridor-end");
    r.reload().on("corridor").has(&["ch9_done"]);
    r.look("sealed_door").said("not yet");
    // the road back is open both ways: the door, the trail, the burnt town (home is the burnt street now)
    r.go("grey_door").on("irondoor").go("grey_door").on("corridor");
    r.go("grey_door").on("irondoor");
    r.travel("burning").on("burning");
    r.travel("corridor").on("corridor");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Curator left at the door can be beaten at every class's level, coming up the trail hurt (two thirds
    /// health, two potions: the mushroom rings are on the way, but a player may skip them).
    #[test]
    fn the_curator_at_the_door_is_beaten_by_every_class() {
        for class in Class::ALL {
            let mut r = Run::at("straggler", class);
            r.story.hp = r.story.max_hp() * 2 / 3;
            r.story.pip_hp = r.story.pip_max_hp() * 2 / 3;
            r.story.potions = 2;
            r.look("iron_door").has(&["straggler"]);
        }
    }
}
