//! The story so far (saved with the game) and chapter 1's script: what people say, what things are, which
//! fights are where, and what each step of the chapter asks the player to do next.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Fighter,
    Mage,
    Rogue,
}

impl Class {
    pub const ALL: [Class; 3] = [Class::Fighter, Class::Mage, Class::Rogue];

    pub fn name(self) -> &'static str {
        match self {
            Class::Fighter => "Fighter",
            Class::Mage => "Mage",
            Class::Rogue => "Rogue",
        }
    }
}

#[derive(Resource, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Story {
    pub map: String,
    /// The hero's position (the sprite's centre).
    pub position: [f32; 2],
    pub flags: BTreeSet<String>,
    pub name: String,
    pub class: Option<Class>,
    /// The personality test's answers, one count per class.
    pub lean: [i32; 3],
    pub gold: i32,
    pub hp: i32,
    pub potions: i32,
    pub gear: BTreeSet<String>,
    pub objective: String,
}

pub const MAX_POTIONS: i32 = 3;

impl Default for Story {
    fn default() -> Self {
        let home = crate::map::get("home");
        Self {
            map: "home".into(),
            position: [home.spawn[0], home.spawn[1] + crate::player::FEET_ABOVE],
            flags: BTreeSet::new(),
            name: String::new(),
            class: None,
            lean: [0; 3],
            gold: 0,
            hp: 20,
            potions: 0,
            gear: BTreeSet::new(),
            objective: String::new(),
        }
    }
}

