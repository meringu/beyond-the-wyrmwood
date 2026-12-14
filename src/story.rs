//! The story so far (saved with the game) and the chapters' script: what people say, what things are, which
//! fights are where, and what each step asks the player to do next.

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
    /// Experience points: the party's level comes from them.
    pub xp: i32,
    /// Pip's health, once Pip has joined.
    pub pip_hp: i32,
}

pub const MAX_POTIONS: i32 = 3;

/// The XP each level starts at: level 1 at 0, level 2 at 50, and so on.
pub const LEVEL_XP: [i32; 10] = [0, 50, 110, 190, 290, 410, 550, 710, 890, 1090];

/// Level for an amount of XP.
pub fn level_for(xp: i32) -> i32 {
    LEVEL_XP.iter().filter(|&&t| xp >= t).count() as i32
}

impl Class {
    fn base_hp(self) -> i32 {
        match self {
            Class::Fighter => 34,
            Class::Mage => 28,
            Class::Rogue => 30,
        }
    }

    fn base_attack(self) -> i32 {
        match self {
            Class::Fighter => 6,
            Class::Mage => 4,
            Class::Rogue => 5,
        }
    }

    /// Health gained each level.
    pub fn growth(self) -> i32 {
        match self {
            Class::Fighter => 5,
            Class::Mage => 3,
            Class::Rogue => 4,
        }
    }
}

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
            xp: 0,
            pip_hp: 0,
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
    /// The goal line becomes the next thing left to do (`Story::goal`).
    Goal,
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
    /// Walks about its spot.
    pub wanders: bool,
}

const RAT: &str = "textures/fields/field_rat.png";

impl Story {
    pub fn has(&self, flag: &str) -> bool {
        self.flags.contains(flag)
    }

    pub fn named(&self) -> bool {
        self.class.is_some()
    }

    pub fn level(&self) -> i32 {
        level_for(self.xp)
    }

    pub fn max_hp(&self) -> i32 {
        let base = self.class.map_or(20, |c| c.base_hp() + c.growth() * (self.level() - 1));
        base + if self.gear.contains("vest") { 8 } else { 0 }
    }

    pub fn attack(&self) -> i32 {
        let base = self.class.map_or(4, |c| c.base_attack() + self.level() - 1);
        base + if self.gear.contains("sword") { 2 } else { 0 }
    }

    /// Pip covers a role you don't: a Rogue, or a Fighter if you are the Rogue.
    pub fn pip_class(&self) -> Class {
        if self.class == Some(Class::Rogue) { Class::Fighter } else { Class::Rogue }
    }

    pub fn pip_max_hp(&self) -> i32 {
        let c = self.pip_class();
        c.base_hp() + c.growth() * (self.level() - 1)
    }

    pub fn pip_attack(&self) -> i32 {
        self.pip_class().base_attack() + self.level() - 1
    }

    /// Your skill upgrade, if you have chosen one.
    pub fn upgrade(&self) -> Option<crate::battle::rules::Upgrade> {
        let class = self.class?;
        crate::battle::rules::Upgrade::of(class).into_iter().find(|u| self.has(u.flag()))
    }

    /// Pip's, from level 4: the second of Pip's class, good against herds.
    pub fn pip_upgrade(&self) -> Option<crate::battle::rules::Upgrade> {
        (self.level() >= 4).then(|| crate::battle::rules::Upgrade::of(self.pip_class())[1])
    }

    /// Full health for everyone and three potions.
    pub fn rest(&mut self) {
        self.hp = self.max_hp();
        self.pip_hp = self.pip_max_hp();
        self.potions = MAX_POTIONS;
    }

    /// Bring a chapter 1 save up to date: XP for the fights it has won, Pip's health, and, if Pip has joined,
    /// the chapter 2 jobs Pip would have mentioned at the gate.
    pub fn from_chapter_one(&mut self) {
        self.xp = crate::battle::rules::FIGHTS
            .iter()
            .filter(|f| self.has(f))
            .map(|f| crate::battle::rules::reward(f).1)
            .sum();
        self.pip_hp = self.pip_max_hp();
        if self.has("pip_joined") {
            self.flags.insert("herbs_quest".into());
            self.objective = self.goal();
        }
    }

