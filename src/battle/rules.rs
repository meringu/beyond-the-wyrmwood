//! The rules of a fight, kept apart from drawing it so they can be tested: who has what, what each move does,
//! and the beats (one line of what happened, with everyone's health after it) to show.

use crate::story::{Class, Story};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Strike,
    Shock,
    Water,
}

/// What an enemy does on its turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    /// Does nothing (the training dummy wobbles).
    Idle(&'static str),
    Hit(&'static str, i32),
    /// Gets ready: the next move is a big one.
    Charge(&'static str),
    Big(&'static str, i32),
    /// Takes half damage until its next turn.
    Guard(&'static str),
    /// Calls another rat, if there's room.
    Summon(&'static str),
}

#[derive(Clone, Debug)]
pub struct Fighter {
    pub name: String,
    pub sprite: &'static str,
    pub hero: bool,
    pub hp: i32,
    pub max_hp: i32,
    pub atk: i32,
    pub def: i32,
    pub focus: i32,
    pub wet: i32,
    pub exposed: i32,
    pub guard: bool,
    pub stagger: i32,
    pub stagger_max: i32,
    pub weak: Option<Kind>,
    pub pattern: &'static [Move],
    pub step: usize,
    /// Knocked off balance: skips its next move.
    pub staggered: bool,
}

impl Fighter {
    pub fn alive(&self) -> bool {
        self.hp > 0
    }

    pub fn intent(&self) -> Option<Move> {
        (!self.hero && self.alive()).then(|| self.pattern[self.step % self.pattern.len()])
    }
}

pub const MAX_FOCUS: i32 = 5;
pub const POTION_HEAL: i32 = 14;

/// What the hero can do on a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Attack,
    Guard,
    Potion,
    Skill(Skill),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skill {
    Bash,
    Splash,
    Spark,
    Expose,
    Twin,
    Cleave,
}

impl Skill {
    pub fn of(class: Class) -> [Skill; 2] {
        match class {
            Class::Fighter => [Skill::Bash, Skill::Cleave],
            Class::Mage => [Skill::Splash, Skill::Spark],
            Class::Rogue => [Skill::Expose, Skill::Twin],
        }
    }

    pub fn cost(self) -> i32 {
        match self {
            Skill::Splash | Skill::Expose => 1,
            Skill::Bash | Skill::Spark | Skill::Twin | Skill::Cleave => 2,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Skill::Bash => "Bash",
            Skill::Splash => "Splash",
            Skill::Spark => "Spark",
            Skill::Expose => "Expose",
            Skill::Twin => "Twin cut",
            Skill::Cleave => "Cleave",
        }
    }

    /// One line for the help text.
    pub fn help(self) -> &'static str {
        match self {
            Skill::Bash => "Bash: a heavy blow that staggers.",
            Skill::Splash => "Splash: soaks every foe. Wet foes take double from Spark.",
            Skill::Spark => "Spark: lightning. Double damage on a wet foe.",
            Skill::Expose => "Expose: finds a weak spot. The foe takes half again from every hit.",
            Skill::Twin => "Twin cut: two quick strikes.",
            Skill::Cleave => "Cleave: one wide swing that hits every foe.",
        }
    }
}

impl Action {
    pub fn targets(self) -> bool {
        matches!(self, Action::Attack | Action::Skill(_))
    }
}

/// One moment of a fight to show: a line, who it happened to, a number to pop up, everyone's health after.
#[derive(Clone, Debug, PartialEq)]
pub struct Beat {
    pub text: String,
    pub target: Option<usize>,
    pub popup: Option<(i32, bool)>,
    pub hp: Vec<i32>,
    /// Whose move it is (they step forward).
    pub actor: Option<usize>,
    /// How the move looks.
    pub fx: Fx,
}

/// How a beat is animated.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Fx {
    /// Just a line of text.
    #[default]
    None,
    /// The actor runs at the target and strikes (or throws water, or calls down a spark).
    Hit(Kind),
    /// A foe's big move: a heavier blow.
    Big,
    Guard,
    Heal,
    /// Winding up for a big move.
    Charge,
    /// Staggered: loses its move.
    Reel,
    /// A new foe arrives.
    Summon,
    /// The dummy wobbling, a rat sniffing: a little hop on the spot.
    Idle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Going,
    Won,
    Lost,
}

pub struct Fight {
    pub id: String,
    pub class: Class,
    pub fighters: Vec<Fighter>,
    pub potions: i32,
    pub turn: u32,
    pub beats: Vec<Beat>,
    pub tips: bool,
}

fn foe(name: &str, sprite: &'static str, hp: i32, stagger: i32, weak: Option<Kind>, pattern: &'static [Move]) -> Fighter {
    Fighter {
        name: name.to_string(),
        sprite,
        hero: false,
        hp,
        max_hp: hp,
        atk: 0,
        def: 0,
        focus: 0,
        wet: 0,
        exposed: 0,
        guard: false,
        stagger: 0,
        stagger_max: stagger,
        weak,
        pattern,
        step: 0,
        staggered: false,
    }
}

const DUMMY: &[Move] = &[
    Move::Idle("Wobbles"),
    Move::Hit("Swings", 4),
    Move::Charge("Winds up"),
    Move::Big("BIG SWING", 11),
];
const RAT_BITE: &[Move] = &[Move::Hit("Bites", 3), Move::Guard("Scurries"), Move::Hit("Bites", 3)];
const KING: &[Move] = &[
    Move::Hit("Bites", 5),
    Move::Summon("Squeaks for help"),
    Move::Charge("Puffs up its crown"),
    Move::Big("ROYAL CHOMP", 12),
];
pub const RAT_SPRITE: &str = "textures/fields/field_rat.png";
const DUMMY_SPRITE: &str = "textures/hearthvale/training_dummy.png";

fn rat(n: usize) -> Fighter {
    let mut r = foe("Rat", RAT_SPRITE, 9, 4, Some(Kind::Water), RAT_BITE);
    r.step = n; // rats don't all bite at once
    r
}

pub fn hero(story: &Story) -> Fighter {
    Fighter {
        name: if story.name.is_empty() { "You".into() } else { story.name.clone() },
        sprite: "textures/player.png",
        hero: true,
        hp: story.hp.clamp(1, story.max_hp()),
        max_hp: story.max_hp(),
        atk: story.attack(),
        def: story.defence(),
        focus: 2,
        wet: 0,
        exposed: 0,
        guard: false,
        stagger: 0,
        stagger_max: 0,
        weak: None,
        pattern: &[],
        step: 0,
        staggered: false,
    }
}

impl Fight {
    pub fn new(id: &str, story: &Story) -> Self {
        let mut fighters = vec![hero(story)];
        match id {
            "dummy" => fighters.push(foe("Training dummy", DUMMY_SPRITE, 26, 6, None, DUMMY)),
            "rats_1" => fighters.extend([rat(0), rat(1)]),
            "rats_2" => fighters.extend([rat(0), rat(1), rat(2)]),
            "rat_king" => {
                let mut king = foe("Rat King", RAT_SPRITE, 26, 8, Some(Kind::Water), KING);
                king.def = 1;
                fighters.extend([king, rat(1)]);
            }
            _ => fighters.push(rat(0)),
        }
        let mut f = Fight {
            id: id.to_string(),
            class: story.class.unwrap_or(Class::Fighter),
            fighters,
            potions: story.potions,
            turn: 1,
            beats: vec![],
            tips: id == "dummy",
        };
        f.say(None, None, None, f.opening());
        f
    }

    fn opening(&self) -> String {
        match self.id.as_str() {
            "dummy" => "The training dummy squares up. Its next move shows above it.".into(),
            "rat_king" => "The Rat King adjusts its crown. A rat squeaks loyally.".into(),
            _ => "Rats! They look hungry, and slightly offended.".into(),
        }
    }

    pub fn hero(&self) -> &Fighter {
        &self.fighters[0]
    }

    pub fn foes(&self) -> impl Iterator<Item = (usize, &Fighter)> {
        self.fighters.iter().enumerate().filter(|(_, f)| !f.hero && f.alive())
    }

    pub fn outcome(&self) -> Outcome {
        if !self.hero().alive() {
            Outcome::Lost
        } else if self.foes().next().is_none() {
            Outcome::Won
        } else {
            Outcome::Going
        }
    }

    fn say(&mut self, actor: Option<usize>, target: Option<usize>, popup: Option<(i32, bool)>, text: String) {
        let hp = self.fighters.iter().map(|f| f.hp).collect();
        self.beats.push(Beat { text, target, popup, hp, actor, fx: Fx::None });
    }

    /// Set how the beat just said is animated.
    fn fx(&mut self, fx: Fx) {
        if let Some(b) = self.beats.last_mut() {
            b.fx = fx;
        }
    }

    /// Damage the hero would take from a hit of `power` (what an enemy's intent shows).
    pub fn hit_on_hero(&self, power: i32) -> i32 {
        let h = self.hero();
        let d = (power - h.def).max(1);
        if h.guard { (d + 1) / 2 } else { d }
    }

    pub fn can(&self, action: Action) -> bool {
        match action {
            Action::Potion => self.potions > 0 && self.hero().hp < self.hero().max_hp,
            Action::Skill(s) => self.hero().focus >= s.cost(),
            _ => true,
        }
    }

    /// Deal damage to a foe; returns the damage dealt.
    fn strike(&mut self, target: usize, power: i32, kind: Kind, stagger: i32) -> i32 {
        let f = &mut self.fighters[target];
        let mut d = (power - f.def).max(1);
        let mut note = String::new();
        if kind == Kind::Shock && f.wet > 0 {
            d *= 2;
            f.wet = 0;
            note.push_str(" Zap! Double on wet.");
        }
        if f.exposed > 0 {
            d += d / 2;
        }
        if f.guard {
            d = (d + 1) / 2;
            note.push_str(" Guarded.");
        }
        let weak = f.weak == Some(kind);
        f.hp = (f.hp - d).max(0);
        let name = f.name.clone();
        let mut st = stagger + if weak { 2 } else { 0 };
        if kind == Kind::Shock && note.contains("Zap") {
            st += 2;
        }
        let mut text = format!("{name} takes {d}.{note}");
        if weak {
            text.push_str(" A weak spot!");
        }
        let f = &mut self.fighters[target];
        if f.alive() && f.stagger_max > 0 && !f.staggered {
            f.stagger += st;
            if f.stagger >= f.stagger_max {
                f.stagger = 0;
                f.staggered = true;
                text.push_str(&format!(" {name} is staggered!"));
            }
        }
        if !f.alive() {
            text.push_str(&format!(" {name} is beaten!"));
        }
        self.say(Some(0), Some(target), Some((d, false)), text);
        self.fx(Fx::Hit(kind));
        d
    }

    /// The hero acts; then, if the fight goes on, every foe does what it showed.
    pub fn play(&mut self, action: Action, target: usize) {
        self.beats.clear();
        let target = if self.fighters.get(target).is_some_and(|f| !f.hero && f.alive()) {
            target
        } else {
            self.foes().next().map_or(1, |(i, _)| i)
        };
        let me = self.fighters[0].name.clone();
        self.fighters[0].guard = false;
        let atk = self.fighters[0].atk;
        match action {
            Action::Attack => {
                self.fighters[0].focus = (self.fighters[0].focus + 1).min(MAX_FOCUS);
                self.strike(target, atk, Kind::Strike, 1);
            }
            Action::Guard => {
                self.fighters[0].focus = (self.fighters[0].focus + 1).min(MAX_FOCUS);
                self.fighters[0].guard = true;
                self.say(Some(0), Some(0), None, format!("{me} raises a guard. Hits this turn are halved."));
                self.fx(Fx::Guard);
            }
            Action::Potion => {
                self.potions -= 1;
                let h = &mut self.fighters[0];
                let healed = POTION_HEAL.min(h.max_hp - h.hp);
                h.hp += healed;
                self.say(Some(0), Some(0), Some((healed, true)), format!("{me} drinks a potion. {} left.", self.potions));
                self.fx(Fx::Heal);
            }
            Action::Skill(s) => {
                self.fighters[0].focus -= s.cost();
                match s {
                    Skill::Bash => {
                        self.strike(target, atk + 2, Kind::Strike, 3);
                    }
                    Skill::Splash => {
                        // a wave over every foe: the mage's answer to a crowd
                        let all: Vec<usize> = self.foes().map(|(i, _)| i).collect();
                        for &i in &all {
                            self.strike(i, 2, Kind::Water, 1);
                        }
                        let wet: Vec<usize> = all.into_iter().filter(|&i| self.fighters[i].alive()).collect();
                        for &i in &wet {
                            self.fighters[i].wet = 3;
                        }
                        if !wet.is_empty() {
                            let who = if wet.len() == 1 { "It's" } else { "They're" };
                            self.say(Some(0), Some(target), None, format!("{who} soaked. Now Spark!"));
                        }
                    }
                    Skill::Spark => {
                        self.strike(target, atk + 4, Kind::Shock, 1);
                    }
                    Skill::Expose => {
                        self.strike(target, 2, Kind::Strike, 1);
                        if self.fighters[target].alive() {
                            self.fighters[target].exposed = 3;
                            let n = self.fighters[target].name.clone();
                            self.say(Some(0), Some(target), None, format!("{n} is exposed: it takes half again from hits."));
                        }
                    }
                    Skill::Cleave => {
                        let all: Vec<usize> = self.foes().map(|(i, _)| i).collect();
                        for i in all {
                            self.strike(i, atk - 2, Kind::Strike, 1);
                        }
                    }
                    Skill::Twin => {
                        self.strike(target, atk, Kind::Strike, 1);
                        if self.fighters[target].alive() {
                            self.strike(target, atk, Kind::Strike, 1);
                        }
                    }
                }
            }
        }
        if self.outcome() == Outcome::Going {
            self.enemy_turn();
        }
        if self.outcome() == Outcome::Going {
            self.turn += 1;
            if let Some(tip) = self.tip() {
                self.say(None, None, None, tip);
            }
        }
    }

    fn enemy_turn(&mut self) {
        let order: Vec<usize> = self.foes().map(|(i, _)| i).collect();
        for i in order {
            if !self.hero().alive() {
                return;
            }
            let f = &mut self.fighters[i];
            f.guard = false;
            f.wet = (f.wet - 1).max(0);
            f.exposed = (f.exposed - 1).max(0);
            let name = f.name.clone();
            if f.staggered {
                f.staggered = false;
                // a staggered foe loses the move it was showing, and a charged one its big move too
                if matches!(f.intent(), Some(Move::Charge(_))) {
                    f.step += 1;
                }
                f.step += 1;
                self.say(Some(i), Some(i), None, format!("{name} is reeling and loses its move."));
                self.fx(Fx::Reel);
                continue;
            }
            let Some(m) = f.intent() else { continue };
            f.step += 1;
            match m {
                Move::Idle(what) => {
                    self.say(Some(i), None, None, format!("{name}: {what}."));
                    self.fx(Fx::Idle);
                }
                Move::Hit(what, p) | Move::Big(what, p) => {
                    let d = self.hit_on_hero(p);
                    let h = &mut self.fighters[0];
                    h.hp = (h.hp - d).max(0);
                    let guarded = if h.guard { " (guarded)" } else { "" };
                    self.say(Some(i), Some(0), Some((d, false)), format!("{name}: {what}! {d} damage{guarded}."));
                    self.fx(if matches!(m, Move::Big(..)) { Fx::Big } else { Fx::Hit(Kind::Strike) });
                }
                Move::Charge(what) => {
                    self.say(Some(i), None, None, format!("{name} {}...", what.to_lowercase()));
                    self.fx(Fx::Charge);
                }
                Move::Guard(what) => {
                    self.fighters[i].guard = true;
                    self.say(Some(i), Some(i), None, format!("{name} {}. Hits on it are halved.", what.to_lowercase()));
                    self.fx(Fx::Guard);
                }
                Move::Summon(what) => {
                    if self.foes().count() < 2 {
                        let n = self.fighters.len();
                        self.fighters.push(rat(n));
                        self.say(Some(i), Some(n), None, format!("{name} {}. Another rat arrives!", what.to_lowercase()));
                        self.fx(Fx::Summon);
                    } else {
                        self.say(Some(i), None, None, format!("{name} {}. Nobody comes.", what.to_lowercase()));
                        self.fx(Fx::Idle);
                    }
                }
            }
        }
        self.fighters[0].guard = false;
    }

    /// The training dummy teaches as it goes.
    fn tip(&self) -> Option<String> {
        if !self.tips {
            return None;
        }
        let dummy = self.fighters.get(1)?;
        Some(match dummy.intent()? {
            Move::Hit(..) => "Tip: attacks and Guard build Focus (the dots). Skills spend it.".into(),
            Move::Charge(..) => "Tip: it's winding up. Hit it hard to stagger it, or get ready to Guard.".into(),
            Move::Big(..) => "Tip: a big swing is coming! Guard halves it. A full stagger bar cancels it.".into(),
            Move::Idle(..) => "Tip: potions heal. You carry three; rest at home or the inn to refill.".into(),
            _ => return None,
        })
    }

    /// What an enemy's intent says, with the damage it would do.
    pub fn intent_text(&self, i: usize) -> Option<String> {
        let f = &self.fighters[i];
        if f.staggered {
            return Some("Staggered!".into());
        }
        Some(match f.intent()? {
            Move::Idle(w) => w.to_string(),
            Move::Hit(w, p) => format!("{w}: {}", self.hit_on_hero(p)),
            Move::Big(w, p) => format!("{w}: {}", self.hit_on_hero(p)),
            Move::Charge(w) => format!("{w}..."),
            Move::Guard(w) => w.to_string(),
            Move::Summon(w) => w.to_string(),
        })
    }

    /// Whether an intent is a big one (drawn in red).
    pub fn danger(&self, i: usize) -> bool {
        matches!(self.fighters[i].intent(), Some(Move::Big(..))) && !self.fighters[i].staggered
    }

    pub fn reward(&self) -> i32 {
        match self.id.as_str() {
            "dummy" => 5,
            "rats_1" => 8,
            "rats_2" => 12,
            "rat_king" => 20,
            _ => 3,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(class: Class) -> Story {
        let mut s = Story {
            class: Some(class),
            name: "Rowan".into(),
            potions: 3,
            ..Default::default()
        };
        s.hp = s.max_hp();
        s
    }

    #[test]
    fn guarding_halves_the_big_swing() {
        let mut f = Fight::new("dummy", &story(Class::Mage));
        // wobble, swing, wind up: then the big swing is showing
        for _ in 0..3 {
            f.play(Action::Guard, 1);
        }
        assert!(f.danger(1));
        let before = f.hero().hp;
        let unguarded = f.hit_on_hero(11);
        f.play(Action::Guard, 1);
        assert_eq!(before - f.hero().hp, (unguarded + 1) / 2);
    }

    #[test]
    fn a_full_stagger_bar_cancels_the_big_swing() {
        let mut f = Fight::new("dummy", &story(Class::Fighter));
        f.play(Action::Attack, 1); // dummy wobbles; focus 2
        f.play(Action::Skill(Skill::Bash), 1); // stagger 1 + 3 = 4; dummy swings
        f.play(Action::Attack, 1); // 5; dummy winds up
        assert!(f.danger(1) || f.fighters[1].staggered || f.outcome() != Outcome::Going);
        let hp = f.hero().hp;
        f.play(Action::Attack, 1); // 6 = full: staggered, so the big swing never lands
        assert!(f.hero().hp >= hp - 1, "the big swing landed");
    }

    #[test]
    fn spark_on_a_soaked_foe_does_double() {
        let mut f = Fight::new("rats_1", &story(Class::Mage));
        f.play(Action::Skill(Skill::Splash), 1);
        f.fighters[0].focus = 5;
        let hp = f.fighters[2].hp;
        f.fighters[2].wet = 2;
        f.fighters[2].guard = false;
        f.play(Action::Skill(Skill::Spark), 2);
        let expected = (f.hero().atk + 3) * 2;
        assert!(hp - f.fighters[2].hp >= expected.min(hp), "{hp} -> {}", f.fighters[2].hp);
    }

    /// Plays sensibly from a full rest: guard before big moves, drink when low, otherwise the best skill.
    fn sensible(class: Class, id: &str) -> (Outcome, u32, i32, i32) {
        let mut f = Fight::new(id, &story(class));
        while f.outcome() == Outcome::Going && f.turn < 40 {
            let target = f
                .foes()
                .find(|&(i, _)| f.danger(i) || matches!(f.fighters[i].intent(), Some(Move::Charge(_))))
                .or_else(|| f.foes().max_by_key(|(_, x)| x.max_hp))
                .map(|(i, _)| i)
                .unwrap();
            let big = f.foes().any(|(i, _)| f.danger(i));
            let h = f.hero();
            let [a, b] = Skill::of(class);
            let action = if h.hp * 3 < h.max_hp && f.can(Action::Potion) {
                Action::Potion
            } else if big && f.fighters[target].stagger + 3 < f.fighters[target].stagger_max {
                Action::Guard
            } else if f.can(Action::Skill(a))
                && ((a == Skill::Splash && f.fighters[target].wet == 0 && !(f.fighters[target].hp <= 8 && f.foes().count() == 1))
                    || (a == Skill::Expose && f.fighters[target].exposed == 0 && f.fighters[target].hp > 8))
            {
                Action::Skill(a)
            } else if f.can(Action::Skill(b)) && (b != Skill::Cleave || f.foes().count() > 1) {
                Action::Skill(b)
            } else if f.can(Action::Skill(a)) && a == Skill::Bash {
                Action::Skill(a)
            } else {
                Action::Attack
            };
            f.play(action, target);
            if std::env::var("FIGHT_LOG").is_ok() {
                println!("-- {action:?} -> {target}");
                for b in &f.beats {
                    println!("   {} {:?}", b.text, b.hp);
                }
            }
        }
        (f.outcome(), f.turn, f.hero().hp, f.potions)
    }

    #[test]
    fn every_class_can_win_every_fight() {
        for class in Class::ALL {
            for id in ["dummy", "rats_1", "rats_2", "rat_king"] {
                let (out, turns, hp, _) = sensible(class, id);
                assert_eq!(out, Outcome::Won, "{class:?} vs {id} after {turns} turns, hp {hp}");
            }
        }
    }

    #[test]
    fn every_move_is_animated() {
        // every blow, heal and foe's move has a look (src/battle.rs `pose`/`effects`); a new move without one
        // would play as a line of text over two fighters standing still
        for class in Class::ALL {
            for id in ["dummy", "rats_1", "rats_2", "rat_king"] {
                let mut f = Fight::new(id, &story(class));
                let mut actions = vec![Action::Attack, Action::Guard, Action::Potion];
                actions.extend(Skill::of(class).iter().map(|s| Action::Skill(*s)));
                for turn in 0..24 {
                    if f.outcome() != Outcome::Going {
                        break;
                    }
                    f.fighters[0].focus = MAX_FOCUS;
                    f.fighters[0].hp = f.fighters[0].max_hp;
                    let target = f.foes().next().map_or(1, |(i, _)| i);
                    f.play(actions[turn % actions.len()], target);
                    for b in &f.beats {
                        let foes_move = b.actor.is_some_and(|a| a != 0);
                        if b.popup.is_some() || foes_move {
                            assert_ne!(b.fx, Fx::None, "{class:?} vs {id}: {}", b.text);
                        }
                    }
                }
            }
        }
    }

    #[test]
    #[ignore]
    fn balance_report() {
        for class in Class::ALL {
            for id in ["dummy", "rats_1", "rats_2", "rat_king"] {
                let (out, turns, hp, pots) = sensible(class, id);
                println!("{class:?} {id}: {out:?} in {turns} turns, {hp} hp left, {pots} potions left");
            }
        }
    }

    /// The fights are not a walkover: mashing Attack against the Rat King loses, or costs real health.
    #[test]
    fn the_rat_king_punishes_button_mashing() {
        for class in Class::ALL {
            let mut f = Fight::new("rat_king", &story(class));
            while f.outcome() == Outcome::Going {
                let t = f.foes().next().unwrap().0;
                f.play(Action::Attack, t);
            }
            let h = f.hero();
            assert!(f.outcome() == Outcome::Lost || h.hp * 2 < h.max_hp, "{class:?} won easily with {}/{}", h.hp, h.max_hp);
        }
    }
}