/// One beat of a conversation.
pub enum Step {
    /// A line: who says it ("" for the narrator) and what. `{name}` becomes the hero's name.
    Say(&'static str, String),
    /// Options to tap, each with what follows.
    Choose(Vec<(String, Vec<Step>)>),
    Set(&'static str),
    Gold(i32),
    Objective(&'static str),
    /// Full health and potions.
    Rest,
    Name(&'static str),
    Class(Class),
    Lean(Class),
    Buy(&'static str, i32),
    /// Ends the talk and starts a fight.
    Fight(&'static str),
    /// Someone moved: place the map's people again.
    Recast,
    /// Lines decided when they're reached.
    Then(fn(&Story) -> Vec<Step>),
}

fn say(who: &'static str, text: &str) -> Step {
    Step::Say(who, text.to_string())
}

fn line(text: &str) -> Step {
    Step::Say("", text.to_string())
}

fn choose(options: Vec<(&str, Vec<Step>)>) -> Step {
    Step::Choose(options.into_iter().map(|(l, s)| (l.to_string(), s)).collect())
}

/// A foe the story puts on a map.
pub struct FoeSpawn {
    pub id: &'static str,
    pub sprite: &'static str,
    pub feet: Vec2,
}

const RAT: &str = "textures/fields/field_rat.png";

impl Story {
    pub fn has(&self, flag: &str) -> bool {
        self.flags.contains(flag)
    }

    pub fn named(&self) -> bool {
        self.class.is_some()
    }

    pub fn max_hp(&self) -> i32 {
        let base = match self.class {
            Some(Class::Fighter) => 34,
            Some(Class::Mage) => 28,
            Some(Class::Rogue) => 30,
            None => 20,
        };
        base + if self.gear.contains("vest") { 8 } else { 0 }
    }

    pub fn attack(&self) -> i32 {
        let base = match self.class {
            Some(Class::Fighter) => 6,
            Some(Class::Mage) => 4,
            Some(Class::Rogue) => 5,
            None => 4,
        };
        base + if self.gear.contains("sword") { 2 } else { 0 }
    }

    pub fn defence(&self) -> i32 {
        match self.class {
            Some(Class::Fighter) => 2,
            _ => 1,
        }
    }

    /// Text with the hero's name filled in.
    pub fn fill(&self, text: &str) -> String {
        let name = if self.name.is_empty() { "you" } else { &self.name };
        text.replace("{name}", name)
    }

    /// Whether a person stands on a map right now.
    pub fn present(&self, _map: &str, who: &str) -> bool {
        match who {
            "pip" => !self.has("rats_reported"),
            "pip_gate" => self.has("rats_reported") && !self.has("pip_joined"),
            _ => true,
        }
    }

    /// The foes still standing on a map.
    pub fn foes(&self, map: &str) -> Vec<FoeSpawn> {
        let mut out = vec![];
        if map == "cellar" && self.has("rats_quest") {
            for (id, x, y) in [("rats_1", 104.0, 44.0), ("rats_2", 184.0, 64.0), ("rat_king", 222.0, 88.0)] {
                if !self.has(id) {
                    out.push(FoeSpawn {
                        id,
                        sprite: RAT,
                        feet: Vec2::new(x, y),
                    });
                }
            }
        }
        out
    }

    /// What happens on arriving on a map.
    pub fn arrive(&self, map: &str) -> Vec<Step> {
        match map {
            "home" if !self.has("intro") => vec![
                Step::Set("intro"),
                say("Bram", "Up you get. Big day today."),
                say("Bram", "Elder Wenna names every child of Hearthvale when they come of age. Today it's your turn."),
                say("Bram", "Sixteen years without a name. It's tradition. Nobody knows why."),
                say("Bram", "Her lodge is down past the square, by the teepees. Go on. I'll be here, sitting at this table. As usual."),
                Step::Objective("See Elder Wenna at her lodge (south-east)"),
            ],
            "cellar" if self.has("rats_quest") && !self.has("cellar_seen") => vec![
                Step::Set("cellar_seen"),
                line("It smells of old cheese and ambition. Something squeaks in a very regal way."),
                line("Walk into a rat, or tap it, to fight. You can rest on Mum's stew upstairs."),
            ],
            _ => vec![],
        }
    }

    /// The end of a road out of town (closed in chapter 1).
    pub fn road_closed(&self, door: &str) -> Vec<Step> {
        match door {
            "north" => vec![say("Guard", "The Old Mine is closed. For your safety. Move along, small... villager.")],
            "east" if self.has("pip_joined") => vec![line(
                "The road east runs on to the Fields. (Chapter 2, the Fields, is on its way.)",
            )],
            "east" => vec![say("Guard", "Nobody goes to the Fields alone. Elder's orders.")],
            _ => vec![line("The road west leads to the Millrun. The bridge is out again. It's always out.")],
        }
    }

    pub fn talk(&self, who: &str) -> Vec<Step> {
        match who {
            "bram" => self.bram(),
            "wenna" => self.wenna(),
            "pip" => self.pip(),
            "pip_gate" => self.pip_gate(),
            "hilde" => self.hilde(),
            "gorrin" => vec![
                say("Mayor Gorrin", "Good morrow, fellow human of ordinary dimensions!"),
                say("Mayor Gorrin", "I have counted the village again. Sixty-four. It is always sixty-four. A lovely, round number."),
                say("Mayor Gorrin", "Please continue to be exactly one person."),
            ],
            "smith" => self.smith(),
            "farmer" => vec![
                say("Farmer Dunn", "That's Bess. Best cow in the valley."),
                say("Farmer Dunn", "Four eyes? The vet says that's perfectly normal. He says it very quickly. Every time."),
            ],
            "guard" => vec![say("Guard", "Move along. Nothing to see. Everything is normal.")],
            _ => vec![line("They nod politely.")],
        }
    }

    fn bram(&self) -> Vec<Step> {
        if !self.named() {
            return vec![say("Bram", "Elder Wenna's lodge is south-east, past the teepees. Go on, she's expecting you. Probably.")];
        }
        let mut s = vec![];
        if !self.has("bram_named") {
            s.push(Step::Set("bram_named"));
            s.push(say("Bram", "{name}, is it? Suits you. Mostly."));
            s.push(say("Bram", "Your mother would like to hear it. She's at the inn, as ever."));
        } else if self.has("pip_joined") {
            s.push(say("Bram", "Off to the Fields with Pip? Mind the boars. And never go near the Wyrmwood."));
            s.push(say("Bram", "...I'll tell you why one day. Not today."));
        } else {
            s.push(say("Bram", "Your bed's made, if you need a rest. Tap it."));
        }
        s
    }

    fn wenna(&self) -> Vec<Step> {
        if self.named() {
            return vec![
                say("Elder Wenna", "{name}! I'd know you anywhere. Probably."),
                say("Elder Wenna", "Remember: never go past the Wyrmwood. Nothing is there. Nothing at all."),
            ];
        }
        let names = ["Rowan", "Wren", "Ash", "Sam"];
        let name_steps: Vec<(&str, Vec<Step>)> = names
            .iter()
            .map(|n| {
                (
                    *n,
                    vec![
                        Step::Name(n),
                        say("Elder Wenna", "{name}! Yes. I was just about to say that."),
                    ],
                )
            })
            .collect();
        let q = |text: &str, f: &str, m: &str, r: &str| {
            vec![
                say("Elder Wenna", text),
                choose(vec![
                    (f, vec![Step::Lean(Class::Fighter)]),
                    (m, vec![Step::Lean(Class::Mage)]),
                    (r, vec![Step::Lean(Class::Rogue)]),
                ]),
            ]
        };
        let mut s = vec![
            say("Elder Wenna", "Ah! You must be... the child. Of... someone."),
            say("Elder Wenna", "A boy, or a girl? No, don't tell me. It'll come to me. And your face... remind me?"),
            say("Elder Wenna", "Never mind. What's important is the name. I had it a moment ago. It was..."),
            choose(name_steps),
            say("Elder Wenna", "Now, the Test of Destiny. Five questions. There are no wrong answers. Some are less right."),
        ];
        s.extend(q("A boar charges at you. Do you...", "Stand firm", "Set it on fire", "Steal its lunch"));
        s.extend(q("Pip says Pip is your rival now. You...", "Arm-wrestle Pip", "Read up on rivals", "Hide Pip's boots"));
        s.extend(q("The sun sets in the north tonight. You...", "Glare at it", "Write it down", "Look away"));
        s.extend(q("Pick a breakfast.", "Six eggs", "Tea, four minutes", "Someone else's"));
        s.extend(q("What lies past the Wyrmwood?", "Danger", "Answers", "Treasure"));
        s.push(say("Elder Wenna", "Nothing! Nothing lies past the Wyrmwood. Never go there. Next question..."));
        s.push(say("Elder Wenna", "Oh. That was the last one."));
        s.push(Step::Then(|st: &Story| {
            let best = Class::ALL
                .into_iter()
                .zip(st.lean)
                .max_by_key(|&(_, n)| n)
                .map_or(Class::Fighter, |(c, _)| c);
            let pick = |c: Class, what: &str| {
                (
                    format!("{}: {what}", c.name()),
                    vec![
                        Step::Class(c),
                        say("Elder Wenna", "A fine choice. I'd have chosen the same. Probably."),
                    ],
                )
            };
            vec![
                Step::Say("Elder Wenna", format!("The bones say... {}! But the bones are often wrong. You choose.", best.name())),
                Step::Choose(vec![
                    pick(Class::Fighter, "guards, bashes, staggers"),
                    pick(Class::Mage, "soaks foes, then shocks them"),
                    pick(Class::Rogue, "exposes weak spots, strikes twice"),
                ]),
            ]
        }));
        s.extend([
            say("Elder Wenna", "Every hero starts by beating up the training dummy. It's in the yard west of Bess's paddock."),
            say("Elder Wenna", "Take these potions. Three is the most anyone can carry. Don't ask why. It's a rule."),
            Step::Rest,
            Step::Objective("Beat the training dummy (west of the paddock)"),
        ]);
        s
    }

    fn pip(&self) -> Vec<Step> {
        if !self.named() {
            return vec![say("Pip", "Today's your naming day! Go and see Elder Wenna. Her lodge is the round one past the teepees.")];
        }
        if !self.has("dummy") {
            return vec![say("Pip", "{name}? Nice. Now hit the dummy. Tap it! I'll watch. Rivals watch each other.")];
        }
        vec![
            say("Pip", "The quest board's in the square. Proper jobs, now you've got a name."),
            say("Pip", "I've done three already. Well. Read three."),
        ]
    }

    fn hilde(&self) -> Vec<Step> {
        let mut s = vec![];
        if self.named() && !self.has("hilde_named") {
            s.push(Step::Set("hilde_named"));
            s.push(say("Hilde", "{name}! Oh, that's lovely. I'll write it on your mug."));
        }
        if self.has("board") && !self.has("rats_quest") {
            s.extend([
                say("Hilde", "You read the board? Then you know. Rats! In my cellar!"),
                say("Hilde", "Big ones. One of them is wearing a crown. I'm not making that up."),
                say("Hilde", "The trapdoor's behind the bar. Clear them out and there's 30 gold in it."),
                Step::Set("rats_quest"),
                Step::Objective("Clear the rats from the inn's cellar (the trapdoor)"),
            ]);
            return s;
        }
        if self.has("rat_king") && !self.has("rats_reported") {
            s.extend([
                say("Hilde", "A crown? On a rat? ...And you've brought it to me. Thank you, love."),
                Step::Gold(30),
                say("Hilde", "Oh, and Pip came by. Something about the east road and a 'rival expedition'."),
                Step::Set("rats_reported"),
                Step::Recast,
                Step::Objective("Meet Pip at the east end of the street"),
            ]);
            return s;
        }
        s.push(say("Hilde", "Sit down, have some stew. You look like you've been fighting rats."));
        s.push(Step::Rest);
        s.push(line("You eat the stew. Health and potions restored."));
        s
    }

    fn smith(&self) -> Vec<Step> {
        let mut s = vec![];
        if !self.has("smith_met") {
            s.push(Step::Set("smith_met"));
            s.push(say("Smith Harl", "Need a blade? Two hands to swing it, one to wave. Ha!"));
            s.push(line("He waves. With his third arm."));
        }
        let mut options: Vec<(String, Vec<Step>)> = vec![];
        if !self.gear.contains("sword") {
            options.push(("Iron sword, +2 attack (25 gold)".into(), vec![Step::Buy("sword", 25)]));
        }
        if !self.gear.contains("vest") {
            options.push(("Padded vest, +8 health (20 gold)".into(), vec![Step::Buy("vest", 20)]));
        }
        if options.is_empty() {
            s.push(say("Smith Harl", "You've bought me out. Come back when there's more iron in the valley."));
            return s;
        }
        s.push(Step::Say("Smith Harl", format!("What'll it be? You've got {} gold.", self.gold)));
        options.push(("Just looking".into(), vec![say("Smith Harl", "Look all you like. Arms are free.")]));
        s.push(Step::Choose(options));
        s
    }

    /// Looking at something.
    pub fn look(&self, thing: &str, map: &str) -> Vec<Step> {
        match (map, thing) {
            (_, "training_dummy") if !self.named() => {
                vec![line("A training dummy. Elder Wenna said to see her first. It's that kind of village.")]
            }
            (_, "training_dummy") if !self.has("dummy") => vec![
                line("The training dummy stares at nothing. It is ready."),
                Step::Fight("dummy"),
            ],
            (_, "training_dummy") => vec![line("The dummy has a new dent. It looks proud of it.")],
            (_, "quest_board") => {
                let mut s = vec![
                    line("QUEST BOARD. RAT IN THE CELLAR: rats in the inn's cellar. See Hilde. 30 gold."),
                    line("TEN BOAR RUMPS: the Fields, east road. LOST CAT: answers to Whiskers. Has four ears?"),
                    line("THE CENSUS: Mayor Gorrin would like to count you. Again."),
                ];
                if self.named() && !self.has("board") {
                    s.push(Step::Set("board"));
                    if self.has("dummy") {
                        s.push(Step::Objective("Ask Mum about the rats (the inn)"));
                    }
                }
                s
            }
            (_, "well") => vec![line("You look down the well. The water looks back up. It's very normal water.")],
            (_, "signpost") => vec![line("WEST: Millrun. EAST: the Fields. NORTH: Old Mine. SOUTH: the Wyrmwood (DON'T).")],
            (_, "cow") => vec![line("Bess the cow has four eyes. All four are looking at you."), line("Moo.")],
            (_, "market_stall") => vec![line("Nobody's minding the stall. Every apple is exactly the same size.")],
            (_, "fire_pit") => vec![line("The fire is warm, and makes no sound at all.")],
            ("home", "bed") | ("pips_house", "bed") => vec![
                line("You lie down for a moment. Health and potions restored."),
                Step::Rest,
            ],
            ("home", "fireplace") => vec![line("Dad's fire. It has been lit for as long as you can remember. You've never seen him light it.")],
            ("home", "chest") if !self.has("chest_home") => vec![
                Step::Set("chest_home"),
                line("A note: 'For emergencies. Love, Dad.' And 10 gold."),
                Step::Gold(10),
            ],
            ("pips_house", "chest") if !self.has("chest_pip") => vec![
                Step::Set("chest_pip"),
                line("Pip's diary. 'Day 1 of being {name}'s rival. They don't know yet.' Underneath it, 10 gold."),
                Step::Gold(10),
            ],
            (_, "chest") => vec![line("Empty.")],
            ("inn", "fireplace") => vec![line("A bard's lute hangs by the fire. Someone has scratched 'only knows one song' on it.")],
            ("hall", "bookshelf") => vec![line("'Ordinary Human Customs, Vol. 1'. Volume 2 is missing.")],
            ("hall", "desk") => vec![line("'Ordinary Human Customs, Vol. 2', open at the chapter 'Smiling, and When'.")],
            ("smithy", "forge") => vec![line("The coals glow. The smith tends them with whichever hand is free.")],
            ("smithy", "weapon_rack") => vec![line("Swords, a spear, and three gloves. Only one is a left.")],
            ("smithy", "anvil") => vec![line("A good anvil. Dented in three places at once.")],
            ("lodge", "cauldron") => vec![line("Soup. It smells of herbs and destiny.")],
            ("lodge", "herb_rack") => vec![line("Herbs for dinner. Elder Wenna has labelled them 'herbs'.")],
            ("cellar", "rat_hole") => vec![line("A rat hole, with a tiny throne just visible inside.")],
            _ => vec![line("Nothing special.")],
        }
    }

    /// After a fight is won.
    pub fn won(&self, fight: &str) -> Vec<Step> {
        match fight {
            "dummy" => vec![
                say("Pip", "Not bad, {name}! It took me two turns. Not that it's a contest."),
                say("Pip", "It's a bit of a contest."),
                say("Pip", "Hey, the quest board in the square has proper jobs now you've got a name. Go and read it!"),
                Step::Objective(if self.has("board") {
                    "Ask Mum about the rats (the inn)"
                } else {
                    "Read the quest board in the square"
                }),
            ],
            // a breather before the boss, so the King is a fair fight however the first two went
            "rats_2" => vec![
                line("Something big shuffles behind the rat hole. Something wearing a hat."),
                line("Mum's tonics are on the shelf here. You drink one and fill your pockets. Full health, 3 potions."),
                Step::Rest,
            ],
            "rat_king" => vec![
                line("The Rat King's crown rolls across the floor. It is a thimble."),
                Step::Objective("Tell Mum the cellar is clear (the inn)"),
            ],
            _ => vec![],
        }
    }

    pub fn pip_gate(&self) -> Vec<Step> {
        vec![
            say("Pip", "There you are! The guard says nobody goes to the Fields alone."),
            say("Pip", "So I'm coming with you. Not because you need help. For the rivalry."),
            say("Guard", "Two of you? ...Fine. Elder's orders say 'alone'. You are not alone. Off you go."),
            Step::Set("pip_joined"),
            Step::Recast,
            line("Pip joins you!"),
            line("END OF CHAPTER 1. The road east, to the Fields, opens in chapter 2."),
            Step::Objective("Chapter 2, the Fields, is on its way"),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every line fits in the dialogue box: at most four lines on the narrowest screen.
    #[test]
    fn every_line_fits_the_box() {
        fn walk(steps: &[Step], story: &Story) {
            for s in steps {
                match s {
                    Step::Say(_, text) => {
                        let lines = crate::font::wrap(&story.fill(text), crate::talk::TEXT_WIDTH);
                        assert!(lines.len() <= 3, "too long: {text}");
                    }
                    Step::Choose(options) => {
                        assert!(options.len() <= 4);
                        for (label, then) in options {
                            assert!(crate::font::width(label) <= crate::talk::CHOICE_WIDTH - 12.0, "{label}");
                            walk(then, story);
                        }
                    }
                    Step::Then(f) => walk(&f(story), story),
                    _ => {}
                }
            }
        }
        let mut story = Story {
            name: "Rowan".into(),
            ..default()
        };
        for stage in 0..4 {
            match stage {
                1 => story.class = Some(Class::Mage),
                2 => {
                    story.flags.extend(["dummy", "board", "rats_quest"].map(String::from));
                }
                3 => {
                    story.flags.extend(["rat_king", "rats_reported"].map(String::from));
                }
                _ => {}
            }
            for who in ["bram", "wenna", "pip", "hilde", "gorrin", "smith", "farmer", "guard"] {
                walk(&story.talk(who), &story);
            }
            for map in crate::map::MAP_NAMES {
                walk(&story.arrive(map), &story);
                for t in &crate::map::get(map).things {
                    walk(&story.look(&t.name, map), &story);
                }
            }
            for road in ["north", "east", "west"] {
                walk(&story.road_closed(road), &story);
            }
            for fight in ["dummy", "rats_1", "rats_2", "rat_king"] {
                walk(&story.won(fight), &story);
            }
            walk(&story.pip_gate(), &story);
        }
    }
}