    /// How many bunches of sage have been picked.
    pub fn sage(&self) -> usize {
        ["sage_1", "sage_2", "sage_3"].iter().filter(|f| self.has(f)).count()
    }

    /// The next thing left to do, from chapter 2 on (chapter 1 sets its goals as it goes).
    pub fn goal(&self) -> String {
        let has = |f: &str| self.has(f);
        if !has("pip_joined") {
            return self.objective.clone();
        }
        let line = if has("ch3_done") {
            "Chapter 4, Millrun River, is on its way"
        } else if has("ch2_done") {
            let rumps = self.rumps();
            return if !has("rook_met") {
                "Find Rook's camp in Boarback Woods (east of the Fields)".into()
            } else if rumps >= 10 {
                "Take the rumps to Mum (the inn)".into()
            } else if rumps >= 8 && !has("boar_chief") {
                "Beat the Boar Chief in its den (north-east)".into()
            } else {
                format!("Hunt boars for rumps ({rumps} of 10)")
            };
        } else if !has("bess_quest") {
            "Ask Farmer Dunn about Bess (by the paddock)"
        } else if !has("scarecrow") && !has("vet_met") {
            "Find the vet in the Fields (east road)"
        } else if !has("scarecrow") {
            "Find Whiskers in the crop field (south of the road)"
        } else if !has("whiskers_home") {
            "Bring Whiskers back to the vet"
        } else if !has("tonic") {
            "Ask the vet about Bess"
        } else if !has("bess_cured") {
            "Give Bess the tonic (the paddock in town)"
        } else if self.sage() < 3 {
            return format!("Pick wild sage in the Fields ({} of 3)", self.sage());
        } else {
            "Take the sage to Mum (the inn)"
        };
        line.to_string()
    }

    /// Boar rumps from the woods: one a boar, the Chief's counts as two.
    pub fn rumps(&self) -> usize {
        ["boars_west", "boars_camp", "boars_hollow", "boars_ridge", "boar_chief"].iter().filter(|f| self.has(f)).count() * 2
    }

    /// The first skill upgrade, once you reach level 4: you choose; Pip says which Pip took.
    fn upgrade_choice(&self) -> Vec<Step> {
        use crate::battle::rules::Upgrade;
        let Some(class) = self.class else { return vec![] };
        if self.level() < 4 || self.upgrade().is_some() {
            return vec![];
        }
        let [a, b] = Upgrade::of(class);
        let mut s = vec![
            line("You can learn a skill upgrade. Choose one:"),
            Step::Say("", format!("{}: {}", a.name(), a.text())),
            Step::Say("", format!("{}: {}", b.name(), b.text())),
            Step::Choose(vec![(a.name().to_string(), vec![Step::Set(a.flag())]), (b.name().to_string(), vec![Step::Set(b.flag())])]),
        ];
        if let Some(p) = self.pip_upgrade() {
            s.push(Step::Say("Pip", format!("I'm learning {}. {} Obviously.", p.name(), p.text())));
        }
        s
    }

