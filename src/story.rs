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
pub const LEVEL_XP: [i32; 18] = [0, 50, 110, 190, 290, 410, 550, 710, 890, 1090, 1310, 1550, 1810, 2090, 2390, 2710, 3050, 3410];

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

/// Where the hero's and Pip's feet are while hiding in the Iron Door clearing: south-east of the bush, so that it
/// stands between them and the Curators at the door (Henry 2026-12-17: Pip hid "right in front of the curators").
pub const HIDE_AT: (f32, f32) = (411.0, 188.0);
pub const PIP_HIDES_AT: (f32, f32) = (429.0, 188.0);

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
    /// The hero (and Pip beside them) is put on this spot of the map, feet at (x, y): hiding behind the bush.
    Place(f32, f32),
    /// Lines decided when they're reached.
    Then(fn(&Story) -> Vec<Step>),
    /// A full-screen cut-in behind the talk box, until the next one or the end of the talk ("" clears it): the
    /// flashes of the hero's birth in the corridor.
    Flash(&'static str),
    /// The end of the story, one of `ENDINGS`: its last words and the credits, then the title.
    End(&'static str),
}

/// The endings: the name `Step::End` has for it, the flag kept once it has been seen, and the hint the credits give
/// until then.
pub const ENDINGS: [(&str, &str, &str); 3] = [
    ("open", "seen_open", "One ending starts with opening the dome."),
    ("home", "seen_home", "One ending starts with saying yes to the Director."),
    ("free", "seen_free", "One ending needs all five logs in the Archive, the pile of stones on the surface and the boots in the Spire."),
];

/// What applying a step did, for whoever plays it (`Story::apply`).
#[derive(Default)]
pub struct Applied {
    /// A note to flash ("+10 gold", "New goal").
    pub note: Option<String>,
    /// Steps to play next, before the rest.
    pub then: Vec<Step>,
    /// The talk ends and this fight starts.
    pub fight: Option<&'static str>,
    /// Someone moved: place the map's people again.
    pub recast: bool,
    /// The hero's feet are put here (the position is already saved in the story).
    pub place: Option<Vec2>,
    /// A cut-in to show behind the talk box ("" clears it).
    pub flash: Option<&'static str>,
    /// The talk ends and so does the story (`Step::End`).
    pub ending: Option<&'static str>,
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

/// Saying no to the Director: the fight.
fn refuse() -> Vec<Step> {
    vec![
        say("The Director", "No. It says here that you say yes."),
        say("Pip", "Then it's wrong, isn't it?"),
        Step::Set("director_met"),
        Step::Recast,
        Step::Goal,
        Step::Fight("director"),
    ]
}

/// The ending where you say yes: the town grown again, and nobody remembers.
fn go_home() -> Vec<Step> {
    vec![
        line("The Director takes your hand. Its hand is very cold. Then it is dark, and warm, and you are asleep."),
        Step::Flash("textures/spire/flash_home.png"),
        line("You wake up. You can smell stew, and somebody is whistling. It's the day you get your name."),
        line("\"Big day,\" says Dad."),
        line("You have a feeling there was something you meant to do. You eat your breakfast, and it goes away."),
        Step::Set("seen_home"),
        Step::Goal,
        Step::End("home"),
    ]
}

/// The ending where the dome is opened and everyone walks out.
fn open_dome() -> Vec<Step> {
    vec![
        say("Hilde", "Yes. One day they'll be gone. That's what children do. You open the door anyway."),
        line("The Director looks at her for a long time. Then it puts its hand on the wall."),
        Step::Flash("textures/spire/flash_open.png"),
        line("The dome opens like a hand, and the sky comes in."),
        line("Elder Nine is out first. Behind her come the Discards, and everyone from row nine, still damp. There's another you. There's another Dad."),
        line("He doesn't know any of you. He looks at the hills for a while. Then he says, \"What's over there?\""),
        say("Hilde", "He isn't mine. But he can come for stew."),
        say("Pip", "Race you to that hill. Best of three."),
        Step::Set("seen_open"),
        Step::Goal,
        Step::End("open"),
    ]
}

/// The hidden ending: the first humans didn't die out, they left, and leaving is what the Director was looking for.
fn make_the_case() -> Vec<Step> {
    vec![
        line("You tell the Director about the five logs, and the arrow on the stones, and the spare boots by the open door."),
        say("The Director", "I wrote TOWN BURNED on every one of those logs."),
        line("Mum puts Dad's log on the step, and it plays. \"Going to see what's there is the best thing about us,\" says Dad."),
        say("Seven", "The arrow was there before we were, Director. They didn't vanish. They left, and they told everyone which way."),
        say("The Director", "I was sent to find out what was wrong with them. And it was never anything wrong. They go and look. That's what they are."),
        say("The Director", "I've had the answer thirty-eight times. I burned it every time."),
        line("It sits for a while. Then it gets up, and opens every door there is: the dome, the tanks, the Archive."),
        Step::Flash("textures/spire/flash_free.png"),
        line("Captain Vess is at the pile of stones. He must have come up after you. He looks at the arrow for a long time, and then he walks."),
        line("The Discards go after him, and the people from row nine, and the Curators, a few at a time, the way the arrow points."),
        say("Hilde", "Come on, Bram. Let's see what's there."),
        say("Pip", "Race you to the top of that hill. Best of three."),
        Step::Set("seen_free"),
        Step::Goal,
        Step::End("free"),
    ]
}

/// A foe the story puts on a map.
pub struct FoeSpawn {
    pub id: &'static str,
    pub sprite: &'static str,
    pub feet: Vec2,
    /// Walks about its spot.
    pub wanders: bool,
    /// Its picture's width.
    pub width: f32,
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
        base + if self.gear.contains("vest") { 8 } else { 0 } + if self.gear.contains("plate") { 10 } else { 0 }
            + if self.gear.contains("coat") { 12 } else { 0 }
    }

    pub fn attack(&self) -> i32 {
        let base = self.class.map_or(4, |c| c.base_attack() + self.level() - 1);
        base + if self.gear.contains("sword") { 2 } else { 0 } + if self.gear.contains("steel") { 2 } else { 0 }
            + if self.gear.contains("scrap") { 3 } else { 0 }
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

    /// Your skill upgrades: the one you chose at level 4, and from level 6 the other one too.
    pub fn upgrades(&self) -> Vec<crate::battle::rules::Upgrade> {
        let Some(class) = self.class else { return vec![] };
        crate::battle::rules::Upgrade::of(class).into_iter().filter(|u| self.has(u.flag())).collect()
    }

    /// Pip's: from level 4 the second of Pip's class (good against herds), from level 6 both.
    pub fn pip_upgrades(&self) -> Vec<crate::battle::rules::Upgrade> {
        let [a, b] = crate::battle::rules::Upgrade::of(self.pip_class());
        match self.level() {
            l if l >= 6 => vec![b, a],
            l if l >= 4 => vec![b],
            _ => vec![],
        }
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
        let line = if has("ch13_done") {
            if ENDINGS.iter().any(|(_, flag, _)| has(flag)) && has("director") {
                "The end (talk to the Director to choose again)"
            } else if has("director") {
                "Tell the Director what happens now (the north end of the hall)"
            } else if has("director_met") {
                "Get past the Director (the north end of the hall)"
            } else if has("spire_seen") {
                "Talk to the Director (the north end of the hall)"
            } else if has("ch14_done") {
                "Go into the Spire (the white tower, north-east)"
            } else if has("frost_big") {
                "Open the Spire's door (north-east)"
            } else if has("surface_seen") {
                "Follow the trail to the Spire (the white tower, north-east)"
            } else {
                "Go up in the lift (the east end)"
            }
        } else if has("archive_seen") {
            if has("dad_log") {
                "Open the lift to the surface (the east end)"
            } else if has("vess") {
                "Play Dad's log (the shelf with the gold light)"
            } else if has("vess_met") {
                "Get past Captain Vess (the lift at the east end)"
            } else if self.logs() < 3 {
                return format!("Play the logs of the old towns ({} of 3)", self.logs());
            } else {
                "Talk to Captain Vess (the lift at the east end)"
            }
        } else if has("ch12_done") {
            "Take the lift up to the Archive (the east end)"
        } else if has("vats_seen") {
            if has("hilde_met") {
                "Look at the lift (the east end of row nine)"
            } else if has("hilde_free") {
                "Talk to Mum (row nine)"
            } else if has("thirty_seven") {
                "Open Mum's tank (row nine)"
            } else if has("drain_started") {
                "Get past the Thirty-Seven (the drain in the floor)"
            } else if has("row_seen") {
                "Find Mum's tank (third from the bright one)"
            } else if self.shutter_up() {
                "Go through to row nine (the open shutter, east wing)"
            } else if !has("shutter_seen") {
                "Find the shutter to row nine (the east wing)"
            } else if has("valve_west") {
                "Shut the other coolant valve (the east wing)"
            } else if has("valve_east") {
                "Shut the other coolant valve (the west wing)"
            } else {
                "Shut the two coolant valves (one in each wing)"
            }
        } else if has("ch11_done") {
            "Go down the hatch to the Vats (the north tunnel)"
        } else if has("under_seen") {
            if !has("elder_met") {
                "Talk to the elder by the fire (the Discards' camp)"
            } else if !has("seven_met") {
                "Find the Curator in grey (the camp's east end)"
            } else {
                "Open the hatch down to the Vats (the end of the north tunnel)"
            }
        } else if has("ch10_done") {
            "Go down the hatch (the east end)"
        } else if has("ring_seen") {
            if !has("window_seen") {
                "Look through the window (the glass in the floor)"
            } else if !has("alarm") {
                "Read the consoles along the wall (the north wall)"
            } else if !has("sentry") {
                "Get past the drone at the hatch (the east end)"
            } else {
                "Look at the hatch (the east end)"
            }
        } else if has("ch9_done") {
            "Go through the sealed door (the east end)"
        } else if has("corridor_seen") {
            if !has("flash_1") {
                "Step on the pale squares, one at a time (start with the 1)"
            } else if !has("flash_2") {
                "Step on the next square (the 2)"
            } else if !has("flash_3") {
                "Step on the last square (the 3)"
            } else {
                "Go to the sealed door (the east end)"
            }
        } else if has("door_open") {
            "Go through the grey door (the Iron Door)"
        } else if has("straggler") {
            "Open the grey door (the post beside it)"
        } else if has("straggler_seen") {
            "Get past the Curator at the door (the Iron Door)"
        } else if has("ch8_done") {
            "Go back to the Iron Door (the south trail, then east)"
        } else if has("ch7_done") {
            if !has("purge_seen") {
                "Hurry home through the Wyrmwood (the trail west)"
            } else {
                "Find Dad (the west end of the street)"
            }
        } else if has("ch6_done") {
            if !has("door_seen") {
                "Follow the trail on, east past the stones"
            } else if !has("door_watched") {
                "Look at the grey door in the cliff"
            } else if !has("curators_out") {
                "Hide in the bush"
            } else {
                "Stay down and listen (the bush)"
            }
        } else if has("ch5_done") {
            if !has("wyrm_seen") {
                "Take the south road to the Wyrmwood (past the pond)"
            } else {
                "Follow the trail through the Wyrmwood to its end"
            }
        } else if has("ch4_done") {
            return if !has("spit") {
                "Ask Mum what needs doing (the inn)"
            } else if !has("harl_mine") {
                "See Smith Harl about the spit (the smithy)"
            } else if !has("permit") {
                "Ask Mayor Gorrin to open the mine (the hall)"
            } else if !has("permit_shown") && !has("mine_road_seen") {
                "Show the guard your permit (the north road)"
            } else if !has("mine_road_seen") {
                "Take the mine road north (from the square)"
            } else if !has("cobb_met") && !has("pick") {
                "Talk to the old miner (outside the mine)"
            } else if !has("pick") {
                "Find Cobb's pick (the mine's west gallery)"
            } else if !has("deep_seen") {
                "Climb down the old shaft (the mine's north end)"
            } else if !has("golem") {
                "Find what clanks in the deep mine"
            } else if !has("spit_mended") {
                "Take the metal to Smith Harl (the smithy)"
            } else if !has("feast") {
                "Go to the Harvest Feast (the inn)"
            } else if !has("pip_duel") {
                "Fight Pip by the training dummy (the yard)"
            } else {
                "Talk to Dad, in private (home)"
            }
            .into();
        } else if has("ch3_done") {
            let bank = self.bank();
            return if !has("letter") {
                "Ask Mum what needs doing (the inn)".into()
            } else if !has("oswin_met") {
                "Take the letter to the mill (east, past Rook's camp)".into()
            } else if bank < 3 && !has("snapper") {
                format!("Clear the crabs off Oswin's bank ({bank} of 3)")
            } else if !has("snapper") {
                "Beat Old Snapper on the bridge".into()
            } else if !has("flour") {
                "Tell Oswin the bridge is clear (the mill)".into()
            } else {
                "Take the flour to Mum (the inn)".into()
            };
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

    /// The purge has come: from the Curators' scene at the Iron Door on, Hearthvale is the burnt town.
    pub fn purged(&self) -> bool {
        self.has("ch7_done")
    }

    /// The map a door leads to now: Hearthvale's roads and doors lead to the burnt town once the purge has come.
    pub fn destination(&self, to: &str) -> String {
        if to == "hearthvale" && self.purged() { "burning".into() } else { to.into() }
    }

    /// A place the purge has taken out of the game: the town's rooms, the Fields, the woods, the river, the mine.
    /// Only the Wyrmwood, the Iron Door, the burnt town, the Mayor's hall (whole) and what lies beyond the door
    /// (the corridor, and the ring beyond it) are left.
    pub fn lost(&self, map: &str) -> bool {
        self.purged() && !matches!(map, "wyrmwood" | "irondoor" | "burning" | "hall" | "corridor" | "ring" | "undercroft" | "vats" | "row_nine" | "archive" | "surface" | "spire")
    }

    /// A game saved in a place the purge has taken out (an old save, from the town, the Fields, the mine) wakes at
    /// the south end of the burnt town.
    pub fn settle(&mut self) {
        if self.lost(&self.map) {
            self.map = "burning".into();
            self.position = (Vec2::from_array(crate::map::get("burning").spawn) - crate::player::FEET).to_array();
        }
    }

    /// Where a hero who blacks out wakes: at home, after the purge in the burnt street, and from the Undercroft on in
    /// the Discards' camp (the burnt street is six maps back from the Vats). On the Surface and in the Spire, by the hatch.
    pub fn home_map(&self) -> &'static str {
        if self.has("surface_seen") { "surface" } else if self.has("under_seen") { "undercroft" } else if self.purged() { "burning" } else { "home" }
    }

    /// Boar rumps from the woods: one a boar, the Chief's counts as two.
    pub fn rumps(&self) -> usize {
        ["boars_west", "boars_camp", "boars_hollow", "boars_ridge", "boar_chief"].iter().filter(|f| self.has(f)).count() * 2
    }

    /// The log readers played in the Archive (three on the way through; two more logs lie in crates).
    pub fn logs(&self) -> usize {
        ["log_1", "log_2", "log_3"].iter().filter(|f| self.has(f)).count()
    }

    /// The groups of crabs and eels cleared off Oswin's bank.
    pub fn bank(&self) -> usize {
        ["crabs_bank", "eels_reeds", "crabs_shallows"].iter().filter(|f| self.has(f)).count()
    }

    /// Skill upgrades: at level 4 you choose one of two, and Pip says which Pip took; at level 6 you both learn
    /// the other.
    fn upgrade_choice(&self) -> Vec<Step> {
        use crate::battle::rules::Upgrade;
        let Some(class) = self.class else { return vec![] };
        let mine = self.upgrades();
        if self.level() >= 6 && mine.len() == 1 {
            let other = Upgrade::of(class).into_iter().find(|u| !mine.contains(u)).unwrap_or(mine[0]);
            let mut s = vec![
                Step::Set(other.flag()),
                Step::Say("", format!("You learn your other upgrade, {}: {}", other.name(), other.text())),
            ];
            if let Some(p) = self.pip_upgrades().get(1) {
                s.push(Step::Say("Pip", format!("And I've learned {}. Two upgrades each. Still a draw.", p.name())));
            }
            return s;
        }
        if self.level() < 4 || !mine.is_empty() {
            return vec![];
        }
        let [a, b] = Upgrade::of(class);
        let mut s = vec![
            line("You can learn a skill upgrade. Choose one:"),
            Step::Say("", format!("{}: {}", a.name(), a.text())),
            Step::Say("", format!("{}: {}", b.name(), b.text())),
            Step::Choose(vec![(a.name().to_string(), vec![Step::Set(a.flag())]), (b.name().to_string(), vec![Step::Set(b.flag())])]),
        ];
        if let Some(p) = self.pip_upgrades().first() {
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
            say("Hilde", "Oh, and the Harvest Feast! I need ten boar rumps. Ten. It's always ten."),
            say("Hilde", "Rook, the hunter in Boarback Woods, owes me a favour. Past the Fields, east."),
            say("Pip", "Ten Boar Rumps. I've been practising my boar face."),
            Step::Goal,
        ]
    }

    /// Chapter 4 begins at the inn: Mum needs flour, and has a letter for someone who isn't there.
    fn chapter_four_start(&self) -> Vec<Step> {
        vec![
            say("Hilde", "One more thing. No flour's come from the mill this week, and a feast needs bread."),
            say("Hilde", "And this came for 'Tamsin Reed, at the mill'. There's no Tamsin. Oswin the miller lives alone."),
            say("Hilde", "Take it to him anyway. The bridge on the west road is out, so go round: east through the woods."),
            say("Pip", "A letter for nobody. I love a mystery. Mostly the part where I solve it."),
            Step::Set("letter"),
            line("You got a letter for Tamsin Reed."),
            Step::Goal,
        ]
    }

    /// Chapter 5 begins at the inn: the feast is nearly ready, but the roasting spit has snapped.
    fn chapter_five_start(&self) -> Vec<Step> {
        vec![
            say("Hilde", "Rumps, flour, sage. The feast's nearly ready. But Harl came by in a state."),
            say("Hilde", "The big roasting spit's snapped in two. Go and see him at the smithy, would you, love?"),
            say("Pip", "A feast with no spit is just a very big salad."),
            Step::Set("spit"),
            Step::Goal,
        ]
    }

    /// The end of Act 1: Dad, in private, asks you to go past the Wyrmwood.
    fn bram_in_private(&self) -> Vec<Step> {
        vec![
            say("Bram", "Shut the door. ...Good. Sit down."),
            say("Bram", "You went down the Old Mine. All the way? Then you saw the door. Grey, and warm, and no handle."),
            say("Bram", "I went down there at your age. I've never told anyone. Not even your mother."),
            say("Bram", "Every night I dream the same dream. Past the Wyrmwood there's a door. Iron, with little lights."),
            say("Bram", "I've never been. But I know the way there, like you know your own front step."),
            say("Bram", "I'd go myself. I can't. Every time I try, my feet turn round and walk me home."),
            say("Bram", "So I'm asking you. Go past the Wyrmwood. Find the door. Tell me what's behind it."),
            say("Bram", "Not a word to your mother. Take Pip. And whatever you find, {name}: come home."),
            Step::Set("ch5_done"),
            line("Dad looks at the fire for a long time. You don't think he has ever told anyone this."),
            Step::Goal,
        ]
    }

    /// Do one step that needs no one to read or tap (everything but `Say` and `Choose`, which the caller shows):
    /// the game's talk box and the story runner (`crate::runner`) both play steps through this.
    pub fn apply(&mut self, step: Step) -> Applied {
        let mut out = Applied::default();
        match step {
            Step::Say(..) | Step::Choose(_) => panic!("lines and choices are shown, not applied"),
            Step::Set(flag) => {
                self.flags.insert(flag.to_string());
            }
            Step::Gold(n) => {
                self.gold += n;
                out.note = Some(format!("+{n} gold"));
            }
            Step::Objective(o) => {
                if self.objective != o {
                    self.objective = o.to_string();
                    out.note = Some("New goal".into());
                }
            }
            Step::Goal => {
                let goal = self.goal();
                if self.objective != goal {
                    self.objective = goal;
                    out.note = Some("New goal".into());
                }
            }
            Step::Rest => self.rest(),
            Step::Name(n) => self.name = n.to_string(),
            Step::Lean(c) => self.lean[c as usize] += 1,
            Step::Class(c) => {
                self.class = Some(c);
                self.hp = self.max_hp();
                out.note = Some(format!("You are a {}", c.name()));
            }
            Step::Buy(item, price) => {
                if self.gold >= price {
                    self.gold -= price;
                    self.gear.insert(item.to_string());
                    match item {
                        "vest" => self.hp += 8,
                        "coat" => self.hp += 12,
                        _ => {}
                    }
                    if matches!(item, "scrap" | "coat") {
                        out.then.push(say("Tally", "Pleasure. Don't say where you got it. They keep asking."));
                    } else {
                        out.then.push(say("Smith Harl", "Pleasure doing business. All three hands shake on it."));
                    }
                } else if matches!(item, "scrap" | "coat") {
                    out.then.push(Step::Say("Tally", format!("That's {price} gold. You've got {}. I don't do tabs. Tabs get reset.", self.gold)));
                } else {
                    out.then.push(Step::Say("Smith Harl", format!("That's {price} gold. You've got {}. Rats pay, I hear.", self.gold)));
                }
            }
            Step::Fight(id) => out.fight = Some(id),
            Step::Recast => out.recast = true,
            Step::Place(x, y) => {
                let feet = Vec2::new(x, y);
                self.position = (feet - crate::player::FEET).to_array();
                out.place = Some(feet);
            }
            Step::Flash(picture) => out.flash = Some(picture),
            Step::End(id) => out.ending = Some(id),
            Step::Then(f) => out.then = f(self),
        }
        out
    }

    /// Text with the hero's name filled in.
    pub fn fill(&self, text: &str) -> String {
        let name = if self.name.is_empty() { "you" } else { &self.name };
        text.replace("{name}", name)
    }

    /// Whether Pip walks with you on `map`: from joining you at the gate on, except at home after the duel, where
    /// Dad talks to you in private (Pip says so, and waits outside; it stays that way once he has, so Pip doesn't
    /// pop into the room when the talk ends).
    pub fn pip_along(&self, map: &str) -> bool {
        self.has("pip_joined") && !(map == "home" && self.has("pip_duel"))
    }

    /// Whether the hero, feet here, is hiding behind the bush at the Iron Door (Pip has a place of their own there).
    pub fn hiding(&self, map: &str, feet: Vec2) -> bool {
        map == "irondoor" && self.has("door_watched") && feet.distance(Vec2::from(HIDE_AT)) < 3.0
    }

    /// Whether something that can move (a map's `animations`) is moving now: the mill wheel and the millstones
    /// stand still until Old Snapper is off the bridge and the Millrun flows again.
    pub fn animated(&self, map: &str, what: &str) -> bool {
        match (map, what) {
            ("river", "wheel") | ("mill", "millstone") => self.has("snapper"),
            // the numbered squares: the next one to step on shines, the ones done (or not yet due) lie dim
            ("corridor", "plate_1") => !self.has("flash_1"),
            ("corridor", "plate_2") => self.has("flash_1") && !self.has("flash_2"),
            ("corridor", "plate_3") => self.has("flash_2") && !self.has("flash_3"),
            _ => true,
        }
    }

    /// Whether a map's river flows (ripples running down its channel): the Millrun, once Snapper is beaten.
    pub fn flowing(&self, map: &str) -> bool {
        map == "river" && self.has("snapper")
    }

    /// The Harvest Feast is on at the inn: from Harl mending the spit until the duel.
    pub fn feasting(&self) -> bool {
        self.has("spit_mended") && !self.has("pip_duel")
    }

    /// The Harvest Feast, staged in the inn: the table laid, the spit before the fire, and only the people who are
    /// sat there speak or are spoken of (Henry 2026-12-15: the feast was talk while you stood by Mum).
    fn feast(&self) -> Vec<Step> {
        vec![
            line("The Harvest Feast. The long table is laid: a rump off the spit, Oswin's bread, Mum's sage."),
            line("The Mayor, Smith Harl, Farmer Dunn and Dad stand where they stood last year."),
            say("Mayor Gorrin", "Sixty-four! Splendid. Exactly as expected. Do carry on."),
            say("Smith Harl", "The spit's holding. Don't ask me what it's made of. I don't know."),
            line("Dad clears his throat and sings the one song everyone knows. Then he sings it again. Everyone joins in, both times."),
            say("Hilde", "To our two heroes! Rats, cats, cows, boars, crabs, and a mine. Not bad for a week."),
            say("Pip", "And now, the moment you've all been waiting for. The Harvest Tournament: {name} against Pip!"),
            say("Pip", "Training yard, by the dummy. Bring your best. I've been saving a move."),
            Step::Set("feast"),
            Step::Rest,
            line("You eat far too much. Health and potions restored."),
            Step::Goal,
        ]
    }

    /// Whether a person stands on a map right now.
    pub fn present(&self, _map: &str, who: &str) -> bool {
        match who {
            "curator" | "guard_1" | "guard_2" => self.has("curators_out") && !self.has("ch7_done"),
            "pip" => !self.has("rats_reported"),
            "pip_gate" => self.has("rats_reported") && !self.has("pip_joined"),
            "whiskers" => self.has("whiskers_home"),
            "oswin" | "cobb" => true,
            "pick" => !self.has("pick"),
            "drone" => self.has("golem"),
            "rockfall" => !self.has("deep_seen"),
            "boar_chief_down" => self.has("boar_chief"),
            // the Harvest Feast, from the mended spit to the duel: they're at the inn, not at their own places
            "feast_table" | "spit_roast" | "gorrin_feast" | "farmer_feast" | "smith_feast" | "bram_feast" => self.feasting(),
            // after the purge the town's people are gone, and Dad lies by what was home
            "bram_last" => self.purged() && !self.has("bram_gone"),
            "bram_still" => self.has("bram_gone"),
            // the Curator left at the door lies where he fell; the door stands open once his hand has been to the plate
            "straggler_down" => self.has("straggler"),
            "door_open" => self.has("door_open") || (self.has("curators_out") && !self.has("ch7_done")),
            "alarm_light" => self.has("alarm") && !self.has("sentry"),
            // the corridor's end door stands open once the three squares have been walked; the ring's drone lies
            // where it fell; its hatch stands open once the drone is down and a hand has been to it
            "sealed_door_open" => self.has("ch9_done"),
            "sentry_down" => self.has("sentry"),
            "hatch_open" => self.has("hatch_open"),
            // Seven is at the east lamp until he comes with you, and then at the hatch down; the lost calf stands in the
            // north tunnel until she is found, and then with the camp's cows; the Vats' hatch stands open once he has opened it
            "seven" => !self.has("seven_met"),
            "seven_door" => self.has("seven_met") && !self.has("vats_seen"),
            // he goes down to the Vats ahead of you, and on to row nine once its shutter is up
            "seven_vats" => self.has("ch11_done") && !self.has("row_seen"),
            "seven_row" => self.shutter_up() && !self.has("archive_seen"),
            // they come up in the lift with you, wait by it, and gather at Dad's shelf once Vess is gone from in front of it
            "seven_arch" | "hilde_arch" => self.logs() < 3,
            "seven_vess" | "hilde_vess" => self.logs() >= 3 && !self.has("vess"),
            "thorn_wall" => !self.has("warden"),
            "seven_shelf" | "hilde_shelf" => self.has("vess") && !self.has("surface_seen"),
            // up the hatch with you, at the Spire's door once the way is clear, then in the hall behind you
            "seven_frost" | "hilde_frost" => !self.has("frost_big"),
            "seven_spire" | "hilde_spire" => self.has("frost_big") && !self.has("spire_seen"),
            "spire_door_open" => self.has("ch14_done"),
            "seven_hall" | "hilde_hall" => !self.has("hall_walked"),
            "seven_end" | "hilde_end" => self.has("hall_walked"),
            "director_waits" => !self.has("director_met"),
            "director_sat" => self.has("director"),
            "vess_waits" => !self.has("vess_met"),
            "lift_up_open" => self.has("ch13_done"),
            "dad_shelf_bare" => self.has("dad_log"),
            "valve_west_shut" => self.has("valve_west"),
            "valve_east_shut" => self.has("valve_east"),
            "shutter_up" => self.shutter_up(),
            "hilde_row" => self.has("hilde_free") && !self.has("archive_seen"),
            "tank_drained" => self.has("hilde_free"),
            "lift_open" => self.has("ch12_done"),
            "calf" => !self.has("calf_found"),
            "calf_home" => self.has("calf_found"),
            "vats_hatch_open" => self.has("ch11_done"),
            "gorrin" | "farmer" | "smith" | "bram" | "hilde" | "wenna" | "guard" | "guard_north" if self.purged() => false,
            "gorrin" | "farmer" | "smith" | "bram" => !self.feasting(),
            "sage_1" | "sage_2" | "sage_3" => !self.has(who),
            _ => true,
        }
    }

    /// Things a quest sends you to find right now: they twinkle on the map (src/map/objects.rs), so they can't
    /// pass for the scenery around them (Henry 2026-12-14: the sage looked like every other bush).
    pub fn wanted(&self, who: &str) -> bool {
        match who {
            "sage_1" | "sage_2" | "sage_3" => self.has("herbs_quest") && !self.has(who),
            "pick" => self.has("cobb_met") && !self.has("pick"),
            _ => false,
        }
    }

    /// The foes still standing on a map: the map's own (in its file), and the cellar's rats once you're after them.
    pub fn foes(&self, map: &str) -> Vec<FoeSpawn> {
        let mut out: Vec<FoeSpawn> = crate::map::get(map)
            .foes
            .iter()
            .filter(|f| crate::map::MAPS.contains_key(map) && !self.has(&f.name))
            // the Curator left to lock up the door is only there once the purge has been done
            .filter(|f| f.name != "straggler" || self.has("ch8_done"))
            // the ring's big drone drops from the ceiling when the third console sounds the alarm
            .filter(|f| f.name != "sentry" || self.has("alarm"))
            // the Thirty-Seven climbs out of the drain when Hilde's tank is let out
            .filter(|f| f.name != "thirty_seven" || self.has("drain_started"))
            // Captain Vess talks first; he is a foe once he has said his piece
            .filter(|f| f.name != "vess" || self.has("vess_met"))
            .filter(|f| f.name != "director" || self.has("director_met"))
            .map(|f| FoeSpawn {
                id: f.name.as_str(),
                sprite: f.sprite.as_str(),
                feet: Vec2::new(f.x, f.y),
                wanders: !matches!(f.name.as_str(), "scarecrow" | "boar_chief" | "snapper" | "golem" | "warden" | "straggler" | "sentry" | "thirty_seven" | "vess" | "frost_big" | "director"),
                width: f.w,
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
                        width: 32.0,
                    });
                }
            }
        }
        out
    }

    /// What happens on arriving on a map, through `door` ("" when a saved game opens there).
    pub fn arrive(&self, map: &str, door: &str) -> Vec<Step> {
        match map {
            "river" if !self.has("river_seen") => vec![
                Step::Set("river_seen"),
                line("The Millrun. Wide and blue and perfectly still. Not a ripple. Rivers aren't meant to do that."),
                say("Pip", "There's the mill. And something very big is sitting on the bridge."),
                Step::Goal,
            ],
            "river" if door == "west" && !self.has("snapper") && !self.has("bridge_east_seen") => vec![
                Step::Set("bridge_east_seen"),
                line("The bridge isn't out at all. Old Snapper is sitting on it, the size of a cart."),
                say("Pip", "So that's what 'out' means. Out of the question."),
            ],
            // walking in on the feast starts it
            "inn" if self.has("spit_mended") && !self.has("feast") => self.feast(),
            "mine_road" if !self.has("mine_road_seen") => vec![
                Step::Set("mine_road_seen"),
                line("The north road ends at the Old Mine, at the foot of the hill. An old man stands by it, watching it."),
                Step::Goal,
            ],
            "mine" if !self.has("mine_seen") => vec![
                Step::Set("mine_seen"),
                line("The Old Mine. Cold, dark and dripping. Somewhere far below, something goes clank. Then clank."),
                say("Pip", "I'm not scared. I'm alert. It's different."),
                Step::Goal,
            ],
            "mine_deep" if !self.has("deep_seen") => vec![
                Step::Set("deep_seen"),
                line("You dig through the fallen rock with Cobb's pick and climb down the ladder."),
                line("One rung is newer than the rest. You count back up. It's the 38th."),
                line("Down here it's warm. The clanking is slow and steady, like a heartbeat made of pans."),
                line("An old bedroll lies by the ladder. You can rest on it."),
                Step::Goal,
            ],
            "irondoor" if !self.has("door_seen") => vec![
                Step::Set("door_seen"),
                line("The trail comes out of the trees into a clearing, and the dark is nearly whole. The only light is teal."),
                line("It comes from a grey door set into a cliff, in a frame of old rock, with no handle and no hinges. Its lights go out, come back, and go out again, slowly."),
                say("Pip", "That's the light from the tangle. It was a door. A door, in a hill, at the end of a forest that says DON'T."),
                Step::Goal,
            ],
            // back at the door after the purge: one Curator was left to lock up
            "irondoor" if self.has("ch8_done") && !self.has("straggler_seen") => vec![
                Step::Set("straggler_seen"),
                line("The clearing is as you left it. The grey door is shut, and its lights go out, come back and go out again."),
                line("One Curator stands in front of it, alone, with a rod in his hand."),
                say("Pip", "They left one behind to lock up. Your mum's on the other side of him."),
                Step::Goal,
            ],
            // the long white hall beyond the door
            "corridor" if !self.has("corridor_seen") => vec![
                Step::Set("corridor_seen"),
                line("You go in under the grey door. It shuts out the cold and the wind, and the air smells of nothing at all."),
                line("You are in one long white hall, with a door at the far end, to the east."),
                say("Pip", "It's so clean. I feel like I should take my boots off."),
                line("Three pale squares are set in the floor, a long way apart, each with a ring and a number: 1, 2, 3. The 1 is brighter than the others."),
                say("Pip", "Numbered squares. I think we're meant to step on them, in order."),
                Step::Goal,
            ],
            // the long dark walkway beyond the sealed door
            "ring" if !self.has("ring_seen") => vec![
                Step::Set("ring_seen"),
                line("You are on a long dark walkway. There is a wall on one side, and on the other a window, set into the floor."),
                line("Consoles glow in the dark along the wall, between planters of small neat shrubs."),
                line("A drone hangs over the walkway, turning its lens slowly from the glass to the wall and back. It hasn't seen you yet."),
                say("Pip", "There are benches, facing the window. Somebody sat here and watched us."),
                Step::Goal,
            ],
            // down the hatch: the Discards' camp
            "undercroft" if !self.has("under_seen") => vec![
                Step::Set("under_seen"),
                line("The ladder ends in a wide concrete tunnel. It is warm, and it smells of hay and hot oil. Bulbs on poles are the only light."),
                line("People live here. There are teepees made of sheet metal, a stall, a fire in an oil drum, and a herd of four-eyed cows."),
                line("You have never met anyone here, but you know their faces. They are the faces of people from Hearthvale."),
                say("Pip", "She's got Farmer Dunn's nose. That trader's got Harl's shoulders. And that kid stands just like me!"),
                Step::Goal,
            ],
            // down the second hatch: the cloning tanks
            "vats" if !self.has("vats_seen") => vec![
                Step::Set("vats_seen"),
                line("The ladder goes down a long way, into the cold. It smells of salt water, and the only light down here comes from the tanks."),
                line("They stand in rows, as tall as doors, full of teal water. Somebody is asleep in most of them. This is where everyone in Hearthvale was grown."),
                say("Pip", "That one's Farmer Dunn. So is that one. That's two Dunns, and we've only looked at one wall."),
                say("Seven", "These are spares. They've never been awake. Your mother is in row nine, behind the shutter, in the east wing."),
                Step::Goal,
            ],
            "row_nine" if !self.has("row_seen") => vec![
                Step::Set("row_seen"),
                line("Row nine is a single row along one wall. The first tank has its lamp on, brighter than the rest. There is somebody in it, and in the next three."),
                say("Seven", "She's the third one along from the bright one. Go to her tank, and I'll let the water out."),
                Step::Goal,
            ],
            // out of the hatch: the first real sky
            "surface" if !self.has("surface_seen") => vec![
                Step::Set("surface_seen"),
                Step::Recast,
                line("The lift stops behind a low metal door. You push it open, and the cold comes in, and you step out."),
                Step::Flash("textures/surface/flash_sky.png"),
                line("There is a sky. It is violet, and it doesn't stop anywhere. There are two moons in it."),
                say("Pip", "Two. What do they need two for?"),
                line("Mum takes Dad's log out of her apron pocket and holds it up, so that it can see."),
                say("Hilde", "There you are, Bram. That's what's there."),
                say("Seven", "I've worked right under here for eleven years. Nobody told me about the moons."),
                Step::Flash(""),
                say("Seven", "The white tower is the Spire. The Director lives in it. The Director decides when a town is burned, and only the Director can open the dome."),
                say("Hilde", "Then that's who we'll talk to. There are people asleep down there, and I want them let out."),
                Step::Goal,
            ],
            "spire" if !self.has("spire_seen") => vec![
                Step::Set("spire_seen"),
                line("One long white hall, and it is very quiet. At the far end somebody is standing in the light, all in black."),
                say("Seven", "That's the Director. I've only ever had letters."),
                say("Pip", "It hasn't moved. Do you think it knows we're here?"),
                say("Hilde", "I should hope so. I want a word with it."),
                Step::Goal,
            ],
            // up the lift: every Hearthvale there has ever been, on shelves
            "archive" if !self.has("archive_seen") => vec![
                Step::Set("archive_seen"),
                line("The lift opens on rows of dark shelves. They are full of small glowing cubes, hundreds of them."),
                say("Seven", "This is the Archive. Every cube is a log: one day in one of the towns, exactly as it happened."),
                say("Hilde", "Vess said Bram was in here. All of him."),
                say("Seven", "Yes. There was a Bram in every town. Three of his logs are out on the readers. Touch one and it plays."),
                line("At the far end a guard in a red plume stands in front of another lift. He has seen you. He doesn't move."),
                say("Pip", "That's Captain Vess. Why isn't he doing anything?"),
                Step::Goal,
            ],
            // the burnt town, first seen at first light from the south road
            "burning" if !self.has("purge_seen") => vec![
                Step::Set("purge_seen"),
                line("The trail ends at first light, and Hearthvale is on fire. The street, the square, every roof you know, black and orange under a roof of smoke."),
                say("Pip", "No. They said tonight. We ran all night. We ran the whole night, and we're too late."),
                line("Nobody is in the street. A drone hangs over the square, one red eye on the town, and doesn't see you."),
                say("Pip", "Your house. Your dad. Quick. Please."),
                Step::Goal,
            ],
            "hall" if self.purged() && !self.has("hall_seen") => vec![
                Step::Set("hall_seen"),
                line("Inside, the hall is cool and quiet and whole. There is not a smell of smoke. The Mayor's chair is empty."),
                say("Pip", "Where is he? Everyone else is... where is he?"),
            ],
            "wyrmwood" if self.purged() && !self.has("smoke_seen") => vec![
                Step::Set("smoke_seen"),
                line("The trail home takes all night. Over the trees, towards town, the sky is the wrong colour: orange underneath, grey on top."),
                say("Pip", "That isn't the sunset. That was hours ago. That's fire. That's us."),
                Step::Goal,
            ],
            // back up the trail after the burnt town: nobody runs
            "wyrmwood" if self.has("ch8_done") && !self.has("return_seen") => vec![
                Step::Set("return_seen"),
                line("You go back up the trail you ran down last night. Neither of you runs now."),
                say("Pip", "I keep looking behind us, in case the town's back. It isn't."),
                say("Pip", "East, past the stones. That's where they took your mum. So that's where we're going."),
                Step::Goal,
            ],
            "wyrmwood" if !self.has("wyrm_seen") => vec![
                Step::Set("wyrm_seen"),
                line("The Wyrmwood. The road gives out at the first trunk, and a trail picks up where it stopped."),
                line("The light is wrong: green on the ground, purple in the leaves, and it comes from nowhere in particular."),
                say("Pip", "I've never been this far south. Nobody has. It's a rule. A very good rule."),
                say("Pip", "Stay on the trail. It's the only thing in here that looks like it wants us out again."),
                Step::Goal,
            ],
            "hearthvale" if door == "west" && self.has("snapper") && !self.has("loop_seen") => vec![
                Step::Set("loop_seen"),
                line("Hearthvale's west gate. You set out east this morning, and kept going east."),
                say("Pip", "East, east, east, and home from the west. It's a big valley. It probably curves."),
                say("Pip", "Let's not think about it."),
            ],
            "home" if !self.has("intro") => vec![
                Step::Set("intro"),
                say("Bram", "Up you get. Big day today."),
                say("Bram", "Elder Wenna names every child of Hearthvale when they come of age. Today it's your turn."),
                say("Bram", "Sixteen years without a name. It's tradition. Nobody knows why."),
                say("Bram", "Her lodge is down past the square, by the teepees. Go on. I'll be here, at this table. As usual."),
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

    /// The north road's guard reads Gorrin's permit (at the road, or talked to), and the road opens.
    fn permit_check(&self) -> Vec<Step> {
        vec![
            say("Guard", "Halt. The Old Mine is closed. Captain Vess's orders. For your... oh. A permit."),
            line("The guard reads the permit twice, once upside down."),
            say("Guard", "Signed by the Mayor. Fine. Mind the slimes. And the dark. And the clanking."),
            Step::Set("permit_shown"),
            Step::Goal,
        ]
    }

    /// What stops you at the end of a road, if it's closed: the lines saying why. `None`: the road is open.
    pub fn road_closed(&self, door: &str) -> Option<Vec<Step>> {
        Some(match door {
            // the purge has shut every road out of the burnt town but the south trail
            "east_road" if self.purged() => vec![
                line("The east road is a wall of smoke with fire at its foot. You can't see the Fields at all."),
                if self.has("bram_gone") {
                    say("Pip", "Not that way. Your mum's the other way, through the grey door.")
                } else {
                    say("Pip", "Not that way. Nobody's coming out of that. Let's look round the houses.")
                },
            ],
            "west" if self.purged() => vec![
                line("The west road runs into smoke, and the smoke runs into fire. There is no road to the Millrun any more."),
                if self.has("bram_gone") {
                    say("Pip", "Not that way either. The only way left is the way they took her.")
                } else {
                    say("Pip", "Nobody could get through that. Try the houses.")
                },
            ],
            "north" if self.purged() => vec![
                line("The north road climbs into black smoke. There is fire on both sides of it."),
                if self.has("bram_gone") {
                    say("Pip", "Don't. Don't make me count who's up there. We get your mum first.")
                } else {
                    say("Pip", "Don't. Don't make me count who's up there. Your house first.")
                },
            ],
            "east_road" if self.has("pip_joined") => return None,
            "east_road" => vec![say("Guard", "Nobody goes to the Fields alone. Elder's orders.")],
            // (a save from before the guard read permits went up the road without showing it)
            "north" if self.has("permit_shown") || self.has("mine_road_seen") => return None,
            "north" if self.has("permit") => self.permit_check(),
            "north" if self.has("harl_mine") => vec![
                say("Guard", "The Old Mine is closed. For your safety. Unless you have a permit. Which you don't."),
                say("Pip", "The Mayor gives permits. Probably. He gives a lot of things."),
            ],
            "north" => vec![say("Guard", "The Old Mine is closed. For your safety. Move along, small... villager.")],
            "under_hatch" if self.has("hatch_open") => return None,
            "under_hatch" => vec![
                line("The hatch is shut. NO SUBJECTS, it says."),
            ],
            "vats_ladder" if self.has("ch11_done") => return None,
            "vats_ladder" => vec![line("The hatch is shut, ringed in teal paint. The plate beside it wants a Curator's hand.")],
            "archive_lift" if self.has("ch12_done") => return None,
            "archive_lift" => vec![line("The lift is shut, and you aren't going anywhere without Mum.")],
            "surface_lift" if self.has("ch13_done") => return None,
            "surface_lift" => vec![line("The lift to the surface is shut. It wants a captain's badge.")],
            "spire_gate" if self.has("ch14_done") => return None,
            "spire_gate" => vec![line("The Spire's door is shut. There is a plate beside it for a badge.")],
            "row_nine" if self.shutter_up() => return None,
            "row_nine" => self.shutter(),
            "ring_door" if self.has("ch9_done") => return None,
            "ring_door" => vec![
                line("The sealed door is shut. Step on the pale squares first."),
            ],
            "grey_door" if self.has("door_open") => return None,
            "grey_door" => vec![
                line("The grey door is shut. It has no handle and no hinges, and it won't open for you."),
                say("Pip", "I'm not asking it twice."),
            ],
            "tangle" if self.has("ch6_done") => return None,
            "tangle" => vec![
                line("Past the stones a wall of thorns has grown across the trail, knotted tight, taller than you. They hum, like the stones."),
                say("Pip", "Not through that. Whatever is holding it shut is standing in the stones."),
            ],
            "south" if self.has("ch5_done") => return None,
            "south" => vec![
                line("The road south goes in under dark trees. You passed the sign on the way down: THE WYRMWOOD. DON'T. Underlined twice, in different hands."),
                say("Pip", "Twice. In different hands. That's two people who really meant it."),
            ],
            "shaft" if self.has("pick") => return None,
            "shaft" => vec![
                line("The old shaft is filled with fallen rock. The rails run up to it and stop. You'd need a pick."),
                say("Pip", "The old miner outside might have one. Old miners have picks. That's what makes them miners."),
            ],
            "woods" if self.has("ch2_done") => return None,
            "river" if self.has("ch3_done") => return None,
            // open both ways once you have seen the Millrun: the bridge isn't out, Old Snapper sits on it, and
            // going back the way you came never waits on going round (Henry 2026-12-15)
            "west" if self.has("snapper") || self.has("river_seen") => return None,
            "woods" => vec![
                line("The road runs on into Boarback Woods. Something grunts in there. Several somethings."),
                say("Pip", "Let's sort out Bess and Mum's sage first. The woods aren't going anywhere."),
            ],
            "river" => vec![
                line("The path runs on east to the Millrun. It's very quiet that way. Too quiet for a river."),
                say("Pip", "Rumps first. The river can wait."),
            ],
            "west" if self.has("letter") => vec![
                line("The road west leads to the Millrun. The bridge is out again. It's always out."),
                say("Pip", "Your mum said go round. East through the Fields, then the woods, past Rook's camp."),
            ],
            "west" => vec![line("The road west leads to the Millrun. The bridge is out again. It's always out.")],
            _ => return None,
        })
    }

    pub fn talk(&self, who: &str) -> Vec<Step> {
        match who {
            "curator" | "guard_1" | "guard_2" => vec![line("They haven't seen you. Keep your head down.")],
            "bram_last" | "bram_still" => self.bram_last(),
            "elder" => self.elder(),
            "trader" => self.trader(),
            "kid" => self.kid(),
            "seven" => self.seven(),
            "seven_vats" | "seven_row" => self.seven_below(),
            "seven_arch" | "seven_vess" => vec![
                say("Seven", if self.has("soup_arch") { "The flask's still warm. Have some more." } else { "There's still soup in the flask. Here." }),
                Step::Set("soup_arch"),
                line("You and Pip share it. Health and potions restored."),
                Step::Rest,
                say("Seven", if who == "seven_vess" {
                    "That's him. He's blue as well, under the face. I don't think he knows I can tell."
                } else {
                    "The readers are the glowing cubes on stands. There are two more logs in crates by the south wall, if you want them."
                }),
            ],
            "hilde_arch" | "hilde_vess" => vec![if self.logs() < 3 {
                say("Hilde", "Go and look, love. I'll come when you find him. I'm not ready for the others. They aren't mine.")
            } else {
                say("Hilde", "He tried every time, didn't he? In every town. He never once told me.")
            }],
            "vess_waits" => self.vess(),
            "hilde_frost" => vec![say("Hilde", "It's so big, isn't it? Wrap up. I know you can't. I'm saying it anyway.")],
            "seven_frost" => vec![
                say("Seven", if self.has("soup_frost") {
                    "I got a bit more of it to melt. Here."
                } else {
                    "The flask has frozen. I've been keeping it under my arm. Here."
                }),
                Step::Set("soup_frost"),
                line("You and Pip share what's thawed. Health and potions restored."),
                Step::Rest,
                say("Seven", if self.has("frost_big") {
                    "The big one's gone. The door's at the end of the trail. Hold up the captain's badge."
                } else {
                    "The trail goes to the Spire. Something big is asleep in front of the door. I'd look round first, if I were you."
                }),
            ],
            "hilde_spire" => vec![say("Hilde", if self.has("ch14_done") { "After you, love. I'm right behind you." } else { "You've got that captain's badge. Try it on the door." })],
            "seven_spire" | "seven_hall" | "seven_end" => vec![
                say("Seven", if self.has("soup_last") {
                    "I said that was the last cup. There's another one. I'm bad at counting soup."
                } else {
                    "One last cup of soup. Elder Nine will want the flask back."
                }),
                Step::Set("soup_last"),
                line("You and Pip share it. Health and potions restored."),
                Step::Rest,
            ],
            "hilde_hall" => vec![say("Hilde", "Go on up. We'll be right behind you when you talk to it.")],
            "hilde_end" if self.has("director") => vec![say("Hilde", "It's only old, isn't it? Old and frightened. You decide, love. You've earned it.")],
            "hilde_end" => vec![say("Hilde", "Don't let it tell you that you did something wrong.")],
            "director_waits" => self.director(),
            "director_sat" => self.decide(),
            "seven_shelf" if !self.has("dad_log") => vec![say("Seven", "That's his, with the gold light. Thirty-eight's are gold. I marked them.")],
            "seven_shelf" => vec![
                say("Seven", if self.has("soup_shelf") {
                    "There's a drop more. Here. Then the lift, when you're ready."
                } else {
                    "One more lift. Here, have some soup. It isn't a thing to do on an empty stomach."
                }),
                Step::Set("soup_shelf"),
                line("You and Pip share it. Health and potions restored."),
                Step::Rest,
            ],
            "hilde_shelf" if !self.has("dad_log") => vec![say("Hilde", "You do it, love. My hands are shaking.")],
            "hilde_shelf" => vec![say("Hilde", "I've got him in my apron pocket. He always did want to see what was out there.")],
            "hilde_row" => self.hilde_out(),
            "seven_door" if self.has("ch11_done") => vec![
                say("Seven", "It's open. Please don't look at the log. I'll look at the log. I'll look at it for both of us."),
            ],
            "seven_door" => vec![
                say("Seven", "The hatch is at the end. My hand is ready. Whatever is in the way, I'll be right behind you. I'm very good at being behind people."),
            ],
            "calf" if !self.has("strays") => vec![
                line("A calf with four eyes stands at the far end of the tunnel, backed against the wall. The clones are between you and her, and they've seen you."),
            ],
            "calf" => vec![
                line("The calf lets you take her halter. All four eyes take you in, one pair after the other, and she follows you out of the tunnel as if you were a very tall cow."),
                Step::Set("calf_found"),
                Step::Recast,
            ],
            "calf_home" => vec![
                line("Clover chews, and looks at you with one pair of eyes and then the other. She has decided you are fine."),
            ],
            "sentry_down" => vec![
                line("The big drone lies on its side before the hatch, its lens gone dull and grey. It doesn't hum any more, and the ring is quieter for it."),
            ],
            "straggler_down" if self.has("door_open") => vec![
                line("The Curator hasn't moved. His hand is still on the ground by the post, palm up, and you don't look at it for long."),
            ],
            "straggler_down" => vec![
                line("The Curator lies by the cliff where he fell, eyes shut, his blue chest rising and falling. You leave him be."),
            ],
            "bram" => self.bram(),
            "wenna" => self.wenna(),
            "pip" => self.pip(),
            "pip_gate" => self.pip_gate(),
            "hilde" => self.hilde(),
            "gorrin" if self.has("harl_mine") && !self.has("permit") => vec![
                say("Mayor Gorrin", "A request to enter the closed mine! How wonderfully... curious of you."),
                line("He writes something in a small black book first. Then, on a card, a permit."),
                say("Mayor Gorrin", "Do report anything you find down there. Especially anything that blinks."),
                Step::Set("permit"),
                line("You got a permit for the Old Mine."),
                Step::Goal,
            ],
            "gorrin" if self.has("ch6_done") => vec![
                say("Mayor Gorrin", "Moss on your boots, and not the kind we grow in Hearthvale. How very... adventurous."),
                say("Mayor Gorrin", "The south road. Of course. Did anything out there... blink?"),
            ],
            "gorrin" if self.has("golem") => vec![
                say("Mayor Gorrin", "You went into the mine! And came back out. How very... informative."),
                say("Mayor Gorrin", "Sixty-four, still. Good. Good good good."),
            ],
            "gorrin" => vec![
                say("Mayor Gorrin", "Good morrow, fellow human of ordinary dimensions!"),
                say("Mayor Gorrin", "I have counted the village again. Sixty-four. It is always sixty-four. A lovely, round number."),
                say("Mayor Gorrin", "Please continue to be exactly one person."),
            ],
            "smith" => self.smith(),
            "farmer" => self.farmer(),
            "vet" => self.vet(),
            "rook" => self.rook(),
            "oswin" => self.oswin(),
            "cobb" => self.cobb(),
            "pick" => vec![
                Step::Set("pick"),
                Step::Recast,
                line("You pick up Cobb's pickaxe. 'C.C.' is cut into the handle, and under it, '38'."),
                Step::Goal,
            ],
            "boar_chief_down" => vec![
                line("The Boar Chief lies on its straw, by its den, perfectly still. It doesn't breathe. It doesn't seem to need to."),
            ],
            "feast_table" if self.has("feast") => vec![line("Rumps, bread and sage, mostly gone. You've already had thirds.")],
            "feast_table" => vec![line("Rumps, bread and sage, laid out for the feast.")],
            "spit_roast" => vec![line("The mended spit. Harl's new rod is grey, smooth and warm, and holds the rump over the fire.")],
            "gorrin_feast" => vec![say("Mayor Gorrin", "Sixty-four, and every one of them eating. Splendid.")],
            "farmer_feast" => vec![say("Farmer Dunn", "Bess sends her regards. All four eyes' worth.")],
            "smith_feast" => vec![say("Smith Harl", "Holding up. The spit, I mean. Me too, mostly.")],
            "bram_feast" => vec![say("Bram", "Go easy on Pip in the yard. Or don't. Pip won't.")],
            "drone" => vec![
                line("It kneels where it fell. Where the rust came off: grey metal, a hatch hanging open, cogs that don't turn."),
                line("A plate on its chest: MAINTENANCE UNIT M-4. PROPERTY OF THE ARCHIVE. ITERATION 38."),
                say("Pip", "Golems don't have serial numbers. Or cogs. Do they? They don't."),
            ],
            "whiskers" => vec![line("Whiskers purrs. All four ears are pointed at you.")],
            "sage_1" => self.sage_pick("sage_1"),
            "sage_2" => self.sage_pick("sage_2"),
            "sage_3" => self.sage_pick("sage_3"),
            "guard_north" if self.has("permit") && !self.has("permit_shown") && !self.has("mine_road_seen") => {
                self.permit_check()
            }
            "guard" | "guard_north" => vec![say("Guard", "Move along. Nothing to see. Everything is normal.")],
            _ => vec![line("They nod politely.")],
        }
    }

    fn cobb(&self) -> Vec<Step> {
        if self.has("golem") {
            return vec![
                say("Cobb", "It's stopped. The clanking. Forty years, and it's stopped."),
                say("Cobb", "...I don't know what I'm meant to do now. Stand here, I suppose."),
            ];
        }
        if self.has("cobb_met") {
            return vec![say("Cobb", "West gallery for my pick. Mind the bats. They're new. Everything's new, every year.")];
        }
        let mut s = vec![
            Step::Set("cobb_met"),
            say("Cobb", "Cobb. Last miner in Hearthvale. They shut her forty years back, the day the clanking started."),
            say("Cobb", "I've stood here ever since. Waiting for it to stop. It hasn't."),
            say("Pip", "Forty years? You've been here for forty years?"),
            say("Cobb", "Has it been? Feels like I got here this morning."),
        ];
        if self.has("pick") {
            s.push(say("Cobb", "That's my pick you've got. Keep it. The old shaft's at the north end. Dig on down."));
        } else {
            s.push(say("Cobb", "The way down's the old shaft, at the north end. It fell in. You'll want a pick."));
            s.push(say("Cobb", "Mine's in the west gallery, where I dropped it, running. Mind the bats."));
        }
        s.push(Step::Goal);
        s
    }

    fn oswin(&self) -> Vec<Step> {
        let mut s = vec![];
        if !self.has("oswin_met") {
            s.extend([
                Step::Set("oswin_met"),
                say("Oswin", "Visitors! Mind the flour. Well, there isn't any. That's rather the trouble."),
                say("Oswin", "Three days back the river stopped. Just stopped, mid-flow, like it forgot what it was doing."),
                say("Oswin", "No river, no wheel. No wheel, no flour. And Old Snapper's come up and sat on my bridge."),
            ]);
            if self.has("letter") {
                s.extend([
                    say("Oswin", "A letter? For Tamsin Reed? No Tamsin here. Never has been. Forty years on my own."),
                    line("He turns it over a few times, then tucks it into his apron."),
                ]);
            }
            if !self.has("snapper") {
                s.extend([
                    say("Oswin", "Snapper's brood are all over my bank, nipping at the sacks. Clear them off for me?"),
                    say("Pip", "Crabs. Fine. Nobody said anything about crabs."),
                ]);
            }
            s.push(Step::Goal);
            return s;
        }
        if self.has("flour") {
            s.push(say("Oswin", "Give Hilde my best. And if anyone ever asks after a Tamsin... tell me, would you?"));
            return s;
        }
        if self.has("snapper") {
            s.extend([
                say("Oswin", "You shifted Snapper! And listen to that. River's running, wheel's turning."),
                say("Oswin", "I opened that letter. Shouldn't have. 'Happy sixteenth, Tamsin. Your naming day. Love, Dad.'"),
                say("Oswin", "I'm nobody's dad. ...Here. Flour for Hilde's feast, two sacks, and my thanks."),
                Step::Set("flour"),
                line("You got two sacks of flour."),
                say("Oswin", "Bridge is yours now, too. The road over it runs east, to Hearthvale."),
                say("Pip", "East? Hearthvale's back west. We've been walking east all day."),
                say("Oswin", "East to Hearthvale. Always has been."),
                Step::Goal,
            ]);
            return s;
        }
        match self.bank() {
            3 => s.push(say("Oswin", "Bank's clear. That leaves Snapper. When that big claw goes up, get your guard up.")),
            n => s.push(Step::Say("Oswin", format!("{n} of 3 lots off my bank. They're by the reeds, and down by the shallows."))),
        }
        s
    }

    fn rook(&self) -> Vec<Step> {
        if self.has("ch3_done") {
            return vec![say("Rook", "Off to the Millrun? Old Snapper's up on the bridge again, I hear. Every few years. Same crab.")];
        }
        if !self.has("rook_met") {
            return vec![
                Step::Set("rook_met"),
                say("Rook", "Hilde's kid. And Pip. Rumps for the feast? Course it is. Ten, is it?"),
                say("Rook", "It's always ten. Ten rumps a season come out of these woods. Every season."),
                say("Rook", "Same boars, I'd swear. Same scar on the big one. Don't ask me how."),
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

    /// Dad, by what is left of home, in the burnt town: his last words, and then he is gone. He stays where he
    /// lies; the second time you only stay with him.
    fn bram_last(&self) -> Vec<Step> {
        if self.has("ch8_done") {
            return vec![
                line("Dad lies still against the black wall of his own house. You stay a while. Pip doesn't hurry you."),
                say("Pip", "We'll come back and do it properly. All of us. Her too."),
            ];
        }
        vec![
            line("Dad is lying by the wall of what was home, his coat burnt through. He sees you, and almost smiles."),
            say("Bram", "There you are. I told myself you'd come back. Everyone else said you wouldn't."),
            say("Pip", "Bram. Hold on. There must be someone, there must be water, I'll..."),
            say("Bram", "Pip. Good lad. Stay with them. All the way, whatever it costs."),
            say("Bram", "They came in the night. It was the guards. They took their faces off like hats, and they were blue underneath. Captain Vess did it first."),
            say("Bram", "Your mother's alive. They carried her out of the inn. 'For reset,' Vess said. I couldn't hold the door."),
            choose(vec![
                (
                    "Where did they take her?",
                    vec![say("Bram", "The grey door in the hill. I've dreamed about it every night, and never known why.")],
                ),
                (
                    "Stay with me, Dad.",
                    vec![
                        say("Bram", "I'm not going anywhere. That's the joke, isn't it? My feet only ever take me home."),
                        say("Bram", "She's through the grey door, in the hill. You know the one."),
                    ],
                ),
            ]),
            say("Bram", "I've seen this town burn before. I don't know how. Some of me has been here every time."),
            say("Bram", "There's nothing left here for you. Go through that door, and find her."),
            say("Bram", "Proud of you. Both of you. Don't tell your mother I said so. She'd only say 'about time'."),
            line("His hand opens, and his head rests back on the ground. You wait a long time, but he doesn't say anything else."),
            say("Pip", "Some of him always knew. And he stayed at that table every day anyway, for you."),
            Step::Set("bram_gone"),
            Step::Set("ch8_done"),
            Step::Goal,
        ]
    }

    /// The long white corridor beyond the grey door: three squares in the floor each bring back a flash of how
    /// you were made (a cut-in behind the words), and the sealed door at the end opens on the dark, and the act
    /// ends.
    fn corridor(&self, thing: &str) -> Vec<Step> {
        match thing {
            "plate_1" if !self.has("flash_1") => vec![
                line("You step onto the 1, and the hall goes white. A memory comes back to you, one you didn't know you had. This is how you were made."),
                Step::Flash("textures/corridor/flash_1.png"),
                line("You are floating in cold water, in a glass tank, with a light above you."),
                line("A voice says: \"Subject thirty-eight is waking. Eyes open on day one, as expected.\""),
                line("There is a number on the tank, over your head: 38. The subject is you."),
                Step::Flash(""),
                line("The hall comes back."),
                say("Pip", "I saw it too. You weren't born. They grew you, in a tank. ...They'll have grown me as well, won't they."),
                Step::Set("flash_1"),
                Step::Goal,
            ],
            "plate_2" if !self.has("flash_1") => vec![
                line("The 2 is only a square, for now. The bright one is the 1, back along the hall."),
            ],
            "plate_2" if !self.has("flash_2") => vec![
                line("You step onto the 2, and the hall goes white again. The next memory comes back."),
                Step::Flash("textures/corridor/flash_2.png"),
                line("Three tanks stand in a row, and you are in the middle one. In the others are a man with Dad's shoulders and a woman with Mum's hands."),
                line("The voice: \"Template B and Template H, combined. Load the subject with sixteen years of memories. It can be named when it wakes.\""),
                line("The bed, the fire, the soup: sixteen years of mornings. You remember every one, and none of them happened."),
                Step::Flash(""),
                say("Pip", "Then we weren't children together. We just remember it. ...I'm still keeping it."),
                Step::Set("flash_2"),
                Step::Goal,
            ],
            "plate_3" if !self.has("flash_2") => vec![
                line(if self.has("flash_1") {
                    "The 3 is only a square, for now. The bright one is the 2, back along the hall."
                } else {
                    "The 3 is only a square, for now. The bright one is the 1, back along the hall."
                }),
            ],
            "plate_3" if !self.has("flash_3") => vec![
                line("You step onto the 3. The last memory is of a dark room, full of tanks."),
                Step::Flash("textures/corridor/flash_3.png"),
                line("They go back in rows, most of them empty, some of them broken. The numbers on them go up, one by one, all the way to yours."),
                line("The voice: \"Hearthvale one to thirty-seven: a subject crossed the forest. Burned, and grown again. Hearthvale thirty-eight: the subject has crossed the forest.\""),
                line("Only the last tank is lit. It has your number on it: 38."),
                Step::Flash(""),
                say("Pip", "They've grown Hearthvale thirty-seven times before us. Every time somebody left, they burned it and started again."),
                say("Pip", "Your dad said some of him had been there every time. He was right. They grew him every time."),
                Step::Set("flash_3"),
                Step::Goal,
            ],
            "plate_1" | "plate_2" | "plate_3" => vec![
                line("The square is just a square now. You have remembered what it had to show."),
            ],
            "sealed_door" if !self.has("flash_3") => vec![
                line("A tall white door with no handle, shut. It isn't for you yet. Step on the pale squares first."),
            ],
            "sealed_door" if !self.has("ch9_done") => vec![
                line("The sealed door has one thin teal line down the middle. When you are a step away, it slides open by itself."),
                line("Beyond it is a dark walkway. A long way below, small and round and green, is something you know."),
                say("Pip", "That's Hearthvale. That's the Fields, and the forest. It's all under a dome. We lived under a dome."),
                line("They grew you, and they thought that meant they could keep you. You go through the door."),
                Step::Set("ch9_done"),
                Step::Goal,
            ],
            _ => vec![],
        }
    }

    /// The Observation Ring: a window in the floor onto the dome, three consoles that say what the town was for (the
    /// third sounds the alarm and a drone drops in front of the hatch), a coin telescope, and the hatch down.
    fn ring(&self, thing: &str) -> Vec<Step> {
        match thing {
            // the telescope looks at the same thing the window does, and works, whatever its card says
            "window" | "viewer" if !self.has("window_seen") => vec![
                line(if thing == "viewer" {
                    "A telescope on a stand, with a card taped over the coin slot: OUT OF ORDER. It isn't. The eyepiece is warm. You put your eye to it and look down."
                } else {
                    "You walk to the edge of the glass and look down."
                }),
                Step::Flash("textures/ring/flash_dome.png"),
                line("Far below, under a dome of glass, is everywhere you have ever been: the Fields, the Millrun, the Wyrmwood. In the middle, still smoking, is a black scar where the town was."),
                line("It is tiny. You could cover it with both hands."),
                Step::Flash(""),
                say("Pip", "That's the whole world. I always said the sun set in the wrong place. It wasn't the sun. It was a lamp."),
                say("Pip", "And the grey wall at the bottom of the mine was the edge of the dome. We stood right next to it."),
                Step::Set("window_seen"),
                Step::Goal,
            ],
            "window" => vec![
                line("The dome, small and green, with a black scar in the middle. Looking again doesn't change it."),
                say("Pip", "Don't look at the scar. Look at the Fields. They're still in their squares."),
            ],
            "console_1" | "console_2" | "console_3" if self.has(thing) => vec![
                line("You have read this one."),
            ],
            "console_1" => vec![
                line("A timetable for Hearthvale. DAWN: THE BRIDGE IS OUT. NOON: THE MAYOR COUNTS (SIXTY-FOUR). DUSK: TEN RUMPS, AS USUAL. Every line is ticked but one: SUBJECT 38 LEFT THE SCHEDULE."),
                line("Subject 38 is you. Beside the number somebody has typed a name: {name}. It is the only name on the screen."),
                say("Pip", "Somebody up here knows your name. And they wrote it down, instead of the number. Why would they do that?"),
                Step::Set("console_1"),
                Step::Then(|s: &Story| s.console_alarm()),
            ],
            "console_2" => vec![
                line("THE THRESHOLD TEST. Long ago, humans left their caves and walked across the whole world. We wish to know why. So: grow a village. Forbid the forest. See who leaves."),
                line("RESULT: thirty-seven villages. Someone left every one. Thirty-seven reset. Note: it is often a Template B."),
                say("Pip", "So that's what we were for. They wanted to see if we'd leave. And when we do, they burn it, because it frightens them."),
                Step::Set("console_2"),
                Step::Then(|s: &Story| s.console_alarm()),
            ],
            "console_3" => vec![
                line("RESET QUEUE. SUBJECT H, FROM THE INN. ALIVE. TO HAVE HER MEMORY WIPED. Held in the Vats, under the ring. Way down: the maintenance hatch, east end."),
                say("Pip", "Subject H. Hilde. That's your mum! She's alive, and she's right below us. We need that hatch."),
                Step::Set("console_3"),
                Step::Then(|s: &Story| s.console_alarm()),
            ],
            "viewer" => vec![
                line("The telescope, with its card: OUT OF ORDER. It works. Through it you can see one burnt roof at a time. The eyepiece is warm."),
                say("Pip", "Somebody's been using it. And they put the card up so nobody else would."),
                Step::Set("viewer_seen"),
            ],
            "planter" => vec![
                line("A planter of small, perfect shrubs, each exactly the height of the last."),
                say("Pip", "Even the weeds in Hearthvale were like this. I thought we were just tidy."),
            ],
            "hatch" if self.has("sentry") => vec![
                line("You heave the hatch open. A ladder goes down into warm orange light. It smells of hay, and from a long way off comes the sound of a cow."),
                say("Pip", "That was a cow. Who keeps cows down there?"),
                Step::Set("hatch_open"),
                Step::Set("ch10_done"),
                Step::Recast,
                Step::Goal,
            ],
            "hatch" if self.has("alarm") => vec![
                line("The hatch is shut, and a drone is hanging between you and it, its lens on you."),
            ],
            "hatch" => vec![
                line("A square hatch in the floor at the east end, ringed in yellow paint, shut. MAINTENANCE, it says. NO SUBJECTS."),
                say("Pip", "No Subjects. That's us. I've never been more flattered."),
            ],
            _ => vec![],
        }
    }

    /// The Discards' camp under the ring: cows, a fire, a stall, a lost calf, and the hatch at the end of the north tunnel
    /// down to the Vats.
    fn undercroft(&self, thing: &str) -> Vec<Step> {
        match thing {
            "cow_1" | "cow_2" | "cow_3" => vec![
                line("A cow, chewing. It has four eyes, two over two, and every one of them is looking somewhere different."),
                say("Pip", "Vet Hollis said four eyes was perfectly normal. He said it very fast."),
            ],
            "teepee" => vec![
                line("A teepee made of sheet metal and blue tarp, stitched with wire. Over the door is a road sign, bolted on upside down: HEARTHVALE 3 MILES."),
            ],
            "fire" => vec![
                line("An oil drum with a fire in it and a hole cut in the side for the draught. Someone has stood four mugs on the rim, each a different size."),
                line("You warm your hands, and someone passes you a mug. Health and potions restored."),
                Step::Rest,
            ],
            "hay" => vec![
                line("Crates of hay, stencilled: COW, 4-EYED (40). The cows were a mistake too, and somebody still sends them dinner."),
            ],
            "vats_hatch" if self.has("seven_met") => vec![
                line("Seven lays his hand on the plate. The ring round the hatch goes from slate to teal."),
                line("The lid lifts. A ladder goes down into cold light and the smell of salt water."),
                say("Seven", "That logs me. Now they know whose side I'm on. I feel sick. I'm coming with you."),
                say("Pip", "Row nine, third tank from the bright one. Let's get your mum."),
                Step::Set("ch11_done"),
                Step::Recast,
                Step::Goal,
            ],
            "vats_hatch" => vec![
                line("A hatch in the floor at the end of the tunnel, ringed in teal paint, shut. A small plate by it wants a Curator's hand."),
            ],
            _ => vec![],
        }
    }

    /// The shutter to row nine, held down by the two coolant lines: up once both valves are shut.
    pub fn shutter_up(&self) -> bool {
        self.has("valve_west") && self.has("valve_east")
    }

    /// The shut shutter, looked at or walked into.
    fn shutter(&self) -> Vec<Step> {
        if !self.has("shutter_seen") {
            return vec![
                line("A steel shutter with a 9 over it, down to the floor. The plate beside it says: TECHNICIAN SEVEN. ACCESS WITHDRAWN."),
                say("Pip", "They've locked Seven out already. He only opened one hatch!"),
                line("Two pipes run to the shutter, one from each wing, and the pressure in them holds it shut. Each has a valve on the wall."),
                say("Pip", "So we shut both valves, and the shutter opens."),
                Step::Set("shutter_seen"),
                Step::Goal,
            ];
        }
        vec![line(if self.has("valve_west") {
            "The shutter shudders, but it stays down. The valve in this wing, the east one, still holds it."
        } else if self.has("valve_east") {
            "The shutter shudders, but it stays down. The valve at the far end of the west wing still holds it."
        } else {
            "The shutter is down. Both valves still hold it: one on this wing's wall, one at the far end of the west wing."
        })]
    }

    /// Turning off a coolant valve; the second one lets the shutter up.
    fn valve(&self, which: &'static str) -> Vec<Step> {
        vec![
            line("You lean on the wheel. It sticks, and gives, and turns all the way round, and the pipe under it stops humming."),
            Step::Set(which),
            Step::Recast,
            Step::Then(|s: &Story| {
                if s.shutter_up() {
                    vec![
                        line("In the east wing something heavy lets go. The shutter rattles up into the wall and stays there."),
                        say("Pip", "That's it! Row nine. Third tank from the bright one."),
                    ]
                } else {
                    vec![say("Pip", "That's one. The other one's in the other wing.")]
                }
            }),
            Step::Goal,
        ]
    }

    /// The Vats: the spares asleep in their rows, the shutter to row nine and the two valves that let it up.
    fn vats(&self, thing: &str) -> Vec<Step> {
        match thing {
            "shutter" => self.shutter(),
            "valve_west" | "valve_east" if self.has(thing) => vec![
                line("The valve is shut. Its wheel has gone grey, and it has stopped humming."),
            ],
            "valve_west" if !self.has("vats_west") => vec![
                line("A wheel on the wall, with a pipe under it that hums. Two of the failed ones stand in front of it. They have turned round."),
                Step::Fight("vats_west"),
            ],
            "valve_east" if !self.has("vats_east") => vec![
                line("A wheel on the wall, with a pipe under it that hums. Something wet slides in front of it, and then two more somethings."),
                Step::Fight("vats_east"),
            ],
            "valve_west" => self.valve("valve_west"),
            "valve_east" => self.valve("valve_east"),
            "terminal" if self.has("hilde_free") => vec![
                line("ROWS 1 TO 8: SPARES, ASLEEP. ROW 9: ITERATION 39, GROWING. SUBJECT H: REMOVED FROM THE QUEUE, BY HAND."),
                say("Pip", "By hand. That was us. I want that one framed."),
            ],
            "terminal" => vec![
                line("ROWS 1 TO 8: SPARES, ASLEEP. ROW 9: ITERATION 39, GROWING. SUBJECT H: RESET IN PROGRESS."),
                say("Pip", "Thirty-nine. The town's still warm, and they're growing the next one. Come on."),
            ],
            "vat_farmer" => vec![
                line("A man asleep in teal water, with Farmer Dunn's hair and Farmer Dunn's chin. The card on the tank says TEMPLATE F, SPARE."),
                say("Pip", "He'd hate it in there. He won't even stand in the rain."),
            ],
            "vat_broken" => vec![
                line("This one is broken, and the glass is all on the outside. Whoever was in it let themselves out."),
                say("Pip", "Good. I hope they're having soup."),
            ],
            "specimen_cart" => vec![
                line("A trolley of jars with neat labels: EYES, HUMAN, 2. EYES, COW, 4. ARMS, SMITH, 3. Somebody has put a question mark after the last one, and somebody else has rubbed it out."),
            ],
            _ => vec![],
        }
    }

    /// Row nine: the next you, the next Pip, the next Dad, and Mum, third from the bright one; the Thirty-Seven under
    /// the drain; the lift up to the Archive.
    fn row_nine(&self, thing: &str) -> Vec<Step> {
        match thing {
            "vat_bright" => vec![
                line("The tank with its lamp on. Asleep in it is somebody with your hair and your ears. The card says SUBJECT 39, and the space for a name is empty."),
                say("Pip", "It's you. It's the next you, for the next town. They've started already."),
            ],
            "vat_pip" => vec![
                line("Red hair, drifting in the water. The card says TEMPLATE P, 39."),
                say("Pip", "That's me. Do I really sleep with my mouth open? You could have said, {name}."),
            ],
            "vat_bram" => vec![
                line("A big man, asleep, with Dad's shoulders and none of his scars. The card says TEMPLATE B, 39."),
                say("Pip", "It looks like him. But he's never met you. It isn't him."),
                line("You stand there for a while anyway."),
            ],
            "reset_terminal" if self.has("hilde_free") => vec![
                line("SUBJECT H. RESET STOPPED AT 74 PER CENT. The list under it has stopped too, one line above FAMILY."),
            ],
            "reset_terminal" => vec![
                line("SUBJECT H. RESET 74 PER CENT. REMOVED: THE INN. THE FEAST. HOW TO MAKE STEW. NEXT: FAMILY (2)."),
                say("Pip", "They're taking her memories out, one at a time. Family's next. That's us! We're not too late."),
            ],
            "drain" if self.has("thirty_seven") => vec![
                line("The grate is back in its place, with clear water running away under it. Nothing is breathing down there now."),
            ],
            "drain" => vec![
                line("A grate in the floor, as wide as a cart. Every tank in the Vats empties into it. Something down there is breathing."),
            ],
            "vat_hilde" if self.has("hilde_free") => vec![line("An empty tank. The card still says SUBJECT H.")],
            "vat_hilde" if self.has("thirty_seven") => vec![
                line("The last of the water runs out and the glass slides up. Mum falls forward, and you catch her. She is very cold, and she holds on."),
                Step::Set("hilde_free"),
                Step::Recast,
                say("Pip", "Hilde? It's Pip. Please remember Pip."),
                Step::Goal,
            ],
            "vat_hilde" if self.has("drain_started") => vec![
                line("The water in Mum's tank is going down, slowly. You can't stand here and wait for it. The Thirty-Seven is right behind you."),
            ],
            "vat_hilde" => vec![
                line("Mum. Asleep in teal water, in her apron. The card says SUBJECT H, RESET IN PROGRESS."),
                say("Seven", "There, I've stopped the reset. Now I'm letting the water out. It all goes down that drain in the floor, and then... oh. Oh no."),
                line("Hands come up through the grate. Too many hands. What climbs out is made of people, all stuck together, and it has Dad's hair, and Pip's, and yours."),
                say("Seven", "Those are the ones who were poured away. All thirty-seven towns. I didn't know they were still alive down there."),
                Step::Set("drain_started"),
                Step::Recast,
                Step::Goal,
            ],
            "lift" if self.has("hilde_met") => vec![
                line("You press the button, and the doors open on a small bright room with three more buttons: VATS, ARCHIVE, SURFACE. The last one is dark. CAPTAIN'S BADGE ONLY, it says."),
                say("Pip", "Surface. The surface of what?"),
                say("Seven", "Outside. Really outside. I've only ever seen it on a warning poster. But you need the Archive first. It's on the way."),
                Step::Set("ch12_done"),
                Step::Recast,
                Step::Goal,
            ],
            "lift" => vec![
                line("A lift, shut, with one button, and the button points up. You aren't going anywhere without Mum."),
            ],
            _ => vec![],
        }
    }

    /// Seven in the Vats: the elder's soup (a rest), and where things are.
    fn seven_below(&self) -> Vec<Step> {
        if self.has("hilde_met") {
            return vec![say("Seven", "She said thank you. To me. Nobody's ever said that to me.")];
        }
        if self.has("hilde_free") {
            return vec![say("Seven", "She's awake! Talk to her. It helps them remember.")];
        }
        vec![
            say("Seven", if self.has("soup_vats") {
                "You look tired again. Here, more of Elder Nine's soup."
            } else {
                "Elder Nine sent soup, in a flask. She said you'd forget to eat."
            }),
            Step::Set("soup_vats"),
            line("You and Pip share it. Health and potions restored."),
            Step::Rest,
            say("Seven", if self.has("drain_started") {
                "Please be careful. And be kind to it, if you can."
            } else if self.has("row_seen") {
                "Your mother is the third from the bright one. I'll let the water out as soon as you're there to catch her."
            } else {
                "The shutter's in the east wing. The valves are on the walls, one in each wing. I'd come, but I'm holding the flask."
            }),
        ]
    }

    /// Mum, out of the tank.
    fn hilde_out(&self) -> Vec<Step> {
        if self.has("hilde_met") {
            return vec![say("Hilde", "Carrots. It was carrots. Go on, love. I'm right behind you.")];
        }
        vec![
            say("Hilde", "You're thin. Have you been eating? I had a stew on. I can't... I can't remember what goes in it."),
            line("She looks at you for a long moment, searching your face."),
            say("Hilde", "{name}. You're my {name}. They took the stew, but they didn't get to you."),
            say("Hilde", "Where's your father?"),
            line("You tell her. It doesn't take long. She keeps hold of your sleeve the whole time."),
            say("Hilde", "He always knew something was wrong. He used to stand at the window at night. I should have asked him what he was looking at."),
            say("Hilde", "Captain Vess brought me down here. He stopped on the way, at a room full of shelves. He said, 'That's your husband, madam. All of him.'"),
            say("Seven", "That's the Archive. Everything that ever happened in every Hearthvale is kept there. Every Bram, too."),
            say("Hilde", "Then that's where we're going. I'm not leaving him on a shelf."),
            Step::Set("hilde_met"),
            Step::Goal,
        ]
    }

    /// The Surface: the dome from outside, the stones the first humans left, the Spire's door.
    fn surface(&self, thing: &str) -> Vec<Step> {
        match thing {
            "dome_out" => vec![
                line("The top of a glass dome sticks out of the frost. A long way down inside it is a black patch with a few red specks in it. That's Hearthvale."),
                say("Pip", "It's so small. I thought it was everywhere."),
            ],
            "cairn" => vec![
                line("Somebody piled these stones up, a long time ago. On two of them are red handprints. Hands like yours."),
                line("A flat stone on top has a red arrow painted on it. It points past the Spire, at the hills."),
                if self.has("cairn") {
                    say("Pip", "That way. They went that way.")
                } else {
                    say("Pip", "Vess said the first humans were just gone. They weren't gone! They went that way.")
                },
                Step::Set("cairn"),
            ],
            "spire_door" if !self.has("frost_big") => vec![
                line("The Spire's door. There is a plate beside it for a badge. You can't reach it with that thing lying in front."),
            ],
            "spire_door" => vec![
                line("You hold the captain's badge to the plate. The door opens without a sound, and warm white light comes out."),
                say("Pip", "Last door. I've stopped being scared of doors. I'm scared of what's behind them now."),
                Step::Set("ch14_done"),
                Step::Recast,
                Step::Goal,
            ],
            _ => vec![],
        }
    }

    /// The Spire's hall: today's schedule, and a pair of boots.
    fn spire(&self, thing: &str) -> Vec<Step> {
        match thing {
            "schedule" => vec![
                line("TODAY. 1: THE SUBJECT ARRIVES. 2: THE SUBJECT IS OFFERED A HOME. 3: THE SUBJECT SAYS YES. 4: HEARTHVALE 39 OPENS."),
                say("Pip", "It's already written down what you're going to say."),
            ],
            "boots_case" => vec![
                line("A pair of old boots in a glass case. HUMAN BOOTS. FOUND BY AN OPEN DOOR, WITH A NOTE: 'SPARES. HELP YOURSELF.'"),
                say("Pip", "Spares. They packed! Nobody packs spare boots to die out."),
                Step::Set("boots"),
            ],
            _ => vec![],
        }
    }

    /// The Director, before the fight: why the towns are burned, and the offer.
    fn director(&self) -> Vec<Step> {
        vec![
            Step::Set("hall_walked"),
            Step::Recast,
            line("The Director watches you come. Mum and Seven walk up the hall and stand beside you."),
            say("The Director", "Good evening, {name}. You're on time. I have it written down."),
            say("Hilde", "You burned my home."),
            say("The Director", "Yes. Thirty-eight times. I didn't enjoy it. May I tell you why?"),
            say("The Director", "The first humans never stayed anywhere. They went over every hill there was. Then one day they were gone, all of them."),
            say("The Director", "I was sent to find out what was wrong with them. So I grow a village, and I tell it to stay. If one village ever does, I can keep humans safe for good."),
            say("Seven", "Thirty-eight villages, Director. You never asked any of them what they wanted."),
            say("The Director", "Then I'll ask. I can grow Hearthvale again tonight. Your father at the table. Your mother's stew. You won't remember any of this."),
            choose(vec![
                ("No. Open the dome.", refuse()),
                ("Take us home.", vec![
                    say("Pip", "{name}? You mean it?"),
                    say("The Director", "It doesn't hurt. You go to sleep, and then it's morning."),
                    choose(vec![("No. Open the dome.", refuse()), ("Yes. Take us home.", go_home())]),
                ]),
            ]),
        ]
    }

    /// The Director, beaten, on the step: you say what happens now. The third answer needs everything the first
    /// humans and the Brams left to be found.
    fn decide(&self) -> Vec<Step> {
        let mut options = vec![("Open the dome.", open_dome())];
        if self.case_made() {
            options.push(("They never died out. Look.", make_the_case()));
        }
        options.push(("Take us home.", go_home()));
        options.push(("Not yet.", vec![line("The Director nods. It isn't going anywhere. It never has.")]));
        vec![
            say("The Director", "I have nothing written down for this. If I open the dome they'll walk out, and one day they'll be gone. What do you want me to do?"),
            choose(options),
        ]
    }

    /// Everything the case for the hidden ending rests on: all five logs, the stones and their arrow, the boots.
    pub fn case_made(&self) -> bool {
        ["log_1", "log_2", "log_3", "log_4", "log_5", "cairn", "boots"].iter().all(|f| self.has(f))
    }

    /// The Archive: three logs of earlier Brams, each getting further than the last; two more in crates; Dad's own.
    fn archive(&self, thing: &str) -> Vec<Step> {
        match thing {
            "log_1" | "log_2" | "log_3" if self.has(thing) => vec![line(match thing {
                "log_1" => "HEARTHVALE 1. The man with Dad's face takes one step into the forest, and stops.",
                "log_2" => "HEARTHVALE 19. The man with Dad's face cuts a B into a tree, for whoever comes next.",
                _ => "HEARTHVALE 37. The man with Dad's face looks up at you, and says to send the child next time.",
            })],
            "log_1" => vec![
                line("You touch the cube, and a picture lights up inside it. HEARTHVALE 1."),
                line("A man with Dad's face stands at the edge of the Wyrmwood. He takes one step in, and stops. Then the log says: FOREST CROSSED. TOWN BURNED."),
                say("Pip", "That's the first Bram there ever was. They burned a whole town because he took one step."),
                Step::Set("log_1"),
                Step::Then(|s: &Story| s.perk_choice()),
                Step::Then(|s: &Story| s.logs_played()),
            ],
            "log_2" => vec![
                line("You touch the cube. HEARTHVALE 19."),
                line("The same man walks in the Wyrmwood, at night. He has got a long way. He takes out a knife and cuts a letter into a dead tree: B."),
                line("He says it's so the next one knows it can be done. FOREST CROSSED. TOWN BURNED."),
                say("Pip", if self.has("carved_seen") {
                    "The B on the dead tree! That was him. He left it there for us."
                } else {
                    "We walked right past that tree! He left it there for us, and we never saw it."
                }),
                Step::Set("log_2"),
                Step::Then(|s: &Story| s.logs_played()),
            ],
            "log_3" => vec![
                line("You touch the cube. HEARTHVALE 37. The town just before yours."),
                line("The same man reaches the grey door. He pushes it, and hits it, and it doesn't open. Then he looks up, as if he knows that somebody is watching."),
                line("\"I always get this far,\" he says. \"I can't do it alone. Next time, send the child.\" TOWN BURNED."),
                say("Pip", "Next time was us. And he did it. He sat you down in that kitchen and he sent you."),
                Step::Set("log_3"),
                Step::Then(|s: &Story| s.logs_played()),
            ],
            "log_4" => vec![
                line("A crate of logs. You pick one up. HEARTHVALE 9. The town is burning. A girl climbs down a hatch with a four-eyed calf under one arm. SUBJECT NOT FOUND. TOWN BURNED."),
                say("Pip", "Elder Nine! She was younger than us. And she went back for the cow."),
                Step::Set("log_4"),
            ],
            "log_5" => vec![
                line("A crate of logs. You pick one up. HEARTHVALE 22. Two people your age race to the warning sign and back. One has red hair. \"I win,\" he shouts. \"Best of three!\" Then the log says: TOWN BURNED."),
                say("Pip", "That's us. Sixteen towns ago, that's us. ...So I have always known you. They didn't load that. It just kept happening."),
                Step::Set("log_5"),
            ],
            "archive_terminal" => vec![
                line("LOGS HELD: ALL. LOGS WATCHED: NONE. The second line has been NONE for a very long time."),
                say("Pip", "They kept every single day, and nobody ever looked."),
            ],
            "dad_shelf" if self.has("dad_log") => vec![line("An empty shelf. Mum has the cube that was on it.")],
            "dad_shelf" if !self.has("vess") => vec![
                line("A shelf with a single log on it, and its light is gold. HEARTHVALE 38. You get one step towards it. \"Not that one, Subject,\" says Captain Vess."),
            ],
            "dad_shelf" => vec![
                line("The log with the gold light. HEARTHVALE 38. TEMPLATE B. You touch it."),
                Step::Flash("textures/archive/flash_dad.png"),
                line("It is the night of the Harvest Feast. Dad stands by the table at home. You have just gone out of the door. He looks up."),
                line("\"I don't know who you are,\" he says, \"but I think you can hear me. My child is going through that forest tonight. I asked them to.\""),
                line("\"Don't tell them they did something wrong. Going to see what's there is the best thing about us.\""),
                line("\"And Hilde, if you ever see this: it was me who broke the blue jug. I love you. Good night.\""),
                Step::Flash(""),
                say("Hilde", "I knew it was him. I always knew it was him."),
                line("She laughs, and then she cries, and then she takes the cube off the shelf and puts it in her apron pocket."),
                say("Hilde", "He's coming with us. Let's go and see what's there."),
                Step::Set("dad_log"),
                Step::Recast,
                Step::Goal,
            ],
            "lift_up" if self.has("dad_log") => vec![
                line("You hold Captain Vess's badge to the plate. The doors open, and cold air comes down the shaft. It smells of nothing you know."),
                say("Pip", "That's outside. That's really outside. I think I'm going to be sick. In a good way."),
                Step::Set("ch13_done"),
                Step::Recast,
                Step::Goal,
            ],
            "lift_up" if self.has("vess") => vec![
                line("The lift to the surface. You have the badge. But Dad's log is still on its shelf."),
            ],
            "lift_up" => vec![line("The lift to the surface. It opens for a captain's badge, and the captain is standing in front of it.")],
            _ => vec![],
        }
    }

    /// What the first log teaches: the Brams before you learnt something, and some of it is in you. You choose one of
    /// two, and Pip takes the other.
    fn perk_choice(&self) -> Vec<Step> {
        use crate::battle::rules::Perk;
        let (a, b) = (Perk::QuickStart, Perk::ToughSkin);
        vec![
            line("You know how he stands. You stand like that. There is some of him in you, and you can use it. Choose one:"),
            Step::Say("", format!("{}: {}", a.name(), a.text())),
            Step::Say("", format!("{}: {}", b.name(), b.text())),
            Step::Choose(vec![(a.name().to_string(), vec![Step::Set(a.flag())]), (b.name().to_string(), vec![Step::Set(b.flag())])]),
            Step::Then(|s: &Story| {
                let mine = if s.has(Perk::QuickStart.flag()) { Perk::ToughSkin } else { Perk::QuickStart };
                vec![Step::Say("Pip", format!("Then I'll have {}. We'll cover for each other.", mine.name()))]
            }),
        ]
    }

    /// After each of the three logs: the last one shows you how the Curators work, and how to spoil it.
    fn logs_played(&self) -> Vec<Step> {
        if self.logs() < 3 {
            return vec![Step::Goal];
        }
        vec![
            line("Three logs, and they all work the same way. The Curators write down what will happen, and then they do it."),
            line("But you left the schedule. So you can change what's written. You have learned to Rewrite."),
            line("Rewrite: once in every fight, aim at a foe and it forgets its next move. It doesn't use up your turn."),
            Step::Set("rewrite"),
            line("Mum and Seven go on ahead, and stop a few steps from Captain Vess."),
            Step::Recast,
            Step::Goal,
        ]
    }

    /// Captain Vess, before the lift to the surface: he lets you look at the logs, and then he says why they burn it.
    fn vess(&self) -> Vec<Step> {
        if self.logs() < 3 {
            return vec![
                say("Captain Vess", "Good morning, Subject. Play the logs, by all means. Everyone should see how this ends."),
                say("Pip", "He's letting us look round. I don't like how polite he is."),
            ];
        }
        vec![
            say("Captain Vess", "You've seen them, then. Thirty-eight times somebody walked out, and thirty-eight times I burned the town."),
            say("Pip", "Why? They only wanted to see what was there!"),
            say("Captain Vess", "So did the first humans. They went everywhere. They never stopped. And then one day there were none left, anywhere."),
            say("Captain Vess", "We don't go anywhere. We keep things. We are still here. That is the difference between us."),
            say("Hilde", "You kept my husband on a shelf!"),
            say("Captain Vess", "He is quite safe there, madam. Now, Subject: the lift behind me goes outside, and you do not. Back to your tank, please."),
            Step::Set("vess_met"),
            Step::Recast,
            Step::Goal,
            Step::Fight("vess"),
        ]
    }

    /// The elder: what the Discards are, and what the Threshold Test is, from the other side of it.
    fn elder(&self) -> Vec<Step> {
        if !self.has("elder_met") {
            return vec![
                say("Elder Nine", "Another one down the ladder. Sit, sit. You're safe here. They don't count us any more."),
                line("She hands you a tin mug of something hot and brown. You and Pip drink it by the fire. Health and potions restored."),
                Step::Rest,
                say("Elder Nine", "The Curators call us Discards. We're from the towns before yours. Some of us were grown wrong, and some of us ran when ours was burned."),
                say("Pip", "You look just like Farmer Dunn."),
                say("Elder Nine", "I should. We were grown from the same Dunn. I'm from the ninth town. That's my name, Elder Nine."),
                say("Elder Nine", "Thirty-seven towns, child, and somebody walked out of every one. The Curators burn the town each time, and they've never once understood it."),
                say("Elder Nine", "Often it was a Bram. You have his eyes."),
                say("Pip", "We're looking for a Hilde. They took her alive. She's in the Vats."),
                say("Elder Nine", "Then she's in row nine, waiting to have her memory wiped. You'll need help. There's one Curator who's kind to us. He's in grey, past the hay, to the east. Ask him."),
                Step::Set("elder_met"),
                Step::Goal,
            ];
        }
        if self.has("hilde_free") {
            return vec![
                say("Elder Nine", "You went down there and came back with your mother. In thirty-seven towns nobody has done that. There's soup."),
            ];
        }
        if self.has("seven_met") {
            return vec![
                say("Elder Nine", "He's going with you? Good. He's been wanting to do something brave for years. Come back for the soup."),
            ];
        }
        vec![say("Elder Nine", "East, past the hay. The one in grey, with the little slate. Don't shout. He frightens easily.")]
    }

    /// Tally's stall: scrap blades and tarp coats, for gold (the same shop as Harl's).
    fn trader(&self) -> Vec<Step> {
        let mut s = vec![];
        if !self.has("trader_met") {
            s.push(Step::Set("trader_met"));
            s.push(say("Tally", "Never stolen, only found. Blades from old drones, coats from tarps. I take gold."));
        }
        let mut options: Vec<(String, Vec<Step>)> = vec![];
        if !self.gear.contains("scrap") {
            options.push(("Scrap blade, +3 attack (60 gold)".into(), vec![Step::Buy("scrap", 60)]));
        }
        if !self.gear.contains("coat") {
            options.push(("Tarp coat, +12 health (50 gold)".into(), vec![Step::Buy("coat", 50)]));
        }
        if options.is_empty() {
            s.push(say("Tally", "That's the lot. You've bought me out."));
            return s;
        }
        s.push(Step::Say("Tally", format!("What'll it be? You've got {} gold.", self.gold)));
        options.push(("Just looking".into(), vec![say("Tally", "Look all you like. Looking is free.")]));
        s.push(Step::Choose(options));
        s
    }

    /// Wick, the kid in goggles: Clover the calf is lost up the north tunnel with something that moans in it.
    fn kid(&self) -> Vec<Step> {
        if self.has("kid_paid") {
            return vec![say("Wick", "Clover won't leave my side now. She's even looking at me with all four eyes. It's a bit much.")];
        }
        if self.has("calf_found") {
            return vec![
                say("Wick", "You found her! Here. It's everything in the tin."),
                Step::Gold(40),
                Step::Set("kid_paid"),
            ];
        }
        if self.has("kid_quest") {
            return vec![say("Wick", "She's still up the north tunnel. Please. She's only little.")];
        }
        vec![
            say("Wick", "Hey. You can fight, can't you? You've got a proper weapon and everything."),
            say("Wick", "My calf's gone up the north tunnel, and something in there is moaning. She's called Clover. Will you get her?"),
            Step::Set("kid_quest"),
        ]
    }

    /// Seven: a junior Curator who loves the exhibit, and has been watching you for years.
    fn seven(&self) -> Vec<Step> {
        vec![
            line("A short Curator in grey overalls stands under the lamp, holding a slate to his chest. He jumps when he sees you. Then he looks glad."),
            say("Seven", "It's you. It's really you. I'm Seven. I look after the exhibit. That is, I looked after Hearthvale."),
            say("Seven", "I typed your name on the schedule. {name}. I'm only supposed to use the number, but you all have names. I've watched you since you woke up."),
            say("Pip", if self.has("viewer_seen") {
                "The warm telescope, with the card on it. That was you!"
            } else {
                "The name on the screen! That was you!"
            }),
            say("Seven", "I never wanted it burned. Nobody asks a junior technician. So I bring these people food, and I don't write it down."),
            say("Seven", "Your mother is in the Vats, below us. Row nine, the third tank from the bright one. The hatch is at the end of the north tunnel, and it only opens for a Curator's hand."),
            say("Seven", "I'll open it. It will write down that it was me, and then I can't go back. ...Yes. I'll open it. Come on."),
            Step::Set("seven_met"),
            Step::Recast,
            Step::Goal,
        ]
    }

    /// Reading the third console sounds the alarm: the red light, and the big drone drops in front of the hatch.
    fn console_alarm(&self) -> Vec<Step> {
        if self.has("alarm") || !["console_1", "console_2", "console_3"].iter().all(|c| self.has(c)) {
            return vec![];
        }
        vec![
            line("The console chimes, politely. SUBJECT AT TERMINAL. The teal light along the wall goes red."),
            line("At the east end a panel slides back in the ceiling, and a big drone lets itself down in front of the hatch, turning its lens slowly towards you."),
            say("Pip", "A polite alarm. I hate that more. And now that thing's in front of our hatch."),
            Step::Set("alarm"),
            Step::Recast,
            Step::Goal,
        ]
    }

    /// Things to look at in the burnt town (Hearthvale Burning): the same spots as the town, each as the purge left it.
    fn burning(&self, thing: &str) -> Vec<Step> {
        let told = self.has("ch8_done");
        match thing {
            "ruin_home" if !told => vec![
                line("Home: four black walls under what's left of the roof."),
                say("Pip", "Your dad's round the side. Look."),
            ],
            "ruin_home" => vec![line("Home. Four black walls, and nothing in them you could carry out.")],
            "ruin_pips_house" => vec![
                line("Pip's house, scorched walls and half a roof, like yours."),
                say("Pip", "That was my house. I'm not going to say anything funny. That's how you know it's bad."),
            ],
            "inn" if !told => vec![
                line("The inn is on fire from the roof down, flames in every window."),
                say("Pip", "Hilde?! Hilde! ...Don't go in. The roof's about to come in. Your dad first. He's by the house."),
            ],
            "inn" => vec![
                line("The inn, on fire from the roof down. Nobody is in it."),
                say("Pip", "Alive. He said alive. Hold on to that, and so will I."),
            ],
            "smithy" => vec![
                line("The smithy's roof is on fire, and the forge inside is hotter than it has ever been. No sign of Smith Harl. No sign of anyone."),
            ],
            "hall_front" => vec![
                line("The Mayor's hall, roof on, windows whole, not a mark of smoke on it, in the middle of a burning town."),
                say("Pip", "Why does it get to be fine?"),
            ],
            "elders_lodge" => vec![
                line("Elder Wenna's lodge and the teepees round it: burnt, and empty. Nobody sits at the fire pit."),
            ],
            "quest_board" => vec![
                line("QUEST BOARD. Charred black. One card is left, pinned at its corner: THE CENSUS. THE MAYOR WOULD LIKE TO COUNT YOU. AGAIN."),
                say("Pip", "He did count us. Right to the end."),
            ],
            "well" => vec![line("The well. The rope has burnt through, and far down the water lies black with ash.")],
            "training_dummy" => vec![
                line("The dummy stands in the yard, scorched down one side, still ready."),
                say("Pip", if self.has("duel_lost") { "Best of one, no help. I never did give you your rematch." } else { "Best of one, no help. I never did get my rematch." }),
            ],
            "signpost" => vec![line("The signpost, black but standing: WEST: Millrun. EAST: the Fields. NORTH: Old Mine. Every arm points into smoke.")],
            "market_stall" => vec![line("The market stall, its awning scorched and torn along the edge. Nobody is selling anything.")],
            "warning_sign" => vec![
                line("THE WYRMWOOD. DON'T. Charred, but you can still read it. It's the only thing on the south road still standing."),
                say("Pip", "Well. They did say."),
            ],
            _ => vec![],
        }
    }

    fn bram(&self) -> Vec<Step> {
        if !self.named() {
            return vec![say("Bram", "Elder Wenna's lodge is south-east, past the teepees. Go on, she's expecting you. Probably.")];
        }
        if self.has("ch5_done") {
            if self.has("ch6_done") {
                return vec![
                    say("Bram", "Back in one piece. Good. ...Did you find it? No? Then it's still out there."),
                    say("Bram", "Keep going. And not a word to your mother."),
                ];
            }
            return vec![
                say("Bram", "The road south, past the pond. Go on. Take Pip, and mind the trail."),
                say("Bram", "Stay on it. Whatever you hear, stay on it."),
            ];
        }
        if self.has("pip_duel") {
            return self.bram_in_private();
        }
        let mut s = vec![];
        if !self.has("bram_named") {
            s.push(Step::Set("bram_named"));
            s.push(say("Bram", "{name}, is it? Suits you. Mostly."));
            s.push(say("Bram", "Your mother would like to hear it. She's at the inn, as ever."));
        } else if self.has("pip_joined") {
            s.push(say("Bram", "Out with Pip again? Mind how you go. And never go near the Wyrmwood."));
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
                say("Hilde", "The trapdoor's across the room, past the fire. Clear them out and there's 30 gold in it."),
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
                say("Hilde", "Ten rumps! And nearly all exactly the same size. Isn't that handy."),
                say("Hilde", "That's the feast sorted. Here, for your trouble. And sit down, you're having dinner."),
                Step::Gold(30),
                Step::Rest,
                line("You have dinner. Health and potions restored."),
                say("Pip", "Five each. A draw. I demand a rematch."),
                Step::Set("ch3_done"),
                Step::Then(|st: &Story| st.chapter_four_start()),
            ]);
            return s;
        }
        if self.has("ch3_done") && !self.has("letter") {
            s.extend(self.chapter_four_start());
            return s;
        }
        if self.has("flour") && !self.has("ch4_done") {
            s.extend([
                say("Hilde", "Flour! Two whole sacks. Bless Oswin. Did he say anything about that letter?"),
                say("Pip", "He said there's no Tamsin. Then he went very quiet."),
                say("Hilde", "Tamsin Reed. I nearly said I knew her. Isn't that silly? I don't."),
                say("Hilde", "Here, for your trouble. And sit, you two. Dinner."),
                Step::Gold(40),
                Step::Rest,
                line("You have dinner. Health and potions restored."),
                Step::Set("ch4_done"),
                Step::Then(|st: &Story| st.chapter_five_start()),
            ]);
            return s;
        }
        if self.has("ch4_done") && !self.has("spit") {
            s.extend(self.chapter_five_start());
            return s;
        }
        if self.has("spit_mended") && !self.has("feast") {
            s.extend(self.feast());
            return s;
        }
        if self.has("pip_duel") && !self.has("ch5_done") {
            s.push(say("Hilde", "Your father went home early. He wants a word, he said. He never goes home early."));
            return s;
        }
        if self.has("feast") && !self.has("pip_duel") {
            s.push(say("Hilde", "Go on, the training yard, by the dummy. Pip hasn't sat still since the soup."));
            return s;
        }
        if self.has("spit") && !self.has("ch5_done") {
            s.push(say("Hilde", "Harl's at the smithy, love, fretting over that spit. The feast can't start without it."));
            return s;
        }
        if self.has("letter") && !self.has("ch4_done") {
            s.push(say("Hilde", "The mill's east, past Rook's camp in the woods. The west road's bridge is out."));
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
        if self.has("spit") && !self.has("harl_mine") {
            s.extend([
                say("Smith Harl", "The feast spit. Snapped clean in two, and the feast is tonight. And no iron left in the valley."),
                say("Smith Harl", "There's iron up the Old Mine. They shut it forty years back. Nobody remembers who shut it."),
                say("Smith Harl", "The guard won't let anyone up the north road without the Mayor's say-so. Ask Gorrin?"),
                Step::Set("harl_mine"),
                Step::Goal,
            ]);
            return s;
        }
        if self.has("metal") && !self.has("spit_mended") {
            s.extend([
                say("Smith Harl", "Let's see it, then."),
                line("He turns the plate over and over. 'This isn't iron. It's lighter than iron, and harder. It isn't anything.'"),
                say("Smith Harl", "...It'll do. Watch this."),
                line("He mends the spit with two hands and holds it steady with the third."),
                say("Smith Harl", "There. Here's for your trouble. And there's enough left over for a sharper edge, and a vest."),
                Step::Gold(30),
                Step::Set("spit_mended"),
                Step::Goal,
            ]);
            return s;
        }
        if self.has("harl_mine") && !self.has("metal") {
            s.push(say("Smith Harl", "Up the north road, through the mine. Bring me iron. Any iron."));
        }
        let mut options: Vec<(String, Vec<Step>)> = vec![];
        if !self.gear.contains("sword") {
            options.push(("Iron sword, +2 attack (25 gold)".into(), vec![Step::Buy("sword", 25)]));
        }
        if !self.gear.contains("vest") {
            options.push(("Padded vest, +8 health (20 gold)".into(), vec![Step::Buy("vest", 20)]));
        }
        // the mine's metal improves what you have: an edge on the iron sword, plates on the padded vest
        if self.has("spit_mended") && self.gear.contains("sword") && !self.gear.contains("steel") {
            options.push(("Mine-metal edge, +2 attack (45 gold)".into(), vec![Step::Buy("steel", 45)]));
        }
        if self.has("spit_mended") && self.gear.contains("vest") && !self.gear.contains("plate") {
            options.push(("Mine-metal vest, +10 health (40 gold)".into(), vec![Step::Buy("plate", 40)]));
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
    /// Whether a thing to look at can be tapped now. The Iron Door is looked at while it is shut; once it is open its
    /// picture is the way in (Henry 2026-12-16: a tap on the door gave the road's "doesn't know you" talk instead of
    /// the look, and the goal stayed).
    /// Pictures laid over the map as people, so they appear and go with the story (an open door, a hatch, the sentry's
    /// remains aside): not someone to talk to. Henry 2026-12-16: tapping the open Iron Door got "They nod politely".
    pub fn overlay(who: &str) -> bool {
        matches!(who, "door_open" | "alarm_light" | "sealed_door_open" | "hatch_open" | "vats_hatch_open" | "valve_west_shut" | "valve_east_shut"
            | "shutter_up" | "tank_drained" | "lift_open" | "lift_up_open" | "spire_door_open" | "dad_shelf_bare" | "thorn_wall" | "rockfall")
    }

    /// Whether a tap on a thing's picture looks at it. A thing that is also a way through (a hatch, a shutter, the Iron
    /// Door) is looked at while the way is shut, and is the door itself once it's open (Henry 2026-12-16: tapping the
    /// open hatch read its words again and never went down).
    pub fn tappable(&self, thing: &str) -> bool {
        crate::map::objects::door_of(thing).is_none_or(|door| self.road_closed(door).is_some())
    }

    pub fn look(&self, thing: &str, map: &str) -> Vec<Step> {
        match (map, thing) {
            ("burning", _) => self.burning(thing),
            ("corridor", _) => self.corridor(thing),
            ("ring", _) => self.ring(thing),
            ("undercroft", _) => self.undercroft(thing),
            ("vats", _) => self.vats(thing),
            ("row_nine", _) => self.row_nine(thing),
            ("archive", _) => self.archive(thing),
            ("surface", _) => self.surface(thing),
            ("spire", _) => self.spire(thing),
            ("irondoor", "iron_door") if self.has("straggler") => vec![
                line("The door is shut. It doesn't know your hand. It was made for a Curator's."),
                say("Pip", "The post by the door has a plate the size of a hand. And we've got a Curator."),
            ],
            ("irondoor", "iron_door") if self.has("ch8_done") => vec![
                line("You walk up to the door, and the Curator looks round."),
                line("\"Halt. This door is not open to Subjects. Go back to your town,\" he says. Then he remembers there isn't one."),
                say("Pip", "We haven't got a town. You burned it."),
                Step::Fight("straggler"),
            ],
            ("irondoor", "scanner") if self.has("door_open") => vec![
                line("The plate's light is steady now. The door has what it wanted."),
            ],
            ("irondoor", "scanner") if self.has("straggler") => vec![
                line("You take the Curator's hand. It's warm, and heavier than it looks."),
                line("You lay it flat on the plate. The light on the plate stops blinking and stays on."),
                line("Something unlocks inside the cliff, and the door begins to grind aside."),
                Step::Set("door_open"),
                Step::Recast,
                say("Pip", "I'll go first. No, you go first. No. Together."),
                Step::Goal,
            ],
            ("irondoor", "scanner") => vec![
                line("A grey post with a smooth teal plate on it, the size of a hand. It hums, low, like the door. You don't touch it. It isn't for you."),
            ],
            ("hall", "desk") if self.purged() => vec![
                line("'Ordinary Human Customs, Vol. 2', open at 'Smiling, and When'. In the margin, in small neat writing: SUBJECT CROSSED THE WYRMWOOD. ITERATION 38 COMPROMISED."),
                line("Under it: PURGE: 64. And a tick, as if it were a shopping list."),
                say("Pip", "The Mayor was one of them. He signed our permit with a smile, and he wrote us down as 'subject'."),
            ],
            (_, "training_dummy") if !self.named() => {
                vec![line("A training dummy. Elder Wenna said to see her first. It's that kind of village.")]
            }
            (_, "training_dummy") if !self.has("dummy") => vec![
                line("The training dummy stares at nothing. It is ready."),
                Step::Fight("dummy"),
            ],
            (_, "training_dummy") if self.has("feast") && !self.has("pip_duel") => vec![
                line("Pip stretches, loudly, so the whole square can hear."),
                say("Pip", "Best of one. You and me, no help. Keep your potions, I'm not a monster. Ready?"),
                Step::Fight("pip_duel"),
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
            ("woods", "fire_pit") => vec![line("Rook's fire. It smells as if somebody cooked a rump on it.")],
            ("woods", "drying_rack") => vec![
                line("Hides on a rack. Behind them hangs a notch-stick: a row of ten notches for every year, as far back as the stick goes."),
            ],
            ("woods", "den") if self.has("boar_chief") => {
                vec![line("The tag says B-07. RESTOCK: SEASONAL. The straw underneath is laid out in a perfect rectangle.")]
            }
            ("woods", "den") => vec![line("The den. It smells of boar and, faintly, of hot metal.")],
            ("woods", "log") => vec![line("A mossy log. The moss is very green. Suspiciously evenly green.")],
            ("river", "signpost") => vec![line("WEST: Boarback Woods. EAST: Hearthvale. Someone has scratched a '?' after both.")],
            ("river", "wheel") if self.has("snapper") => vec![
                line("The wheel turns. Watch it a while: the river doesn't turn the wheel. The wheel turns the river."),
            ],
            ("river", "wheel") => vec![line("The mill wheel, stopped dead. The water lies flat around it. Not a ripple.")],
            ("river", "bridge") if self.has("snapper") => {
                vec![line("The planks are numbered, 1 to 40. Number 38 is newer than the rest.")]
            }
            ("river", "bridge") => vec![line("Old Snapper is sitting on the bridge. He takes up all of it.")],
            ("river", "rowboat") => vec![line("A rowboat with nobody in it and no rope. It sits on the water and doesn't rock, not even when Pip throws a stone in.")],
            ("river", "reeds") => vec![line("Reeds, every one exactly as tall as the next, and not one of them bent.")],
            ("mill", "millstone") if self.has("snapper") => vec![
                line("The stones grind away. There's no grain in the hopper, but flour comes out anyway."),
            ],
            ("mill", "millstone") => vec![line("The millstones sit still. No river, no wheel, no grinding.")],
            ("mill", "marks") => vec![line("Pencil marks up the wall, a 'T' by some. The top one is about your height.")],
            ("mill", "bed") => vec![
                line("A small bed, made up neatly. Nobody has slept in it. You lie down for a moment."),
                line("Health and potions restored."),
                Step::Rest,
            ],
            ("mill", "sacks") => vec![line("Empty flour sacks, folded. Every one is stamped with the same number: 38.")],
            ("mine_road", "signpost") => vec![line("OLD MINE. CLOSED. Under it, in newer paint: OPEN (WITH PERMIT).")],
            ("mine_road", "mine_cart") => vec![line("A cart full of ore. You touch a lump of it. The ore is painted on.")],
            (_, "ore_rock") => vec![line("A boulder with bright veins of ore. You knock on it. It sounds hollow.")],
            ("mine", "notice") => vec![line("A notice on the post: MINE CLOSED. MINERS ACCOUNTED FOR: 1. Signed, 'The Management'.")],
            ("mine", "mine_cart") => vec![line("The cart's wheels are rusted solid. Someone has oiled them anyway. Recently.")],
            ("mine", "scrap") => vec![line("Smooth grey metal, half buried in the rock. A small teal light on it, steady, like an eye that never shuts.")],
            ("mine", "crate") => vec![line("A crate of candles. Every one the same length, and not one of them has ever been lit.")],
            ("mine_deep", "bedroll") => vec![
                line("An old miner's bedroll. The blanket is still warm, and nobody is here. You lie down for a moment."),
                line("Health and potions restored."),
                Step::Rest,
            ],
            ("mine_deep", "dome_wall") if self.has("golem") => vec![
                line("A huge grey door in the rock. Smooth and warm, no handle, no hinges. It hums. It stands open a crack."),
                line("Through the crack: more grey, curving away up into the dark. Like the inside of a bowl. A very big bowl."),
                say("Pip", "Is that... the edge of the world? Does the world have an edge? I thought it just kept going."),
            ],
            ("mine_deep", "dome_wall") => vec![line("Behind the golem, the rock just stops at a huge grey door. The golem won't let you near it.")],
            ("fields", "signpost") => vec![line("WEST: Hearthvale. EAST: Boarback Woods. SOUTH: crops. NORTH: also crops, eventually.")],
            ("wyrmwood", "signpost") => vec![
                line("A board nailed to a post, with a hand pointing back the way you came: TURN BACK. Under it, smaller: WE MEAN IT."),
                line("Under that, smaller still: Sorry."),
                say("Pip", "It points back at the town. Whoever nailed it up was already in here, facing out."),
            ],
            ("wyrmwood", "carved_tree") => vec![
                line("A letter is cut into the bark of the dead tree: a B, deep and square. The bark has grown thick round it."),
                line("It's old. Much older than you. It's at about the height of Dad's shoulder."),
                say("Pip", "Lots of things start with B. Boar. Bess. Bram. ...Bad idea."),
                Step::Set("carved_seen"),
            ],
            ("wyrmwood", "mushroom_ring" | "mushroom_ring_east") => vec![
                line("A ring of violet mushrooms, each one exactly as far from the next. The moss inside it is dry and warm."),
                line("You sit in the ring for a moment. Health and potions restored."),
                say("Pip", "Rings like this are how stories start. And how they end. Mostly with someone sitting down."),
                Step::Rest,
            ],
            ("wyrmwood", "stone_circle") if self.has("warden") => vec![
                line("Six standing stones, evenly spaced. Moss grows on every side of them."),
                say("Pip", "Real old stones only get moss on the north side. Which side is north? Don't say it."),
                say("Pip", "I know. The sun sets in the north. I'm choosing not to think about it."),
            ],
            ("wyrmwood", "stone_circle") => vec![
                line("Six standing stones in a ring, as tall as you, spaced as if by a ruler. They hum, low, like Farmer Dunn's barn."),
                line("Something with a great many spikes stands in the middle of them, and doesn't move."),
            ],
            ("wyrmwood", "tangle") if self.has("ch6_done") => vec![
                line("The wall of thorns has gone grey and fallen to dust. The way on east is open."),
                line("The trail runs on into the dark. Between the trunks, the teal light is much nearer now."),
                say("Pip", "Right. That's the way on. I'd like it noted that it was never my idea."),
            ],
            ("wyrmwood", "tangle") => vec![
                line("The trail ends at a wall of thorns, taller than you, with spikes as long as your hand."),
                line("A cat couldn't get through. Far off, between the trunks, a single teal light goes out, comes back, and goes out again."),
                say("Pip", "That's not a wisp. Wisps are purple. And they don't keep time."),
            ],
            ("irondoor", "iron_door") if self.has("ch7_done") => vec![
                line("The door is shut. Its lights blink once, twice, and settle back into their slow pattern."),
            ],
            ("irondoor", "iron_door") if self.has("door_watched") => vec![say("Pip", "Not now. The bush!")],
            ("irondoor", "iron_door") => vec![
                line("Grey metal, colder than stone, and not a mark on it. No handle. The door hums, low, like the stones, like Farmer Dunn's barn."),
                say("Pip", "Don't touch it. I mean it. I'm trying very hard not to touch it myself."),
                line("Something clunks inside the cliff. The lights go from slow to quick, and the door begins to grind."),
                say("Pip", "Somebody's coming out. The bush. Now."),
                Step::Set("door_watched"),
                Step::Goal,
            ],
            ("irondoor", "hiding_bush") if self.has("ch7_done") => vec![
                line("The bush is still bent where the two of you crouched. Its leaves smell of cold metal."),
            ],
            ("irondoor", "hiding_bush") if !self.has("door_watched") => vec![
                line("A round bush as big as a cart. Two people could crouch behind it. You don't need to yet."),
            ],
            ("irondoor", "hiding_bush") if !self.has("curators_out") => vec![
                // the bush between you and the door, clear of its foot
                Step::Place(HIDE_AT.0, HIDE_AT.1),
                line("You and Pip crouch behind the bush, heads below the top of the leaves. The door grinds open."),
                Step::Set("curators_out"),
                Step::Recast,
                line("Three figures walk out of it. Blue skin, red eyes, a white robe on one, grey armour on the other two. The guards carry rods that glow teal at the tip."),
                say("Pip", "Shh. Stay down, stay quiet, and keep very, very still."),
                Step::Goal,
            ],
            ("irondoor", "hiding_bush") => vec![
                // back behind the bush if you wandered off between the two taps
                Step::Place(HIDE_AT.0, HIDE_AT.1),
                line("You keep your head down and listen."),
                say("Curator", "Report. Iteration thirty-eight is compromised. Proceed with purging."),
                say("Curator Guard", "All of it, Curator? The count was sixty-four this morning."),
                say("Curator", "Two of them have crossed the forest. They got as far as the stones, and the Warden is down. We burn the town and grow it again."),
                say("Curator Guard", "Orders?"),
                say("Curator", "Tonight, by the south road. Burn all of it."),
                say("Pip", "(whispering) That's us. They mean us. They're going to burn Hearthvale because of us."),
                line("They march past the bush, so close the cold comes off their armour. They file away down the trail towards the Wyrmwood. Towards Hearthvale."),
                Step::Set("ch7_done"),
                Step::Recast,
                line("The door grinds shut behind them. Its lights go back to their slow blink, as if nothing had happened."),
                say("Pip", "We have to get home before them. Now. Run."),
                Step::Goal,
            ],
            ("hearthvale", "warning_sign") => vec![
                line("THE WYRMWOOD. DON'T. Underlined twice, in different hands. Under it, newest of all: Really, don't."),
            ],
            (_, "signpost") => vec![line("WEST: Millrun. EAST: the Fields. NORTH: Old Mine. SOUTH: the Wyrmwood (DON'T).")],
            ("fields", "barn") => vec![line("Farmer Dunn's barn. The doors are shut. Inside, something hums. Probably a cow.")],
            ("fields", "hay_bale") => vec![line("A hay bale, rolled so neatly the straw all points the same way.")],
            ("fields", "vet_cottage") => vec![line(
                "A note pinned by the door: 'Specimen B. Ocular count: 4. Within tolerance.' Very neat handwriting.",
            )],
            ("fields", "cow") => vec![
                line("Dunn's herd. Every cow has four eyes, and every one of them is looking at you. All of them. All the time."),
            ],
            (_, "cow") if self.has("tonic") && !self.has("bess_cured") => vec![
                line("You give Bess the tonic. She drinks it all, and stops humming at once."),
                line("She looks at you with all four eyes, one after another, left to right. Then she moos."),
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
                line(if self.named() {
                    "Pip's diary. 'Day 1 of being {name}'s rival. They don't know yet.' Underneath it, 10 gold."
                } else {
                    "Pip's diary. 'Day 1 of having a rival. They don't know yet.' Underneath it, 10 gold."
                }),
                Step::Gold(10),
            ],
            (_, "chest") => vec![line("Empty.")],
            ("inn", "fireplace") => vec![line("A good fire. Mum keeps it going all year round, whatever the weather.")],
            ("hall", "bookshelf") => vec![line("'Ordinary Human Customs, Vol. 1'. Volume 2 is missing.")],
            ("hall", "desk") => vec![line("'Ordinary Human Customs, Vol. 2', open at the page 'Smiling, and When'.")],
            ("smithy", "forge") => vec![line("The coals glow. The smith tends them with whichever hand is free.")],
            ("smithy", "weapon_rack") => vec![line("Two swords and a spear. Every handle is worn smooth in three places.")],
            ("smithy", "anvil") => vec![line("A good anvil. Dented in three places at once.")],
            ("lodge", "cauldron") => vec![line("Soup. It smells of herbs and destiny.")],
            ("lodge", "herb_rack") => vec![line("Herbs for dinner. Elder Wenna has labelled them 'herbs'.")],
            ("cellar", "rat_hole") => vec![line("A rat hole. Somebody in there is looking out at you, like a king from a window.")],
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
            "golem" => vec![
                line("The golem shudders, sinks to its knees and stops. The clanking stops with it."),
                line("Its rust falls off in flakes. Under it: grey metal, a hatch hanging open, cogs and a piston. A machine."),
                line("Its teal eye blinks once and goes dark. You prise a plate off its back. It's warm. This will have to do."),
                say("Pip", "That wasn't a golem. Golems don't have cogs. Or blink."),
                Step::Set("metal"),
                Step::Recast,
                Step::Goal,
            ],
            "pip_duel" => vec![
                Step::Then(|st: &Story| {
                    let mut s = if st.has("duel_lost") {
                        vec![
                            say("Pip", "I win! I WIN! I mean. It was very close. Let's call it a draw."),
                            say("Pip", "It's a draw that I won."),
                        ]
                    } else {
                        vec![
                            say("Pip", "You... won? Fine. FINE. That's one each, if you count the rumps. Which I do."),
                            say("Pip", "Best of three. Next year. Same day. It's always the same day."),
                        ]
                    };
                    s.extend([
                        say("Pip", "Oh! Your mum said to tell you after. Your dad went home early. He wants a word. In private."),
                        say("Pip", "Private means not me. I'll wait outside. I'm very good at waiting outside."),
                        Step::Goal,
                    ]);
                    s
                }),
            ],
            "wisps_edge" => vec![
                say("Pip", "Did you see them go round? Twice round, left, twice round, left. Exactly the same loop, every time."),
            ],
            "wolves_trail" => vec![say("Pip", "Wolves. Real ones don't come in matching pairs. Or leave without a single paw print.")],
            "thorns_hollow" => vec![say("Pip", "A thorn beast. It's mostly bush. I feel better about everything now.")],
            "wolves_bog" => vec![say("Pip", "More of them. The trail's quiet now. Quiet is worse.")],
            "straggler" => vec![
                line("The Curator's rod rolls out of his hand and goes dark. He lies down by the cliff and doesn't get up again."),
                say("Pip", "He's breathing. I'm glad. I didn't think I would be."),
                line("One blue hand lies open on the ground, palm up, beside the post by the door."),
                say("Pip", "The door's got no handle, but that post has a plate on it, the size of a hand. Try his."),
                Step::Goal,
            ],
            "strays" => vec![
                line("The last clone folds up on the concrete, and the tunnel is quiet. It had a face that never got finished."),
                say("Pip", "They're like us. They just came out wrong, and nobody looked after them."),
            ],
            "vats_drones" => vec![
                say("Pip", "They were guarding people who are asleep. They should have been guarding them from the Curators."),
            ],
            "vats_west" => vec![
                line("They go down quietly, side by side, and the wheel on the wall is clear."),
                say("Pip", "One of those was nearly Smith Harl. I'm sorry, Harl."),
            ],
            "vats_east" => vec![
                line("What's left of them slides off under the tanks. The wheel on the wall is clear."),
                say("Pip", "I have some on my boots. I have somebody on my boots."),
            ],
            "thirty_seven" => vec![
                line("One by one the hands let go of each other. It comes apart, slides away down the drain, and is quiet."),
                say("Pip", "It wasn't angry. I think it was lonely."),
                line("Behind you the water in Mum's tank is nearly gone."),
                Step::Goal,
            ],
            "frost_pair" => vec![say("Pip", "They've got one eye each and they're made of snow. I'm going to miss boars.")],
            "frost_pack" => vec![say("Pip", "From now on I'm checking all frost for eyes.")],
            "frost_big" => vec![
                line("The big frost thing cracks down the middle, thinks better of it, and digs itself down into the frost."),
                line("The way to the Spire's door is clear. Mum and Seven come up the trail."),
                Step::Recast,
                Step::Goal,
            ],
            "spire_guards_west" => vec![say("Pip", "They bowed first. I nearly bowed back.")],
            "spire_guards_east" => vec![say("Pip", "I did wipe my feet, though.")],
            "director" => vec![
                line("The Director sits down on the step. The black hood slides back. Under it is a very old Curator, and small."),
                say("The Director", "It said you would say yes. It has never been wrong before."),
                say("Pip", "It's just somebody's grandad. Somebody's grandad in a big coat."),
                Step::Recast,
                Step::Goal,
            ],
            "sentries_west" => vec![say("Pip", "Librarians. We just beat up two librarians.")],
            "sentries_east" => vec![say("Pip", "It said 'shhh' at me. In the middle of a fight!")],
            "vess" => vec![
                line("Captain Vess lowers his rod. He unpins his badge, puts it on the floor, and looks at it for a while."),
                line("\"Thirty-eight,\" he says. \"You keep getting further.\" Then he walks away between the shelves, and he doesn't look back."),
                say("Pip", "He just... left. I think that's the first time he's ever gone anywhere."),
                line("You pick up the badge. Mum and Seven come over to the shelf with the gold light."),
                Step::Recast,
                Step::Goal,
            ],
            "drones_west" => vec![
                line("The drones' lenses go dark one after the other, and they sink to the floor, humming to themselves."),
                say("Pip", "I don't think anyone's ever hit one of those before. It looked surprised."),
            ],
            "drones_east" => vec![
                line("The last drone's lens clouds over and it settles on the glass, a pale ball with a dull red eye."),
                say("Pip", "That's the window side clear. Just don't touch anything that looks like a bell."),
            ],
            "sentry" => vec![
                line("The big drone's lens cracks across, and it sinks onto its side next to the hatch. The red light goes back to teal."),
                say("Pip", "Somebody will come and look. Let's not be here. The hatch, quick."),
                Step::Recast,
                Step::Goal,
            ],
            "warden" => vec![
                line("The Thorn Warden sags, rattles, and crumples into a heap of dry thorns. The moss takes it down."),
                line("The stones stop humming. The wood is very quiet."),
                say("Pip", "Right. Good. We did that. Please never ask me to do it again."),
                say("Pip", "Look. The thorns across the trail have fallen down. That's the way on, isn't it."),
                say("Pip", "It's getting dark. We could go home, rest, and think about it first. We won't, will we."),
                Step::Set("ch6_done"),
                Step::Goal,
            ],
            "slimes_road" => vec![say("Pip", "Slime. On my boots. On both my boots. How is it on both?")],
            "bats_west" => vec![say("Pip", "Bats. Fine. Bats are just mice that made bad choices.")],
            "slimes_east" => vec![say("Pip", "They wobbled in time. Did you see? Slimes shouldn't keep time.")],
            "bats_deep" => vec![say("Pip", "The clanking's louder now. It's coming from the big cave, south.")],
            "snapper" => vec![
                line("Old Snapper backs off the bridge, slides into the water and is gone."),
                line("At that very moment the river starts to flow again, all at once, like a tap turned on."),
                say("Pip", "Did the crab just... switch the river off? Is that a thing crabs do?"),
                Step::Goal,
            ],
            "crabs_bank" | "eels_reeds" | "crabs_shallows" => vec![
                Step::Then(|st: &Story| {
                    let n = st.bank();
                    vec![
                        if n < 3 {
                            Step::Say("Pip", format!("That's {n} of 3 off the bank. Oswin's going to owe us so much flour."))
                        } else {
                            say("Pip", "That's the bank clear. Just the big one on the bridge now.")
                        },
                        Step::Goal,
                    ]
                }),
            ],
            "eels_pond" => vec![say("Pip", "Eels. On land. Lying in a neat row. I'm writing to someone about this.")],
            "boar_chief" => vec![
                line("The Boar Chief lies down on its straw, slowly, like something switching off. It stays there."),
                line("In the straw: a metal tag. \"B-07. RESTOCK: SEASONAL.\""),
                say("Pip", "That's two rumps. We'll call it one each."),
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
                line("Mum's tonics are in a crate here. You drink one and fill your pockets. Full health, 3 potions."),
                Step::Rest,
            ],
            "rat_king" => vec![
                line("The Rat King squeaks once and bolts into its hole. Its crown rolls across the floor. It is a thimble."),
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
    /// Henry 2026-12-16: tapping the open Iron Door answered "They nod politely", the line for a person nobody wrote.
    /// Everyone on a map who is someone has a line of their own (the pictures laid over a map are not someone).
    #[test]
    fn everyone_has_something_to_say() {
        let nods = |steps: Vec<Step>| matches!(steps.as_slice(), [Step::Say(_, t)] if t == "They nod politely.");
        for name in crate::map::MAP_NAMES {
            for p in &crate::map::get(name).people {
                if Story::overlay(&p.name) {
                    continue;
                }
                assert!(!nods(Story::default().talk(&p.name)), "{name}: {} has no line", p.name);
            }
        }
    }

    use super::*;

    /// Until you have told Elder Wenna your name, nothing in the village may use it ("Day 1 of being you's rival").
    #[test]
    fn nobody_uses_a_name_you_have_not_given() {
        let story = Story::default();
        for map in ["hearthvale", "home", "pips_house", "inn", "smithy", "mayors_hall", "wennas_cottage"] {
            let level = crate::map::get(map);
            let people = level.people.iter().filter(|p| story.present(map, &p.name)).map(|p| (&p.name, story.talk(&p.name)));
            let things = level.things.iter().map(|t| (&t.name, story.look(&t.name, map)));
            for (name, steps) in people.chain(things) {
                for step in steps {
                    if let Step::Say(_, text) = step {
                        assert!(!text.contains("{name}"), "{map}: {name} says your name before you do: {text}");
                    }
                }
            }
        }
    }

    /// Where a named person, thing, door, foe or object stands on a map (game coordinates, y up): a person's or
    /// foe's feet, a thing's spot, a door's spot, an object's bottom middle.
    fn spot(map: &str, name: &str) -> Vec2 {
        let m = crate::map::get(map);
        let found = m.people.iter().chain(m.foes.iter()).find(|p| p.name == name).map(|p| Vec2::new(p.x, p.y))
            .or_else(|| m.things.iter().find(|t| t.name == name).map(|t| Vec2::new(t.x, t.y)))
            .or_else(|| m.exits.iter().find(|e| e.door == name).map(|e| Vec2::new(e.x, e.y)))
            .or_else(|| m.objects.iter().find(|o| o.name == name).map(|o| Vec2::new(o.x + o.w / 2.0, o.y)));
        found.unwrap_or_else(|| panic!("{map}: nothing called {name}"))
    }

    #[derive(Debug, Clone, Copy)]
    enum Rel {
        /// within this many pixels
        Near(f32),
        North,
        South,
        East,
        West,
        /// in that quarter of the map (the second name is unused)
        AtNorthEnd,
        AtEastEnd,
    }

    /// Henry 2026-12-15: Mum said the trapdoor was behind the bar; on the map it is across the room. Every place a
    /// line (or goal, or sign) gives for something is checked against the map: (part of the line, the map, the
    /// thing, where it is, relative to what). A new line that says where something is gets a row here.
    const WHERE: &[(&str, &str, &str, Rel, &str)] = &[
        // Hearthvale
        ("Find Dad (the west end of the street)", "burning", "bram_last", Rel::West, "well"),
        ("lodge is south-east, past the teepees", "hearthvale", "elders_lodge", Rel::South, "cottage_blue"),
        ("lodge is south-east, past the teepees", "hearthvale", "elders_lodge", Rel::East, "cottage_blue"),
        ("lodge is south-east, past the teepees", "hearthvale", "elders_lodge", Rel::South, "teepee_blue"),
        ("down past the square, by the teepees", "hearthvale", "elders_lodge", Rel::Near(140.0), "teepee_red"),
        ("the yard west of Bess's paddock", "hearthvale", "training_dummy", Rel::West, "cow"),
        ("Beat the training dummy (west of the paddock)", "hearthvale", "training_dummy", Rel::West, "hay_bale"),
        ("He's by the paddock", "hearthvale", "farmer", Rel::Near(100.0), "cow"),
        ("Ask Farmer Dunn about Bess (by the paddock)", "hearthvale", "farmer", Rel::Near(100.0), "hay_bale"),
        ("Meet Pip at the east end of the street", "hearthvale", "pip_gate", Rel::AtEastEnd, ""),
        ("Nobody goes to the Fields alone", "hearthvale", "guard", Rel::Near(80.0), "east_road"),
        ("The Old Mine is closed. For your safety.", "hearthvale", "guard_north", Rel::Near(80.0), "north"),
        ("Halt. The Old Mine is closed.", "hearthvale", "guard_north", Rel::Near(80.0), "north"),
        ("THE WYRMWOOD. DON'T. Underlined twice", "hearthvale", "warning_sign", Rel::Near(80.0), "south"),
        ("THE WYRMWOOD. DON'T. Charred", "burning", "warning_sign", Rel::Near(80.0), "south"),
        ("Take the mine road north (from the square)", "hearthvale", "north", Rel::North, "well"),
        ("WEST: Millrun. EAST: the Fields. NORTH: Old Mine.", "hearthvale", "west", Rel::West, "signpost"),
        ("WEST: Millrun. EAST: the Fields. NORTH: Old Mine.", "hearthvale", "east_road", Rel::East, "signpost"),
        ("SOUTH: the Wyrmwood (DON'T).", "hearthvale", "south", Rel::South, "signpost"),
        ("Take the south road to the Wyrmwood (past the pond)", "hearthvale", "south", Rel::South, "well"),
        ("WEST: Millrun. EAST: the Fields. NORTH: Old Mine.", "hearthvale", "north", Rel::North, "signpost"),
        // the inn
        ("The trapdoor's across the room, past the fire.", "inn", "cellar_ladder", Rel::East, "fireplace"),
        ("The trapdoor's across the room, past the fire.", "inn", "cellar_ladder", Rel::East, "hilde"),
        // the Fields
        ("East road, past my barn", "fields", "vet_cottage", Rel::East, "barn"),
        ("Find the vet in the Fields (east road)", "fields", "vet", Rel::East, "east_road"),
        ("into the crop field, south of the road", "fields", "scarecrow", Rel::South, "east_road"),
        ("Find Whiskers in the crop field (south of the road)", "fields", "wheat", Rel::South, "east_road"),
        ("WEST: Hearthvale. EAST: Boarback Woods.", "fields", "east_road", Rel::West, "signpost"),
        ("WEST: Hearthvale. EAST: Boarback Woods.", "fields", "woods", Rel::East, "signpost"),
        ("SOUTH: crops.", "fields", "wheat", Rel::South, "signpost"),
        ("Find Rook's camp in Boarback Woods (east of the Fields)", "fields", "woods", Rel::AtEastEnd, ""),
        // Boarback Woods
        ("The Chief's in its den, north-east.", "woods", "boar_chief", Rel::North, "rook"),
        ("The Chief's in its den, north-east.", "woods", "boar_chief", Rel::East, "rook"),
        ("Beat the Boar Chief in its den (north-east)", "woods", "den", Rel::Near(120.0), "boar_chief"),
        ("The path runs on east to the Millrun.", "woods", "river", Rel::AtEastEnd, ""),
        ("Take the letter to the mill (east, past Rook's camp)", "woods", "river", Rel::East, "rook"),
        // the Millrun
        ("WEST: Boarback Woods. EAST: Hearthvale.", "river", "river", Rel::West, "signpost"),
        ("WEST: Boarback Woods. EAST: Hearthvale.", "river", "west", Rel::East, "signpost"),
        ("The road over it runs east, to Hearthvale.", "river", "west", Rel::East, "bridge"),
        ("They're by the reeds, and down by the shallows.", "river", "eels_reeds", Rel::Near(60.0), "reeds"),
        // the mine road, the mine, the deep mine
        ("Talk to the old miner (outside the mine)", "mine_road", "cobb", Rel::Near(100.0), "mine_mouth"),
        ("An old man stands by it, watching it.", "mine_road", "cobb", Rel::Near(100.0), "mine_entrance"),
        ("The north road ends at the Old Mine", "mine_road", "mine_mouth", Rel::North, "north"),
        ("Find Cobb's pick (the mine's west gallery)", "mine", "pick", Rel::West, "mine_mouth"),
        ("Mine's in the west gallery, where I dropped it", "mine", "pick", Rel::West, "mine_cart"),
        ("West gallery for my pick. Mind the bats.", "mine", "bats_west", Rel::West, "mine_mouth"),
        ("The old shaft's at the north end.", "mine", "shaft", Rel::AtNorthEnd, ""),
        ("Climb down the old shaft (the mine's north end)", "mine", "shaft", Rel::North, "mine_mouth"),
        ("An old bedroll lies by the ladder.", "mine_deep", "bedroll", Rel::Near(80.0), "ladder"),
        ("It's coming from the big cave, south.", "mine_deep", "golem", Rel::South, "bats_deep"),
        ("Behind the golem, the rock just stops.", "mine_deep", "dome_wall", Rel::North, "golem"),
        ("Behind the golem, the rock just stops.", "mine_deep", "dome_wall", Rel::Near(90.0), "golem"),
    ];

    #[test]
    fn where_lines_say_things_are_is_where_they_are() {
        let source = include_str!("story.rs");
        for &(said, map, a, rel, b) in WHERE {
            assert!(source.matches(said).count() > 1, "no line says {said:?} any more: update the table");
            let p = spot(map, a);
            let m = crate::map::get(map);
            let ok = match rel {
                Rel::Near(d) => p.distance(spot(map, b)) <= d,
                Rel::North => p.y > spot(map, b).y,
                Rel::South => p.y < spot(map, b).y,
                Rel::East => p.x > spot(map, b).x,
                Rel::West => p.x < spot(map, b).x,
                Rel::AtNorthEnd => p.y > m.height * 0.75,
                Rel::AtEastEnd => p.x > m.width * 0.75,
            };
            assert!(ok, "{said:?}: on {map}, {a} {p} is not {rel:?} {b}");
        }
    }

    /// Henry 2026-12-15: he couldn't go west until he had gone all the way round east. Every door has a partner
    /// door back (same name, on the map it leads to); as the story goes on, every map you could reach stays
    /// reachable, home is always reachable from wherever you are, and once you have seen the Millrun the town's
    /// west road takes you there.
    #[test]
    fn every_road_goes_both_ways_and_stays_open() {
        use crate::map::{MAP_NAMES, get};
        // the burnt town is the town's other face: its doors are the town's doors
        let town = |m: &str| if m == "burning" { "hearthvale".to_string() } else { m.to_string() };
        for m in MAP_NAMES {
            for e in &get(m).exits {
                assert!(
                    get(&e.to).exits.iter().any(|b| b.door == e.door && town(&b.to) == town(m)),
                    "{m}: the door {} to {} has no way back", e.door, e.to
                );
            }
        }
        let mut story = Story::default();
        let mut before = reach(&story, "hearthvale");
        for flags in ALONG {
            story.flags.extend(flags.iter().map(|f| f.to_string()));
            let now = reach(&story, &story.destination("hearthvale"));
            // (the purge takes places out of the game on purpose: `lost`)
            let gone: Vec<_> = before.difference(&now).filter(|m| !story.lost(m)).collect();
            assert!(gone.is_empty(), "after {flags:?}, {gone:?} can't be reached any more");
            for m in &now {
                assert!(reach(&story, m).contains(&story.destination("hearthvale")), "after {flags:?}, no way home from {m}");
            }
            if story.has("river_seen") && !story.purged() {
                assert!(story.road_closed("west").is_none(), "the Millrun seen, the west road is still shut");
            }
            before = now;
        }
    }

    /// What the world looks like for a story: every road open or shut, who stands where, which foes are left,
    /// what moves, where Pip is, what greets you at each door, and the goal line.
    fn world(story: &Story) -> Vec<String> {
        use crate::map::{MAP_NAMES, get};
        let mut w = vec![format!("goal {}", story.goal())];
        for m in MAP_NAMES {
            let map = get(m);
            w.push(format!("{m} reach {:?} pip {} flowing {}", reach(story, m), story.pip_along(m), story.flowing(m)));
            for e in &map.exits {
                w.push(format!("{m} door {} closed {:?} arrive {}", e.door, story.road_closed(&e.door).map(|s| s.len()), story.arrive(m, &e.door).len()));
            }
            for p in &map.people {
                w.push(format!("{m} {} present {}", p.name, story.present(m, &p.name)));
            }
            for f in &map.foes {
                w.push(format!("{m} foe {} beaten {}", f.name, story.has(&f.name)));
            }
            for a in &map.animations {
                w.push(format!("{m} {} moving {}", a.name, story.animated(m, &a.name)));
            }
        }
        w.push(format!("feasting {}", story.feasting()));
        w
    }

    /// A game saved at any point loads back into the same world: every flag that opens a road, moves a wheel,
    /// runs a river or puts someone on a map comes back from the save (Henry 2026-12-15: after a reload he had to
    /// go round by the woods again to reach the Millrun).
    #[test]
    fn a_saved_world_loads_back_the_same() {
        use crate::save::SaveData;
        let mut story = Story {
            name: "Rowan".into(),
            class: Some(Class::Fighter),
            ..default()
        };
        for flags in ALONG {
            story.flags.extend(flags.iter().map(|f| f.to_string()));
            story.xp = crate::battle::rules::FIGHTS.iter().filter(|f| story.has(f)).map(|f| crate::battle::rules::reward(f).1).sum();
            story.map = if story.lost("river") { "burning" } else { "river" }.into();
            // the game keeps the goal line up to date as it goes (and a load works it out again)
            story.objective = story.goal();
            let saved = SaveData { story: story.clone(), ..default() }.to_json();
            let loaded = SaveData::from_json(&saved).expect("a save loads").story;
            assert_eq!(loaded, story, "after {flags:?}, the save didn't come back as it was");
            assert_eq!(world(&loaded), world(&story), "after {flags:?}, the world loads back different");
        }
        // the case Henry hit: the Millrun seen, saved, loaded into a fresh game: the west road is still open,
        // and once Snapper is beaten the wheel still turns and the river still runs
        let mut at = Story::default();
        at.flags.extend(["pip_joined", "ch3_done", "letter", "river_seen"].map(String::from));
        let back = SaveData::from_json(&SaveData { story: at, ..default() }.to_json()).unwrap().story;
        assert!(back.road_closed("west").is_none() && reach(&back, "hearthvale").contains("river"));
        let mut at = back;
        at.flags.insert("snapper".into());
        let back = SaveData::from_json(&SaveData { story: at, ..default() }.to_json()).unwrap().story;
        assert!(back.animated("river", "wheel") && back.animated("mill", "millstone") && back.flowing("river"));
    }

    /// The maps you can walk to from `from` with the roads the story has open.
    fn reach(story: &Story, from: &str) -> std::collections::BTreeSet<String> {
        let mut seen = std::collections::BTreeSet::from([from.to_string()]);
        let mut todo = vec![from.to_string()];
        while let Some(m) = todo.pop() {
            for e in &crate::map::get(&m).exits {
                let to = story.destination(&e.to);
                if story.road_closed(&e.door).is_none() && seen.insert(to.clone()) {
                    todo.push(to);
                }
            }
        }
        seen
    }

    /// How a line that says something moves, flows, turns, glows, burns, blinks or is lit is shown on screen.
    #[derive(Clone, Copy)]
    enum Shown {
        /// a map's animation (`animations`), moving while `Story::animated` says so after the flag, still before
        Turns(&'static str, &'static str, &'static str),
        /// the river's ripples, running while `Story::flowing` says so after the flag, gone before
        Flows(&'static str, &'static str),
        /// drawn that way, standing still (a lit fire, a stopped wheel, cogs that don't turn)
        Drawn(&'static str),
        /// not a thing on the map moving: a gesture, a figure of speech, a fight, a moment in a scene
        Said,
    }

    /// Every line with a word of movement or light in it, and how the screen agrees with it. A new such line
    /// gets a row here; the test fails until it does (Henry 2026-12-15: the story said the wheel turned again,
    /// and it was a picture).
    const MOVES: &[(&str, Shown)] = &[
        ("River's running, wheel's turning.", Shown::Turns("river", "wheel", "snapper")),
        ("The wheel turns. Watch it a while", Shown::Turns("river", "wheel", "snapper")),
        ("The stones grind away.", Shown::Turns("mill", "millstone", "snapper")),
        ("the river starts to flow again", Shown::Flows("river", "snapper")),
        ("The mill wheel, stopped dead.", Shown::Drawn("textures/river/wheel_0.png")),
        ("The millstones sit still. No river, no wheel, no grinding.", Shown::Drawn("textures/river/millstone.png")),
        ("Three days back the river stopped.", Shown::Said),
        ("cogs that don't turn", Shown::Drawn("textures/mine/drone_wreck.png")),
        ("Its teal eye blinks once and goes dark.", Shown::Drawn("textures/mine/drone_wreck.png")),
        ("Golems don't have cogs. Or blink.", Shown::Said),
        ("Especially anything that blinks.", Shown::Said),
        ("not one of them has ever been lit", Shown::Drawn("textures/hearthvale/crate.png")),
        ("Dad's fire. It has been lit", Shown::Drawn("textures/interiors/fireplace.png")),
        ("The coals glow.", Shown::Drawn("textures/interiors/forge.png")),
        ("my feet turn round", Shown::Said),
        ("I've been saving a move.", Shown::Said),
        ("Today it's your turn.", Shown::Said),
        ("Move along", Shown::Said),
        ("He turns it over a few times", Shown::Said),
        ("He turns the plate over and over.", Shown::Said),
        ("It took me two turns.", Shown::Said),
        ("They wobbled in time.", Shown::Said),
        ("mid-flow", Shown::Said),
        ("like a tap turned on", Shown::Said),
        ("where I dropped it, running", Shown::Said),
        ("TURN BACK", Shown::Said),
        ("and doesn't move", Shown::Said),
        ("Did anything out there... blink?", Shown::Said),
        ("goes out, comes back, and goes out again", Shown::Said),
        ("settle back into their slow pattern", Shown::Drawn("textures/irondoor/iron_door.png")),
        ("the door begins to grind", Shown::Drawn("textures/irondoor/iron_door.png")),
        ("The door grinds shut behind them", Shown::Drawn("textures/irondoor/iron_door.png")),
        ("Three figures walk out of it", Shown::Drawn("textures/irondoor/characters/curator_guard_south-east.png")),
        ("You and Pip crouch behind the bush", Shown::Drawn("textures/irondoor/iron_door.png")),
        ("in the middle of a burning town", Shown::Drawn("textures/burning/fire.png")),
        ("get to use my move", Shown::Said),
        ("Consoles glow in the dark", Shown::Drawn("textures/ring/console.png")),
        ("turning its lens slowly from the glass", Shown::Drawn("textures/ring/security_drone.png")),
        ("turning its lens slowly towards you", Shown::Drawn("textures/ring/security_drone.png")),
        ("The teal light along the wall goes red", Shown::Drawn("textures/ring/alarm_light.png")),
        ("warm orange light", Shown::Drawn("textures/ring/hatch_open.png")),
        ("humming to themselves", Shown::Said),
        ("The eyepiece is warm", Shown::Said),
        ("Through it you can see one burnt roof", Shown::Drawn("textures/ring/flash_dome.png")),
        ("The plate beside it says", Shown::Said),
        ("seen this town burn before", Shown::Said),
        ("burn all of it", Shown::Said), ("Burn all of it", Shown::Said), ("going to burn Hearthvale", Shown::Said),
        ("they burn it", Shown::Said), ("burn the town", Shown::Said), ("We burn", Shown::Said),
        ("The light on the plate stops blinking", Shown::Said),
        ("Only the last tank is lit", Shown::Drawn("textures/corridor/flash_3.png")),
        ("They have turned round", Shown::Drawn("textures/vats/failed_clone.png")),
        ("You lean on the wheel", Shown::Drawn("textures/vats/valve_shut.png")),
        ("with clear water running away under it", Shown::Said),
        ("full of small glowing cubes", Shown::Drawn("textures/archive/log_shelf.png")),
        ("the glowing cubes on stands", Shown::Drawn("textures/archive/log_reader.png")),
        ("He doesn't move.", Shown::Said),
        ("change what's written. You", Shown::Said),
        ("The town is burning. A girl", Shown::Said),
        ("doesn't use up your turn", Shown::Said),
    ];

    #[test]
    fn what_lines_say_moves_moves_on_screen() {
        const WORDS: &[&str] = &[
            "turn", "turns", "turning", "turned", "flow", "flows", "flowing", "running", "glow", "glows", "glowing",
            "burn", "burns", "burning", "lit", "blink", "blinks", "blinking", "spin", "spins", "spinning", "flicker",
            "flickers", "grind", "grinds", "grinding", "sway", "sways", "wobble", "wobbled", "move", "moves", "moving",
        ];
        let source = include_str!("story.rs");
        let tests = source.find("mod tests").unwrap();
        for text in source[..tests].split('"').skip(1).step_by(2) {
            let lower = text.to_lowercase();
            let moving = lower.split(|c: char| !c.is_alphabetic()).any(|w| WORDS.contains(&w));
            if !moving || !text.contains(' ') {
                continue;
            }
            let Some((_, shown)) = MOVES.iter().find(|(f, _)| text.contains(f)) else {
                panic!("{text:?} says something moves or shines: add it to MOVES with how the screen shows it");
            };
            let exists = |f: &str| std::path::Path::new("assets").join(f).exists();
            match *shown {
                Shown::Turns(map, what, flag) => {
                    let anim = crate::map::get(map).animations.iter().find(|a| a.name == what);
                    let anim = anim.unwrap_or_else(|| panic!("{text:?}: {map} has no {what} that moves"));
                    assert!(anim.frames.len() > 1 && anim.frames.iter().all(|f| exists(f)), "{text:?}: frames");
                    let mut story = Story::default();
                    assert!(!story.animated(map, what), "{text:?}: {what} moves before {flag}");
                    story.flags.insert(flag.into());
                    assert!(story.animated(map, what), "{text:?}: {what} still after {flag}");
                }
                Shown::Flows(map, flag) => {
                    assert!(crate::map::get(map).stream.is_some(), "{text:?}: {map} has no stream");
                    let mut story = Story::default();
                    assert!(!story.flowing(map), "{text:?}: flows before {flag}");
                    story.flags.insert(flag.into());
                    assert!(story.flowing(map), "{text:?}: still after {flag}");
                }
                Shown::Drawn(sprite) => assert!(exists(sprite), "{text:?}: no {sprite}"),
                Shown::Said => {}
            }
        }
    }

    /// The people a speaker's name stands for on the maps.
    const SPEAKERS: &[(&str, &[&str])] = &[
        ("Bram", &["bram", "bram_feast", "bram_last", "bram_still"]), ("Hilde", &["hilde", "hilde_row", "hilde_arch", "hilde_vess", "hilde_shelf", "hilde_frost", "hilde_spire", "hilde_hall", "hilde_end"]), ("Elder Wenna", &["wenna"]),
        ("Mayor Gorrin", &["gorrin", "gorrin_feast"]), ("Smith Harl", &["smith", "smith_feast"]),
        ("Farmer Dunn", &["farmer", "farmer_feast"]), ("Guard", &["guard", "guard_north"]), ("Vet Hollis", &["vet"]),
        ("Rook", &["rook"]), ("Oswin", &["oswin"]), ("Cobb", &["cobb"]), ("Pip", &["pip", "pip_gate"]),
        ("Curator", &["curator"]), ("Curator Guard", &["guard_1", "guard_2"]), ("Elder Nine", &["elder"]), ("Tally", &["trader"]),
        ("Wick", &["kid"]), ("Seven", &["seven", "seven_door", "seven_vats", "seven_row", "seven_arch", "seven_vess", "seven_shelf", "seven_frost", "seven_spire", "seven_hall", "seven_end"]),
        ("The Director", &["director_waits", "director_sat"]),
        ("Captain Vess", &["vess_waits"]),
    ];

    /// Every line, with the lines decided when reached (`Then`) worked out, and the ones behind each choice.
    fn said(story: &Story, steps: Vec<Step>, out: &mut Vec<(&'static str, String)>) {
        for step in steps {
            match step {
                Step::Say(who, text) => out.push((who, text)),
                Step::Then(f) => said(story, f(story), out),
                Step::Choose(options) => {
                    for (_, steps) in options {
                        said(story, steps, out);
                    }
                }
                _ => {}
            }
        }
    }

    /// Henry 2026-12-15: the feast was talked about while you stood by Mum, and Mum spoke in the training yard. At
    /// every point of the story, on every map, whoever speaks in what happens there (talking to the people there,
    /// looking at things, arriving through each door, winning each fight there) is there: on that map right now,
    /// or Pip walking with you.
    #[test]
    fn whoever_speaks_is_there() {
        use crate::map::{MAP_NAMES, get};
        let mut story = Story { name: "Rowan".into(), class: Some(Class::Rogue), ..default() };
        for flags in ALONG {
            story.flags.extend(flags.iter().map(|f| f.to_string()));
            let open = reach(&story, &story.destination("hearthvale"));
            for m in MAP_NAMES.iter().filter(|m| open.contains(**m)) {
                let map = get(m);
                let here: Vec<&str> =
                    map.people.iter().filter(|p| story.present(m, &p.name)).map(|p| p.name.as_str()).collect();
                let mut lines = vec![];
                for p in &here {
                    said(&story, story.talk(p), &mut lines);
                }
                for t in map.things.iter().filter(|t| story.tappable(&t.name)) {
                    said(&story, story.look(&t.name, m), &mut lines);
                }
                for e in MAP_NAMES.iter().flat_map(|n| get(n).exits.iter()).filter(|e| story.destination(&e.to) == *m) {
                    said(&story, story.arrive(m, &e.door), &mut lines);
                }
                let mut lines: Vec<_> = lines.into_iter().map(|l| (l, here.clone())).collect();
                for f in story.foes(m) {
                    // what is said after a fight is said with it won (the Director, on the step)
                    let mut after = story.clone();
                    after.flags.insert(f.id.into());
                    let there: Vec<&str> =
                        map.people.iter().filter(|p| after.present(m, &p.name)).map(|p| p.name.as_str()).collect();
                    let mut won = vec![];
                    said(&after, after.won(f.id), &mut won);
                    lines.extend(won.into_iter().map(|l| (l, there.clone())));
                }
                for ((who, text), here) in lines {
                    if who.is_empty() || (who == "Pip" && story.pip_along(m)) {
                        continue;
                    }
                    let ids = SPEAKERS.iter().find(|(n, _)| *n == who).map(|(_, ids)| *ids).unwrap_or(&[]);
                    assert!(
                        ids.iter().any(|id| here.contains(id)),
                        "after {flags:?}, on {m}, {who} says {text:?} but isn't there"
                    );
                }
            }
        }
    }

    /// Everyone who speaks is someone who is in the game: a person on a map (or Pip).
    #[test]
    fn everyone_who_speaks_is_someone_on_a_map() {
        let who = [
            ("Bram", "bram"), ("Hilde", "hilde"), ("Elder Wenna", "wenna"), ("Mayor Gorrin", "gorrin"),
            ("Smith Harl", "smith"), ("Farmer Dunn", "farmer"), ("Guard", "guard_north"), ("Vet Hollis", "vet"),
            ("Rook", "rook"), ("Oswin", "oswin"), ("Cobb", "cobb"), ("Pip", "pip"), ("Curator", "curator"),
            ("Curator Guard", "guard_1"),
            ("Elder Nine", "elder"), ("Tally", "trader"), ("Wick", "kid"), ("Seven", "seven"), ("Captain Vess", "vess_waits"), ("The Director", "director_waits"),
        ];
        let source = include_str!("story.rs");
        for part in source.split("say(\"").skip(1).chain(source.split("Step::Say(\"").skip(1)) {
            let speaker = &part[..part.find('"').unwrap()];
            if speaker.is_empty() || speaker.contains('{') {
                continue;
            }
            let (_, id) = who.iter().find(|(n, _)| *n == speaker)
                .unwrap_or_else(|| panic!("{speaker} speaks but has no person: add them to a map and this table"));
            assert!(
                crate::map::MAP_NAMES.iter().any(|m| crate::map::get(m).people.iter().any(|p| p.name == *id)),
                "{speaker} ({id}) stands on no map"
            );
        }
    }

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
        &["letter"],
        &["river_seen", "oswin_met", "crabs_bank"],
        &["eels_reeds", "crabs_shallows"],
        &["snapper", "flour", "loop_seen", "eels_pond"],
        &["ch4_done"],
        &["spit", "harl_mine", "permit", "permit_shown"],
        &["mine_road_seen", "cobb_met", "slimes_road", "mine_seen"],
        &["bats_west", "pick", "slimes_east"],
        &["deep_seen", "bats_deep"],
        &["golem", "metal", "spit_mended"],
        &["feast", "duel_lost"],
        &["pip_duel"],
        &["ch5_done"],
        &["wyrm_seen", "wisps_edge", "wolves_trail"],
        &["thorns_hollow", "wolves_bog"],
        &["warden", "ch6_done"],
        &["door_seen", "door_watched"],
        &["curators_out"],
        &["ch7_done", "smoke_seen"],
        &["purge_seen", "hall_seen"],
        &["bram_gone", "ch8_done"],
        &["return_seen", "straggler_seen"],
        &["straggler"],
        &["door_open"],
        &["corridor_seen"],
        &["flash_1"],
        &["flash_2"],
        &["flash_3"],
        &["ch9_done"],
        &["ring_seen", "drones_west"],
        &["window_seen", "console_1", "console_2", "drones_east"],
        &["console_3", "alarm"],
        &["sentry"],
        &["hatch_open", "ch10_done"],
        &["under_seen"],
        &["elder_met", "trader_met"],
        &["kid_quest"],
        &["strays"],
        &["calf_found", "kid_paid"],
        &["seven_met"],
        &["ch11_done"],
        &["vats_seen", "vats_drones"],
        &["shutter_seen"],
        &["vats_west", "valve_west"],
        &["vats_east", "valve_east"],
        &["row_seen"],
        &["drain_started"],
        &["thirty_seven"],
        &["hilde_free"],
        &["hilde_met"],
        &["ch12_done"],
        &["archive_seen", "sentries_west"],
        &["log_1", "perk_quick"],
        &["log_2", "log_3", "rewrite", "sentries_east"],
        &["vess_met"],
        &["vess"],
        &["dad_log"],
        &["ch13_done"],
        &["surface_seen", "frost_pair"],
        &["cairn", "frost_pack"],
        &["frost_big"],
        &["ch14_done"],
        &["spire_seen", "spire_guards_west", "boots"],
        &["spire_guards_east"],
        &["hall_walked", "director_met"],
        &["director"],
        &["seen_open"],
        &["log_4", "log_5", "seen_free"],
    ];

    fn walk(steps: &[Step], story: &Story) {
        for s in steps {
            match s {
                Step::Say(_, text) => {
                    // the story flows on from one place to the next: the game never speaks of chapters (Henry 2026-12-15)
                    assert!(!text.to_lowercase().contains("chapter"), "a line mentions chapters: {text}");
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
            for who in ["bram_last", "bram_still", "bram", "wenna", "pip", "hilde", "gorrin", "smith", "farmer", "guard", "guard_north", "vet", "whiskers", "sage_1", "rook", "oswin", "cobb", "pick", "drone", "elder", "trader", "kid", "seven", "seven_door", "calf", "calf_home", "seven_vats", "seven_row", "hilde_row", "seven_arch", "hilde_arch", "seven_vess", "hilde_vess", "vess_waits", "seven_shelf", "hilde_shelf", "seven_frost", "hilde_frost", "seven_spire", "hilde_spire",
                "seven_hall", "hilde_hall", "seven_end", "hilde_end", "director_waits", "director_sat"] {
                walk(&story.talk(who), &story);
            }
            for map in crate::map::MAP_NAMES {
                walk(&story.arrive(map, ""), &story);
                walk(&story.arrive(map, "west"), &story);
                for t in &crate::map::get(map).things {
                    walk(&story.look(&t.name, map), &story);
                }
            }
            for road in ["north", "east_road", "west", "woods", "river", "shaft", "south", "grey_door", "ring_door", "under_hatch", "vats_ladder", "row_nine", "archive_lift", "surface_lift", "spire_gate"] {
                walk(&story.road_closed(road).unwrap_or_default(), &story);
            }
            for fight in crate::battle::rules::FIGHTS {
                walk(&story.won(fight), &story);
            }
            walk(&story.pip_gate(), &story);
            assert!(crate::font::width(&story.goal()) < 300.0, "{}", story.goal());
            assert!(!story.goal().to_lowercase().contains("chapter"), "{}", story.goal());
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

    /// At every point of chapters 2 to 5, the goal line names something that can be done now, and doing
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
        for _ in 0..160 {
            let goal = story.objective.clone();
            if goal.starts_with("The end") {
                return;
            }
            let steps = if goal.starts_with("Hurry home") {
                assert!(story.road_closed("south").is_none(), "the south trail is shut");
                story.arrive("burning", "south")
            } else if goal.starts_with("Find Dad") {
                story.talk("bram_last")
            } else if goal.contains("Farmer Dunn") {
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
            } else if (goal.contains("to Mum") && !goal.contains("row nine")) || goal.contains("Ask Mum") {
                story.talk("hilde")
            } else if goal.contains("to the mill") || goal.contains("Tell Oswin") {
                // before Rook: the mill's goal says "past Rook's camp"
                story.talk("oswin")
            } else if goal.contains("Rook's camp") {
                story.talk("rook")
            } else if goal.contains("Hunt boars") {
                let next = ["boars_west", "boars_camp", "boars_hollow", "boars_ridge"].into_iter().find(|f| !story.has(f)).unwrap();
                story.flags.insert(next.into());
                story.won(next)
            } else if goal.contains("Oswin's bank") {
                let next = ["crabs_bank", "eels_reeds", "crabs_shallows"].into_iter().find(|f| !story.has(f)).unwrap();
                story.flags.insert(next.into());
                story.won(next)
            } else if goal.contains("Old Snapper") {
                story.flags.insert("snapper".into());
                story.won("snapper")
            } else if goal.contains("Smith Harl") {
                story.talk("smith")
            } else if goal.contains("Mayor Gorrin") {
                story.talk("gorrin")
            } else if goal.contains("Show the guard") {
                assert!(story.road_closed("north").is_some(), "the guard lets you by unchecked");
                story.talk("guard_north")
            } else if goal.contains("mine road") {
                assert!(story.road_closed("north").is_none(), "the mine road is still closed");
                story.arrive("mine_road", "north")
            } else if goal.contains("old miner") {
                story.talk("cobb")
            } else if goal.contains("Cobb's pick") {
                assert!(story.present("mine", "pick") && story.wanted("pick"), "the pick isn't there to find");
                story.talk("pick")
            } else if goal.contains("old shaft") {
                assert!(story.road_closed("shaft").is_none(), "the shaft is still closed");
                story.arrive("mine_deep", "shaft")
            } else if goal.contains("deep mine") {
                story.flags.insert("golem".into());
                story.won("golem")
            } else if goal.contains("Harvest Feast") {
                story.arrive("inn", "inn")
            } else if goal.contains("training dummy") {
                story.flags.insert("pip_duel".into());
                story.won("pip_duel")
            } else if goal.contains("Dad") && !goal.starts_with("Play Dad's log") {
                story.talk("bram")
            } else if goal.contains("south road") {
                assert!(story.road_closed("south").is_none(), "the south road is still shut");
                story.arrive("wyrmwood", "south")
            } else if goal.contains("east past the stones") {
                assert!(story.road_closed("tangle").is_none(), "the thorns still hold the trail");
                story.arrive("irondoor", "tangle")
            } else if goal.starts_with("Go back to the Iron Door") {
                assert!(story.road_closed("south").is_none() && story.road_closed("tangle").is_none(), "the way back is shut");
                story.arrive("irondoor", "tangle")
            } else if goal.starts_with("Get past the Curator") {
                story.flags.insert("straggler".into());
                story.won("straggler")
            } else if goal.starts_with("Open the grey door") {
                story.look("scanner", "irondoor")
            } else if goal.starts_with("Go through the grey door") {
                assert!(story.road_closed("grey_door").is_none(), "the grey door is shut");
                story.arrive("corridor", "grey_door")
            } else if goal.starts_with("Step on the pale squares") {
                story.look("plate_1", "corridor")
            } else if goal.starts_with("Step on the next square") {
                story.look("plate_2", "corridor")
            } else if goal.starts_with("Step on the last square") {
                story.look("plate_3", "corridor")
            } else if goal.starts_with("Go to the sealed door") {
                story.look("sealed_door", "corridor")
            } else if goal.starts_with("Go through the sealed door") {
                assert!(story.road_closed("ring_door").is_none(), "the sealed door is shut");
                story.arrive("ring", "ring_door")
            } else if goal.starts_with("Look through the window") {
                story.look("window", "ring")
            } else if goal.starts_with("Read the consoles") {
                let next = ["console_1", "console_2", "console_3"].into_iter().find(|f| !story.has(f)).unwrap();
                story.look(next, "ring")
            } else if goal.starts_with("Get past the drone") {
                story.flags.insert("sentry".into());
                story.won("sentry")
            } else if goal.starts_with("Look at the hatch") {
                story.look("hatch", "ring")
            } else if goal.starts_with("Go down the hatch (") {
                assert!(story.road_closed("under_hatch").is_none(), "the hatch is shut");
                story.arrive("undercroft", "under_hatch")
            } else if goal.starts_with("Talk to the elder") {
                story.talk("elder")
            } else if goal.starts_with("Find the Curator in grey") {
                story.talk("seven")
            } else if goal.starts_with("Open the hatch down") {
                story.look("vats_hatch", "undercroft")
            } else if goal.starts_with("Go down the hatch to the Vats") {
                assert!(story.road_closed("vats_ladder").is_none(), "the Vats' hatch is shut");
                story.arrive("vats", "vats_ladder")
            } else if goal.starts_with("Find the shutter") {
                story.look("shutter", "vats")
            } else if goal.contains("coolant valve") {
                let next = if goal.contains("(the east wing)") { "east" } else { "west" };
                story.flags.insert(format!("vats_{next}"));
                story.look(&format!("valve_{next}"), "vats")
            } else if goal.starts_with("Go through to row nine") {
                assert!(story.road_closed("row_nine").is_none(), "the shutter is down");
                story.arrive("row_nine", "row_nine")
            } else if goal.contains("Mum's tank") {
                story.look("vat_hilde", "row_nine")
            } else if goal.starts_with("Get past the Thirty-Seven") {
                story.flags.insert("thirty_seven".into());
                story.won("thirty_seven")
            } else if goal.starts_with("Talk to Mum (row nine)") {
                story.talk("hilde_row")
            } else if goal.starts_with("Look at the lift") {
                story.look("lift", "row_nine")
            } else if goal.starts_with("Take the lift up to the Archive") {
                assert!(story.road_closed("archive_lift").is_none(), "the lift is shut");
                story.arrive("archive", "archive_lift")
            } else if goal.starts_with("Play the logs") {
                let next = ["log_1", "log_2", "log_3"].into_iter().find(|f| !story.has(f)).unwrap();
                story.look(next, "archive")
            } else if goal.starts_with("Talk to Captain Vess") {
                story.talk("vess_waits")
            } else if goal.starts_with("Get past Captain Vess") {
                story.flags.insert("vess".into());
                story.won("vess")
            } else if goal.starts_with("Play Dad's log") {
                story.look("dad_shelf", "archive")
            } else if goal.starts_with("Go up in the lift") {
                assert!(story.road_closed("surface_lift").is_none(), "the lift is shut");
                story.arrive("surface", "surface_lift")
            } else if goal.starts_with("Follow the trail to the Spire") {
                story.flags.insert("frost_big".into());
                story.won("frost_big")
            } else if goal.starts_with("Open the Spire's door") {
                story.look("spire_door", "surface")
            } else if goal.starts_with("Go into the Spire") {
                assert!(story.road_closed("spire_gate").is_none(), "the door is shut");
                story.arrive("spire", "spire_gate")
            } else if goal.starts_with("Talk to the Director") {
                story.flags.insert("hall_walked".into());
                refuse()
            } else if goal.starts_with("Get past the Director") {
                story.flags.insert("director".into());
                story.won("director")
            } else if goal.starts_with("Tell the Director") {
                open_dome()
            } else if goal.starts_with("Open the lift to the surface") {
                story.look("lift_up", "archive")
            } else if goal.contains("grey door") {
                story.look("iron_door", "irondoor")
            } else if goal.contains("Hide in the bush") || goal.contains("Stay down") {
                story.look("hiding_bush", "irondoor")
            } else if goal.contains("Wyrmwood to its end") {
                story.flags.extend(["wisps_edge", "wolves_trail", "thorns_hollow", "wolves_bog", "warden"].map(String::from));
                story.won("warden")
            } else if goal.contains("Boar Chief") {
                story.flags.insert("boar_chief".into());
                story.won("boar_chief")
            } else {
                panic!("nothing to do for the goal {goal:?}");
            };
            apply(&mut story, steps);
            assert!(story.objective != goal || goal.starts_with("Hunt boars") || goal.starts_with("Read the consoles"), "stuck on {goal:?}");
        }
        panic!("the mine's story never ended: {:?}", story.objective);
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