    /// Chapter 2 ends with Bess cured and the sage delivered, whichever comes last.
    fn chapter_two_end(&self) -> Vec<Step> {
        if !(self.has("bess_cured") && self.has("herbs_done")) || self.has("ch2_done") {
            return vec![Step::Goal];
        }
        vec![
            Step::Set("ch2_done"),
            say("Pip", "Cat found, cow fixed, dinner sorted. We're basically heroes now."),
            line("END OF CHAPTER 2."),
            line("CHAPTER 3: BOARBACK WOODS"),
            say("Hilde", "Oh, and the Harvest Feast! I need ten boar rumps. Ten. It's always ten."),
            say("Hilde", "Rook, the hunter in Boarback Woods, owes me a favour. Past the Fields, east."),
            say("Pip", "Ten Boar Rumps. I've been practising my boar face."),
            Step::Goal,
        ]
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
            "whiskers" => self.has("whiskers_home"),
            "sage_1" | "sage_2" | "sage_3" => !self.has(who),
            _ => true,
        }
    }

    /// Things a quest sends you to find right now: they twinkle on the map (src/map/objects.rs), so they can't
    /// pass for the scenery around them (Henry 2026-12-14: the sage looked like every other bush).
    pub fn wanted(&self, who: &str) -> bool {
        match who {
            "sage_1" | "sage_2" | "sage_3" => self.has("herbs_quest") && !self.has(who),
            _ => false,
        }
    }

    /// The foes still standing on a map: the map's own (in its file), and the cellar's rats once you're after them.
    pub fn foes(&self, map: &str) -> Vec<FoeSpawn> {
        let mut out: Vec<FoeSpawn> = crate::map::get(map)
            .foes
            .iter()
            .filter(|f| crate::map::MAPS.contains_key(map) && !self.has(&f.name))
            .map(|f| FoeSpawn {
                id: f.name.as_str(),
                sprite: f.sprite.as_str(),
                feet: Vec2::new(f.x, f.y),
                wanders: f.name != "scarecrow" && f.name != "boar_chief",
            })
            .collect();
        if map == "cellar" && self.has("rats_quest") {
            for (id, x, y) in [("rats_1", 104.0, 44.0), ("rats_2", 184.0, 64.0), ("rat_king", 222.0, 88.0)] {
                if !self.has(id) {
                    out.push(FoeSpawn {
                        id,
                        sprite: RAT,
                        feet: Vec2::new(x, y),
                        wanders: false,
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
            "fields" if !self.has("fields_seen") => vec![
                Step::Set("fields_seen"),
                line("Hearthvale Fields. Crops, cows, crows. Everything a field should have, and slightly more."),
                say("Pip", "Mind the crows. And the rats. And the cows, a bit. They stare."),
                line("Pip fights beside you now. Tap a foe to fight it, or walk round it."),
                Step::Goal,
            ],
            "woods" if !self.has("woods_seen") => vec![
                Step::Set("woods_seen"),
                line("Boarback Woods. Pine, moss and a smell like a farmyard that has given up on being a farmyard."),
                say("Pip", "Rook's camp is along the path somewhere. First to five rumps wins."),
                say("Pip", "There's no prize. The winning is the prize."),
                Step::Goal,
            ],
            "cellar" if self.has("rats_quest") && !self.has("cellar_seen") => vec![
                Step::Set("cellar_seen"),
                line("It smells of old cheese and ambition. Something squeaks in a very regal way."),
                line("Walk into a rat, or tap it, to fight. You can rest on Mum's stew upstairs."),
            ],
            _ => vec![],
        }
    }

    /// What stops you at the end of a road, if it's closed: the lines saying why. `None`: the road is open.
    pub fn road_closed(&self, door: &str) -> Option<Vec<Step>> {
        Some(match door {
            "east_road" if self.has("pip_joined") => return None,
            "east_road" => vec![say("Guard", "Nobody goes to the Fields alone. Elder's orders.")],
            "north" => vec![say("Guard", "The Old Mine is closed. For your safety. Move along, small... villager.")],
            "woods" if self.has("ch2_done") => return None,
            "woods" => vec![
                line("The road runs on into Boarback Woods. Something grunts in there. Several somethings."),
                say("Pip", "Let's sort out Bess and Mum's sage first. The woods aren't going anywhere."),
            ],
            "river" => vec![
                line("The path runs on east to the Millrun. You can hear the mill wheel, turning and grinding nothing."),
                say("Pip", "Rumps first. (Chapter 4 is on its way.)"),
            ],
            "west" => vec![line("The road west leads to the Millrun. The bridge is out again. It's always out.")],
            _ => return None,
        })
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
            "farmer" => self.farmer(),
            "vet" => self.vet(),
            "rook" => self.rook(),
            "whiskers" => vec![line("Whiskers purrs. All four ears turn towards you, one pair at a time.")],
            "sage_1" => self.sage_pick("sage_1"),
            "sage_2" => self.sage_pick("sage_2"),
            "sage_3" => self.sage_pick("sage_3"),
            "guard" => vec![say("Guard", "Move along. Nothing to see. Everything is normal.")],
            _ => vec![line("They nod politely.")],
        }
    }

    fn rook(&self) -> Vec<Step> {
        if !self.has("rook_met") {
            return vec![
                Step::Set("rook_met"),
                say("Rook", "Hilde's kid. And Pip. Rumps for the feast? Course it is. Ten, is it?"),
                say("Rook", "It's always ten. Ten boars a season come out of these woods. Every season."),
                say("Rook", "Same ten, I'd swear. Same scar on the big one. Don't ask me how."),
                say("Rook", "Boars are easy, if you guard when one paws the ground. Or knock it off its feet first."),
                say("Rook", "Four herds of two in the clearings. Each one you beat, that's a rump. The Chief's in its den, north-east. Its rump counts double."),
                Step::Goal,
            ];
        }
        match self.rumps() {
            10 => vec![say("Rook", "Ten. Right on time. Take them to Hilde before they start looking at you.")],
            n => vec![Step::Say("Rook", format!("{n} of 10. Guard when they paw the ground. I keep telling everyone."))],
        }
    }

    fn farmer(&self) -> Vec<Step> {
        if !self.has("pip_joined") {
            return vec![
                say("Farmer Dunn", "That's Bess. Best cow in the valley."),
                say("Farmer Dunn", "Four eyes? The vet says that's perfectly normal. He says it very quickly. Every time."),
            ];
        }
        if !self.has("bess_quest") {
            return vec![
                say("Farmer Dunn", "{name}! Pip! It's Bess. She's gone off her hay."),
                say("Farmer Dunn", "She just stands there staring at the sky. And she hums. Cows don't hum."),
                say("Farmer Dunn", "Vet Hollis lives out in the Fields, east road, past my barn. Fetch him? I'll pay."),
                Step::Set("bess_quest"),
                Step::Goal,
            ];
        }
        if self.has("bess_cured") {
            return vec![say("Farmer Dunn", "Bess is mooing again. Mostly in the right order.")];
        }
        if self.has("tonic") {
            return vec![say("Farmer Dunn", "Is that the vet's tonic? Give it to Bess, she's just there. Tap her.")];
        }
        vec![say("Farmer Dunn", "Did you find the vet? East road, past my barn. Listen to her. Hmmmmm.")]
    }

    fn vet(&self) -> Vec<Step> {
        let found = self.has("scarecrow");
        let mut s = vec![];
        if !self.has("vet_met") {
            s.push(Step::Set("vet_met"));
            s.push(say("Vet Hollis", "Hello? Oh. Visitors. I'm the vet. Hollis. Cows, mostly. Some goats."));
            if !found {
                if self.has("bess_quest") {
                    s.push(say("Vet Hollis", "Bess is humming? I'd come, but I can't. Whiskers is missing."));
                }
                s.extend([
                    say("Vet Hollis", "My cat. Grey, four ears. Perfectly normal number of ears. She chased the crows."),
                    say("Vet Hollis", "Into the crop field, south of the road. I can't think without her. Please?"),
                    Step::Goal,
                ]);
                return s;
            }
        }
        if !found {
            return vec![say("Vet Hollis", "Whiskers went after the crows, into the crop field, south of the road. Please hurry.")];
        }
        if !self.has("whiskers_home") {
            s.extend([
                say("Vet Hollis", "Whiskers! You found her! Oh, all four of her ears are fine. Thank you."),
                line("Whiskers jumps down and sits by the door, as if she'd never been gone."),
                Step::Set("whiskers_home"),
                Step::Recast,
                Step::Gold(10),
            ]);
        }
        if self.has("tonic") {
            s.push(say("Vet Hollis", "Bess? Perfectly normal. All of it. Very normal."));
            return s;
        }
        if !self.has("bess_quest") {
            s.push(say("Vet Hollis", "If any of Dunn's cows need me, you know where I am. Right here. Always."));
            s.push(Step::Goal);
            return s;
        }
        s.extend([
            say("Vet Hollis", "Now. Bess. Humming, you say? And staring at the sky?"),
            say("Vet Hollis", "Perfectly normal."),
            line("He says it very quickly."),
            say("Vet Hollis", "Give her this tonic. She'll be right as rain. Don't tell anyone about the humming."),
            Step::Set("tonic"),
            line("You got Bess's tonic."),
            Step::Goal,
        ]);
        s
    }

    fn sage_pick(&self, which: &'static str) -> Vec<Step> {
        if !self.has("herbs_quest") {
            return vec![line("Wild sage. Mum says it goes with everything.")];
        }
        vec![
            Step::Set(which),
            Step::Recast,
            Step::Then(|st: &Story| {
                let n = st.sage();
                let mut s = vec![Step::Say("", format!("You pick a bunch of wild sage. ({n} of 3)"))];
                if n == 3 {
                    s.push(say("Pip", "That's three. Your mum will be thrilled. She'll pretend not to be."));
                }
                s.push(Step::Goal);
                s
            }),
        ]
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
        if self.has("herbs_quest") && !self.has("herbs_done") {
            if self.sage() < 3 {
                s.push(Step::Say(
                    "Hilde",
                    format!("Three bunches of sage, love. It grows wild in the Fields. You've got {}.", self.sage()),
                ));
                return s;
            }
            s.extend([
                say("Hilde", "Sage! Three bunches! You remembered. And it's the good kind."),
                say("Hilde", "Dinner's at six. It's always at six. Here, for your trouble."),
                Step::Gold(15),
                Step::Set("herbs_done"),
                Step::Rest,
                line("You have dinner. Health and potions restored."),
                Step::Then(|st: &Story| st.chapter_two_end()),
            ]);
            return s;
        }
        if self.has("ch2_done") && !self.has("ch3_done") {
            if self.rumps() < 10 {
                s.push(Step::Say("Hilde", format!("Ten rumps, love. Rook's in Boarback Woods, past the Fields. You've got {}.", self.rumps())));
                return s;
            }
            s.extend([
                say("Hilde", "Ten rumps! Each one exactly the same size. Isn't that handy."),
                say("Hilde", "That's the feast sorted. Here, for your trouble. And sit down, you're having dinner."),
                Step::Gold(30),
                Step::Rest,
                line("You have dinner. Health and potions restored."),
                say("Pip", "Five each. A draw. I demand a rematch."),
                Step::Set("ch3_done"),
                line("END OF CHAPTER 3. The Millrun opens in chapter 4."),
                Step::Goal,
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
                    line("LOST CAT: answers to Whiskers. Has four ears? See Vet Hollis, the Fields."),
                    line("TEN BOAR RUMPS: Boarback Woods, past the Fields. THE CENSUS: the Mayor would like to count you. Again."),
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
            ("woods", "teepee") => vec![line("Rook's tent. A bow, a pot and a calendar with every season circled.")],
            ("woods", "fire_pit") => vec![line("Rook's fire. Something is smoking over it. It smells like a rump.")],
            ("woods", "drying_rack") => vec![
                line("A notch-stick hangs on the rack: a row of ten notches for every year, as far back as the stick goes."),
            ],
            ("woods", "den") if self.has("boar_chief") => {
                vec![line("The tag says B-07. RESTOCK: SEASONAL. The straw underneath is laid out in a perfect square.")]
            }
            ("woods", "den") => vec![line("The den. It smells of boar and, faintly, of hot metal.")],
            ("woods", "log") => vec![line("A mossy log. The moss is very green. Suspiciously evenly green.")],
            ("fields", "signpost") => vec![line("WEST: Hearthvale. EAST: Boarback Woods. SOUTH: crops. NORTH: also crops, eventually.")],
            (_, "signpost") => vec![line("WEST: Millrun. EAST: the Fields. NORTH: Old Mine. SOUTH: the Wyrmwood (DON'T).")],
            ("fields", "barn") => vec![line("Farmer Dunn's barn. The doors are shut. Inside, something hums. Probably a cow.")],
            ("fields", "hay_bale") => vec![line("A hay bale, rolled so neatly the straw all points the same way.")],
            ("fields", "vet_cottage") => vec![line(
                "A note pinned by the door: 'Specimen B. Ocular count: 4. Within tolerance.' Very neat handwriting.",
            )],
            ("fields", "cow") => vec![
                line("Dunn's herd. Every cow has four eyes, and every cow turns its head when you move. All at once."),
            ],
            (_, "cow") if self.has("tonic") && !self.has("bess_cured") => vec![
                line("You give Bess the tonic. She drinks it all, and stops humming at once."),
                line("For a moment her four eyes blink in turn, left to right. Then she moos."),
                say("Farmer Dunn", "She's mooing! Proper mooing! Thank you both. Here's what I promised."),
                Step::Gold(25),
                Step::Set("bess_cured"),
                Step::Then(|st: &Story| st.chapter_two_end()),
            ],
            (_, "cow") if self.has("bess_quest") && !self.has("bess_cured") => {
                vec![line("Bess stares at the sky with all four eyes. She is humming. It's a very steady note.")]
            }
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
        let mut s = self.upgrade_choice();
        s.extend(self.won_lines(fight));
        s
    }

    fn won_lines(&self, fight: &str) -> Vec<Step> {
        match fight {
            "boar_chief" => vec![
                line("The Boar Chief lies down, slowly, like something switching off."),
                line("In the straw of its den: a metal tag. \"B-07. RESTOCK: SEASONAL.\""),
                say("Pip", "That's two rumps. Big ones. We'll call it one each."),
                Step::Goal,
            ],
            id if id.starts_with("boars_") => vec![
                line("The boars lie down side by side, in a neat row."),
                Step::Say("Pip", format!("That's {} rumps. I'm counting half of them as mine.", self.rumps())),
                Step::Goal,
            ],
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
            "crows_road" => vec![say("Pip", "Two crows. I got one of them. Well. I scared one of them.")],
            "scarecrow" => vec![
                line("The scarecrow falls apart in a heap of straw. Wound round its pole: thin copper wire, warm to the touch."),
                line("A grey cat with four ears drops into your arms. Her collar says WHISKERS. RETURN TO VET HOLLIS."),
                say("Pip", "Scarecrows don't do that. Do they? They don't do that."),
                Step::Goal,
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
            Step::Set("herbs_quest"),
            Step::Rest,
            Step::Recast,
            line("Pip joins you! Pip fights beside you from now on."),
            say("Pip", "Oh, and your mum says bring back herbs for dinner. Three bunches of wild sage, from the Fields."),
            say("Pip", "And Farmer Dunn's been shouting about Bess all morning. He's by the paddock."),
            Step::Goal,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The flags a player gathers, in the order chapters 1 and 2 hand them out.
    const ALONG: &[&[&str]] = &[
        &[],
        &["intro"],
        &["dummy", "board"],
        &["rats_quest"],
        &["rats_1", "rats_2", "rat_king", "rats_reported"],
        &["pip_joined", "herbs_quest"],
        &["bess_quest", "fields_seen"],
        &["vet_met", "sage_1", "crows_road"],
        &["scarecrow", "sage_2"],
        &["whiskers_home", "tonic"],
        &["bess_cured", "sage_3"],
        &["herbs_done", "ch2_done"],
        &["woods_seen", "rook_met", "boars_west"],
        &["up_flood", "boars_camp", "boars_hollow", "boars_ridge"],
        &["boar_chief"],
        &["ch3_done"],
    ];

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

    /// Every line fits in the dialogue box: at most three lines on the narrowest screen.
    #[test]
    fn every_line_fits_the_box() {
        let mut story = Story {
            name: "Rowan".into(),
            ..default()
        };
        for (stage, flags) in ALONG.iter().enumerate() {
            if stage == 2 {
                story.class = Some(Class::Mage);
            }
            story.flags.extend(flags.iter().map(|f| f.to_string()));
            for who in ["bram", "wenna", "pip", "hilde", "gorrin", "smith", "farmer", "guard", "vet", "whiskers", "sage_1", "rook"] {
                walk(&story.talk(who), &story);
            }
            for map in crate::map::MAP_NAMES {
                walk(&story.arrive(map), &story);
                for t in &crate::map::get(map).things {
                    walk(&story.look(&t.name, map), &story);
                }
            }
            for road in ["north", "east_road", "west", "woods", "river"] {
                walk(&story.road_closed(road).unwrap_or_default(), &story);
            }
            for fight in crate::battle::rules::FIGHTS {
                walk(&story.won(fight), &story);
            }
            walk(&story.pip_gate(), &story);
            assert!(crate::font::width(&story.goal()) < 300.0, "{}", story.goal());
        }
    }

    /// What a quest sends you to find twinkles while you need it, and only then (Henry 2026-12-14: the sage
    /// looked like every other bush). A new kind of pickup goes on `wanted`'s list and in this test.
    #[test]
    fn quest_finds_twinkle_while_wanted() {
        let mut story = Story::default();
        let pickups: Vec<String> = crate::map::MAPS
            .values()
            .flat_map(|m| m.people.iter())
            .filter(|p| p.name.starts_with("sage_"))
            .map(|p| p.name.clone())
            .collect();
        assert_eq!(pickups.len(), 3);
        for p in &pickups {
            assert!(!story.wanted(p), "{p} twinkles before the quest");
        }
        story.flags.insert("herbs_quest".into());
        for p in &pickups {
            assert!(story.wanted(p), "{p} doesn't twinkle during the quest");
            story.flags.insert(p.clone());
            assert!(!story.wanted(p), "{p} still twinkles once picked");
        }
    }

    /// At every point of chapters 2 and 3, the goal line names something that can be done now, and doing
    /// everything it names in turn finishes the chapter.
    #[test]
    fn the_goal_line_never_strands_you() {
        let mut story = Story {
            name: "Rowan".into(),
            class: Some(Class::Rogue),
            ..default()
        };
        story.flags.extend(ALONG[..5].iter().flat_map(|f| f.iter()).map(|f| f.to_string()));
        // play the steps the goal line asks for, the way a player who only reads it would
        let apply = |story: &mut Story, steps: Vec<Step>| {
            let mut queue: std::collections::VecDeque<Step> = steps.into();
            while let Some(step) = queue.pop_front() {
                match step {
                    Step::Set(f) => {
                        story.flags.insert(f.to_string());
                    }
                    Step::Goal => story.objective = story.goal(),
                    Step::Then(f) => {
                        for s in f(story).into_iter().rev() {
                            queue.push_front(s);
                        }
                    }
                    _ => {}
                }
            }
        };
        let pip = story.pip_gate();
        apply(&mut story, pip);
        for _ in 0..40 {
            let goal = story.objective.clone();
            if goal.starts_with("Chapter 4") {
                return;
            }
            let steps = if goal.contains("Farmer Dunn") {
                story.talk("farmer")
            } else if goal.contains("Find the vet") || goal.contains("back to the vet") || goal.contains("vet about") {
                story.talk("vet")
            } else if goal.contains("Whiskers in the crop field") {
                vec![Step::Set("scarecrow"), Step::Then(|s: &Story| s.won("scarecrow"))]
            } else if goal.contains("tonic") {
                story.look("cow", "hearthvale")
            } else if goal.contains("Pick wild sage") {
                let next = ["sage_1", "sage_2", "sage_3"].into_iter().find(|f| !story.has(f)).unwrap();
                story.talk(next)
            } else if goal.contains("to Mum") {
                story.talk("hilde")
            } else if goal.contains("Rook's camp") {
                story.talk("rook")
            } else if goal.contains("Hunt boars") {
                let next = ["boars_west", "boars_camp", "boars_hollow", "boars_ridge"].into_iter().find(|f| !story.has(f)).unwrap();
                story.flags.insert(next.into());
                story.won(next)
            } else if goal.contains("Boar Chief") {
                story.flags.insert("boar_chief".into());
                story.won("boar_chief")
            } else {
                panic!("nothing to do for the goal {goal:?}");
            };
            apply(&mut story, steps);
            assert!(story.objective != goal || goal.starts_with("Hunt boars"), "stuck on {goal:?}");
        }
        panic!("chapter 3 never ended: {:?}", story.objective);
    }

    #[test]
    fn levels_come_from_xp() {
        assert_eq!(level_for(0), 1);
        assert_eq!(level_for(49), 1);
        assert_eq!(level_for(50), 2);
        assert_eq!(level_for(110), 3);
        let mut s = Story {
            class: Some(Class::Fighter),
            ..default()
        };
        let (hp, atk) = (s.max_hp(), s.attack());
        s.xp = 50;
        assert_eq!((s.max_hp(), s.attack()), (hp + 5, atk + 1));
        assert_eq!(s.pip_class(), Class::Rogue);
        s.class = Some(Class::Rogue);
        assert_eq!(s.pip_class(), Class::Fighter);
    }
}
