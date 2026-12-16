//! The rules of a fight, kept apart from drawing it so they can be tested: who has what, what each move does,
//! and the beats (one line of what happened, with everyone's health after it) to show.

use crate::story::{Class, Step, Story};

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
    /// A big move that hits every hero.
    All(&'static str, i32),
    /// Takes half damage until its next turn.
    Guard(&'static str),
    /// Calls another of its kind (a rat, a crow), if there's room.
    Summon(&'static str),
    /// Mends itself by this much (the rust golem). Stagger it while it gets ready, and it never happens.
    Repair(&'static str, i32),
}

impl Move {
    /// Hits every hero.
    pub fn hits_all(self) -> bool {
        matches!(self, Move::All(..))
    }
}

#[derive(Clone, Debug)]
pub struct Fighter {
    pub name: String,
    pub sprite: &'static str,
    pub hero: bool,
    /// A hero's class (their skills).
    pub class: Option<Class>,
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
    /// The hero a foe's next move is aimed at.
    pub aim: usize,
    /// A hero's skill upgrades: one from level 4, the other from level 6.
    pub up: Vec<Upgrade>,
}

/// What you learn from the first log in the Archive: one of two, and Pip learns the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perk {
    /// Starts every fight with two more Focus.
    QuickStart,
    /// Every hit does one less.
    ToughSkin,
}

impl Perk {
    pub fn flag(self) -> &'static str {
        match self {
            Perk::QuickStart => "perk_quick",
            Perk::ToughSkin => "perk_tough",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Perk::QuickStart => "Quick Start",
            Perk::ToughSkin => "Tough Skin",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Perk::QuickStart => "You start every fight with 2 more Focus.",
            Perk::ToughSkin => "Every hit on you does 1 less damage.",
        }
    }

    /// The one a hero has: yours by its flag, Pip's the other one.
    fn held(self, story: &Story, pip: bool) -> bool {
        let other = if self == Perk::QuickStart { Perk::ToughSkin } else { Perk::QuickStart };
        story.has(if pip { other.flag() } else { self.flag() })
    }
}

impl Fighter {
    pub fn alive(&self) -> bool {
        self.hp > 0
    }

    /// The upgrade this hero has for a skill, if any.
    pub fn upgrade_for(&self, s: Skill) -> Option<Upgrade> {
        self.up.iter().copied().find(|u| u.skill() == s)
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
    /// Once a fight, and free: a foe loses the move it is showing (learnt from the logs in the Archive).
    Rewrite,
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

/// A skill upgrade, chosen from level 4 (chapter 3): one of two per class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Upgrade {
    HeavyBash,
    WideCleave,
    Flood,
    ChainSpark,
    DeepExpose,
    KeenTwin,
}

impl Upgrade {
    pub const ALL: [Upgrade; 6] =
        [Upgrade::HeavyBash, Upgrade::WideCleave, Upgrade::Flood, Upgrade::ChainSpark, Upgrade::DeepExpose, Upgrade::KeenTwin];

    pub fn of(class: Class) -> [Upgrade; 2] {
        match class {
            Class::Fighter => [Upgrade::HeavyBash, Upgrade::WideCleave],
            Class::Mage => [Upgrade::Flood, Upgrade::ChainSpark],
            Class::Rogue => [Upgrade::DeepExpose, Upgrade::KeenTwin],
        }
    }

    /// The story flag that records the choice.
    pub fn flag(self) -> &'static str {
        match self {
            Upgrade::HeavyBash => "up_heavy_bash",
            Upgrade::WideCleave => "up_wide_cleave",
            Upgrade::Flood => "up_flood",
            Upgrade::ChainSpark => "up_chain_spark",
            Upgrade::DeepExpose => "up_deep_expose",
            Upgrade::KeenTwin => "up_keen_twin",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Upgrade::HeavyBash => "Heavy Bash",
            Upgrade::WideCleave => "Wide Cleave",
            Upgrade::Flood => "Flood",
            Upgrade::ChainSpark => "Chain Spark",
            Upgrade::DeepExpose => "Deep Expose",
            Upgrade::KeenTwin => "Keen Twin",
        }
    }

    /// What it does, in a line.
    pub fn text(self) -> &'static str {
        match self {
            Upgrade::HeavyBash => "Bash hits 3 harder and staggers almost twice as much.",
            Upgrade::WideCleave => "Cleave hits every foe at full strength.",
            Upgrade::Flood => "Splash hits for 4 and soaks for longer.",
            Upgrade::ChainSpark => "Spark also jumps to every other wet foe, for half.",
            Upgrade::DeepExpose => "Expose hits for 4 and lasts longer.",
            Upgrade::KeenTwin => "Twin cut's two strikes each hit 2 harder.",
        }
    }

    /// The skill it improves.
    pub fn skill(self) -> Skill {
        match self {
            Upgrade::HeavyBash => Skill::Bash,
            Upgrade::WideCleave => Skill::Cleave,
            Upgrade::Flood => Skill::Splash,
            Upgrade::ChainSpark => Skill::Spark,
            Upgrade::DeepExpose => Skill::Expose,
            Upgrade::KeenTwin => Skill::Twin,
        }
    }
}

impl Action {
    pub fn targets(self) -> bool {
        matches!(self, Action::Attack | Action::Skill(_) | Action::Rewrite)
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
    /// The heroes come first in `fighters`: you, then Pip.
    pub party: usize,
    pub fighters: Vec<Fighter>,
    pub potions: i32,
    pub turn: u32,
    pub beats: Vec<Beat>,
    pub tips: bool,
    /// The hero choosing a move now.
    pub active: usize,
    /// Which heroes have acted this turn.
    pub acted: Vec<bool>,
    /// You know how to Rewrite a foe's move, and whether you have in this fight.
    pub knows_rewrite: bool,
    pub rewritten: bool,
    /// Which page of the schedule the Director is on (0, 1, 2).
    pub page: usize,
}

fn foe(name: &str, sprite: &'static str, hp: i32, stagger: i32, weak: Option<Kind>, pattern: &'static [Move]) -> Fighter {
    Fighter {
        name: name.to_string(),
        sprite,
        hero: false,
        class: None,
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
        aim: 0,
        up: vec![],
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
const CROW: &[Move] = &[Move::Hit("Pecks", 5), Move::Idle("Caws"), Move::Hit("Pecks", 5), Move::Hit("Dives", 6)];
const FIELD_RAT: &[Move] = &[Move::Hit("Bites", 6), Move::Guard("Scurries"), Move::Hit("Bites", 6)];
const SCARECROW: &[Move] = &[
    Move::Hit("Swipes", 8),
    Move::Summon("Caws for crows"),
    Move::Hit("Swipes", 8),
    Move::Charge("Spins up"),
    Move::All("STRAW STORM", 11),
];
const BOAR: &[Move] = &[Move::Hit("Gores", 7), Move::Charge("Paws the ground"), Move::Big("CHARGE", 12)];
const CHIEF: &[Move] = &[
    Move::Hit("Gores", 9),
    Move::Guard("Digs in its hooves"),
    Move::Hit("Gores", 9),
    Move::Charge("Lowers its tusks"),
    Move::All("STAMPEDE", 12),
];
const CRAB: &[Move] = &[Move::Hit("Pinches", 8), Move::Guard("Hides in its shell"), Move::Hit("Pinches", 8)];
const EEL: &[Move] = &[Move::Hit("Bites", 7), Move::Charge("Coils up"), Move::Big("CONSTRICT", 15)];
const YOUNG_CRAB: &[Move] = &[Move::Hit("Nips", 5), Move::Guard("Hides in its shell")];
const SNAPPER: &[Move] = &[
    Move::Hit("Pinches", 11),
    Move::Summon("Clacks for its brood"),
    Move::Guard("Shuts its shell"),
    Move::Charge("Raises its great claw"),
    Move::Big("CRUSH", 20),
];
const SLIME: &[Move] = &[Move::Hit("Slaps", 8), Move::Charge("Swells up"), Move::All("SPLATTER", 10)];
const BAT: &[Move] = &[Move::Hit("Bites", 8), Move::Guard("Flits up to the roof"), Move::Hit("Swoops", 10)];
const GOLEM: &[Move] = &[
    Move::Hit("Swings its arm", 14),
    Move::Guard("Locks its plates"),
    Move::Charge("Its eye flickers: REPAIR"),
    Move::Repair("SELF-REPAIR", 30),
    Move::Hit("Swings its arm", 14),
    Move::Charge("Vents steam"),
    Move::All("STEAM BLAST", 13),
    Move::Hit("Swings its arm", 14),
    Move::Charge("Winds up its piston"),
    Move::Big("PISTON PUNCH", 26),
];
const PIP_DUEL: &[Move] = &[
    Move::Hit("Jabs", 9),
    Move::Guard("Dances about"),
    Move::Hit("Jabs", 9),
    Move::Charge("Says 'watch this'"),
    Move::Big("SHOW-OFF SPIN", 18),
];
const WISP: &[Move] = &[
    Move::Hit("Zaps", 10),
    Move::Guard("Flickers out of reach"),
    Move::Charge("Glows brighter"),
    Move::All("FLASH", 11),
];
const WOLF: &[Move] = &[
    Move::Hit("Bites", 12),
    Move::Guard("Circles"),
    Move::Charge("Crouches"),
    Move::Big("POUNCE", 18),
];
const THORN_BEAST: &[Move] = &[
    Move::Hit("Gores", 17),
    Move::Charge("Rattles its thorns"),
    Move::All("THORN VOLLEY", 14),
    Move::Hit("Gores", 17),
    Move::Guard("Curls up"),
];
const WARDEN: &[Move] = &[
    Move::Hit("Lashes", 12),
    Move::Guard("Roots itself"),
    Move::Hit("Lashes", 12),
    Move::Charge("Its roots sink into the moss: REGROW"),
    Move::Repair("REGROW", 24),
    Move::Hit("Lashes", 12),
    Move::Charge("Its thorns bristle"),
    Move::All("THORN STORM", 11),
    Move::Hit("Lashes", 12),
    Move::Charge("Rears up"),
    Move::Big("ROOT CRUSH", 22),
];
/// The Curator left to lock up the Iron Door: polite, tired, and armed with a rod that hums before it fires.
const STRAGGLER: &[Move] = &[
    Move::Hit("Strikes with his rod", 13),
    Move::Guard("Sets his feet"),
    Move::Hit("Strikes with his rod", 13),
    Move::Charge("His rod hums: PURGE BOLT"),
    Move::Big("PURGE BOLT", 25),
    Move::Hit("Strikes with his rod", 13),
    Move::Charge("Sweeps the rod round"),
    Move::All("SWEEP", 12),
];
/// A security drone on the Observation Ring's walkway: a lens that pings, a shutter it hides behind, and a bolt that
/// stuns. It is all electronics: water shorts it out.
const DRONE: &[Move] = &[
    Move::Hit("Pings you with a bolt", 11),
    Move::Guard("Shuts its shutter"),
    Move::Charge("Its lens swings to you: STUN BOLT"),
    Move::Big("STUN BOLT", 21),
    Move::Hit("Pings you with a bolt", 11),
];
/// The big drone that drops from the ring's ceiling when a console sounds the alarm, in front of the hatch.
const SENTRY: &[Move] = &[
    Move::Hit("Fires a pulse", 14),
    Move::Guard("Shuts its shutters"),
    Move::Hit("Fires a pulse", 14),
    Move::Charge("Its lens narrows: LOCK-ON"),
    Move::Big("LOCK-ON BEAM", 25),
    Move::Hit("Fires a pulse", 14),
    Move::Charge("Its coils whine"),
    Move::All("SWEEP FIRE", 13),
];
/// A failed clone in the Undercroft's north tunnel: a face that didn't settle, a hand of the wrong shape. It wails
/// after it winds up.
const CLONE: &[Move] = &[
    Move::Hit("Lurches at you", 12),
    Move::Hit("Swipes with a wrong-shaped hand", 12),
    Move::Charge("Its three eyes roll"),
    Move::Big("WAIL", 20),
];
/// A clone blob: a heap of somebody that folds up round what it hits.
const BLOB: &[Move] = &[
    Move::Hit("Slops over you", 10),
    Move::Guard("Folds in on itself"),
    Move::Hit("Slops over you", 10),
];
/// The Thirty-Seven: what was reset and poured away, holding on to each other under row nine's drain. It lets pieces of
/// itself go, then gathers itself up again: stagger it while it reaches, and it never mends.
const MASS: &[Move] = &[
    Move::Hit("Grabs with somebody's hand", 14),
    Move::Summon("Lets one of itself go"),
    Move::Charge("They all breathe in"),
    Move::All("EVERY VOICE", 13),
    Move::Hit("Grabs with somebody's hand", 14),
    Move::Charge("It reaches for itself: GATHER"),
    Move::Repair("GATHER", 26),
    Move::Hit("Grabs with somebody's hand", 14),
    Move::Charge("Every arm goes up"),
    Move::Big("ALL HANDS", 25),
];
const FROST_THING: &[Move] = &[Move::Hit("Nips", 10), Move::Guard("Freezes solid"), Move::Charge("Breathes in"), Move::All("COLD SNAP", 9)];
const FROST_YOUNG: &[Move] = &[Move::Hit("Nips", 8), Move::Idle("Shivers"), Move::Hit("Nips", 9)];
const FROST_BIG: &[Move] = &[
    Move::Hit("Stamps", 16),
    Move::Charge("Breathes in for a long time"),
    Move::All("BLIZZARD", 16),
    Move::Guard("Freezes solid"),
    Move::Charge("Pulls the frost up round itself: REFREEZE"),
    Move::Repair("REFREEZE", 26),
    Move::Hit("Stamps", 16),
    Move::Charge("Rears up"),
    Move::Big("ICE CRUSH", 28),
];
const SPIRE_GUARD: &[Move] = &[Move::Hit("Strikes with his rod", 13), Move::Guard("Sets his feet"), Move::Charge("His rod hums: PURGE BOLT"), Move::Big("PURGE BOLT", 21)];
/// The Director, a page at a time: it reads from the schedule, then writes a new one as it goes, and at the last there
/// is nothing written. It turns the page at two thirds and one third of its health (`Fight::turn_page`).
const DIRECTOR: [&[Move]; 3] = [
    &[
        Move::Hit("Points at you", 15),
        Move::Guard("Folds its hands"),
        Move::Charge("Reads out the next line: CORRECTION"),
        Move::Big("CORRECTION", 27),
    ],
    &[
        Move::Hit("Crosses you out", 16),
        Move::Charge("Goes back a line: UNDO"),
        Move::Repair("UNDO", 24),
        Move::Hit("Crosses you out", 16),
        Move::Charge("Starts a new page"),
        Move::All("REWRITE THE ROOM", 15),
    ],
    &[
        Move::Hit("Strikes out", 17),
        Move::Charge("Raises its voice"),
        Move::All("STAY WHERE YOU ARE", 16),
        Move::Hit("Strikes out", 17),
        Move::Charge("Reaches for you with both hands"),
        Move::Big("STAY", 29),
    ],
];
pub const FROST_SPRITE: &str = "textures/surface/frost_thing.png";
pub const FROST_BIG_SPRITE: &str = "textures/surface/frost_thing_big.png";
pub const DIRECTOR_SPRITE: &str = "textures/spire/director.png";
const EYE_SENTRY: &[Move] = &[Move::Hit("Beams", 12), Move::Charge("Its eye goes wide"), Move::Big("FULL BEAM", 19), Move::Hit("Beams", 12)];
const BIG_SENTRY: &[Move] = &[Move::Hit("Shoves", 14), Move::Guard("Folds its arms"), Move::Hit("Shoves", 14), Move::Charge("Lifts both fists"), Move::Big("SHHH!", 23)];
/// Captain Vess: drill. He guards, he strikes, and every order he calls out is the move that follows it.
const VESS: &[Move] = &[
    Move::Hit("Strikes with his rod", 15),
    Move::Guard("Stands to attention"),
    Move::Charge("Calls an order: ROD UP"),
    Move::Big("ROD DOWN", 27),
    Move::Hit("Strikes with his rod", 15),
    Move::Charge("Calls an order: PURGE"),
    Move::All("PURGE", 16),
];
pub const EYE_SENTRY_SPRITE: &str = "textures/archive/archive_sentry.png";
pub const BIG_SENTRY_SPRITE: &str = "textures/archive/archive_sentry_big.png";
pub const VESS_SPRITE: &str = "textures/archive/vess_unmasked.png";
/// What the Thirty-Seven lets go: one clone, hardly there.
const LOOSE: &[Move] = &[Move::Hit("Clings to you", 8), Move::Idle("Looks for its face")];
pub const MASS_SPRITE: &str = "textures/vats/mass_of_iterations.png";
pub const CLONE_SPRITE: &str = "textures/vats/failed_clone.png";
pub const BLOB_SPRITE: &str = "textures/vats/clone_blob.png";
pub const DRONE_SPRITE: &str = "textures/ring/security_drone.png";
pub const STRAGGLER_SPRITE: &str = "textures/irondoor/curator_foe.png";
pub const WISP_SPRITE: &str = "textures/wyrmwood/wisp.png";
pub const WOLF_SPRITE: &str = "textures/wyrmwood/rot_wolf.png";
pub const THORN_SPRITE: &str = "textures/wyrmwood/thorn_beast.png";
pub const SLIME_SPRITE: &str = "textures/mine/slime.png";
pub const BAT_SPRITE: &str = "textures/mine/bat.png";
pub const GOLEM_SPRITE: &str = "textures/mine/rust_golem.png";
/// Pip as a foe, in the Harvest Tournament: facing the hero, like every foe.
pub const PIP_FOE_SPRITE: &str = "textures/hearthvale/characters/pip_west.png";
pub const CRAB_SPRITE: &str = "textures/river/river_crab.png";
pub const EEL_SPRITE: &str = "textures/river/eel.png";
pub const SNAPPER_SPRITE: &str = "textures/river/old_snapper.png";
pub const BOAR_SPRITE: &str = "textures/woods/boar.png";
pub const CHIEF_SPRITE: &str = "textures/woods/boar_chief.png";
pub const RAT_SPRITE: &str = "textures/fields/field_rat.png";
pub const CROW_SPRITE: &str = "textures/fields/crow.png";
pub const SCARECROW_SPRITE: &str = "textures/fields/scarecrow.png";
const DUMMY_SPRITE: &str = "textures/hearthvale/training_dummy.png";

fn rat(n: usize) -> Fighter {
    let mut r = foe("Rat", RAT_SPRITE, 9, 4, Some(Kind::Water), RAT_BITE);
    r.step = n; // rats don't all bite at once
    r
}

fn field_rat(n: usize) -> Fighter {
    let mut r = foe("Field rat", RAT_SPRITE, 20, 6, Some(Kind::Water), FIELD_RAT);
    r.def = 1;
    r.step = n;
    r
}

fn boar(n: usize) -> Fighter {
    let mut b = foe("Boar", BOAR_SPRITE, 22, 8, None, BOAR);
    b.def = 1;
    b.step = n;
    b
}

/// A river crab: a hard shell (defence 3) it hides in, so hit it hard: small hits barely scratch it.
fn crab(n: usize) -> Fighter {
    let mut c = foe("River crab", CRAB_SPRITE, 26, 7, None, CRAB);
    c.def = 3;
    c.step = n;
    c
}

/// What Old Snapper calls: a crab half grown.
fn young_crab(n: usize) -> Fighter {
    let mut c = foe("Young crab", CRAB_SPRITE, 14, 5, None, YOUNG_CRAB);
    c.def = 2;
    c.step = n;
    c
}

/// An eel: soft, quick to coil and squeeze. Lightning goes right through it.
fn eel(n: usize) -> Fighter {
    let mut e = foe("Eel", EEL_SPRITE, 24, 7, Some(Kind::Shock), EEL);
    e.step = n;
    e
}

/// A cave slime: soft and slow, it swells up and splatters everyone. Lightning sets it fizzing.
fn slime(n: usize) -> Fighter {
    let mut s = foe("Cave slime", SLIME_SPRITE, 40, 7, Some(Kind::Shock), SLIME);
    s.step = n;
    s
}

/// A cave bat: quick, and it flits up out of reach. A splash of water brings it down.
fn bat(n: usize) -> Fighter {
    let mut b = foe("Cave bat", BAT_SPRITE, 28, 6, Some(Kind::Water), BAT);
    b.step = n;
    b
}

/// A wisp of the Wyrmwood: a cold light that zaps, flickers out of reach and flashes. Water douses it.
fn wisp(n: usize) -> Fighter {
    let mut w = foe("Wisp", WISP_SPRITE, 34, 6, Some(Kind::Water), WISP);
    w.step = n;
    w
}

/// A rot wolf: hunts in pairs, circles, crouches, then pounces. Lightning sets it twitching.
fn wolf(n: usize) -> Fighter {
    let mut w = foe("Rot wolf", WOLF_SPRITE, 46, 8, Some(Kind::Shock), WOLF);
    w.step = n;
    w
}

/// A thorn beast: heavy, spiked, and weak to water (it is mostly plant).
fn thorn_beast() -> Fighter {
    let mut t = foe("Thorn beast", THORN_SPRITE, 130, 12, Some(Kind::Water), THORN_BEAST);
    t.def = 2;
    t
}

/// A failed clone: slow, strong, weak to a hard blow.
fn clone(n: usize) -> Fighter {
    let mut c = foe("Failed clone", CLONE_SPRITE, 50, 8, Some(Kind::Strike), CLONE);
    c.def = 1;
    c.step = n;
    c
}

/// Something that lives on the Surface, in the frost. A good knock cracks it.
fn frost_thing(n: usize, hp: i32) -> Fighter {
    let mut d = foe("Frost thing", FROST_SPRITE, hp, 9, Some(Kind::Strike), FROST_THING);
    d.def = 1;
    d.step = n;
    d
}

/// One of the Director's own guards.
fn spire_guard(n: usize) -> Fighter {
    let mut d = foe("Spire guard", "textures/irondoor/characters/curator_guard_south.png", 84, 10, Some(Kind::Shock), SPIRE_GUARD);
    d.def = 2;
    d.step = n;
    d
}

/// An archive sentry: an eye on legs. Water shorts it out.
fn eye_sentry(n: usize) -> Fighter {
    let mut d = foe("Archive sentry", EYE_SENTRY_SPRITE, 62, 8, Some(Kind::Water), EYE_SENTRY);
    d.def = 1;
    d.step = n;
    d
}

/// The big kind: slow, thick, and it folds to a plain heavy blow.
fn big_sentry(n: usize) -> Fighter {
    let mut d = foe("Big sentry", BIG_SENTRY_SPRITE, 96, 10, Some(Kind::Strike), BIG_SENTRY);
    d.def = 2;
    d.step = n;
    d
}

/// One of the Thirty-Seven, let go: weak, and gone in a blow or two.
fn loose_clone(n: usize) -> Fighter {
    let mut c = foe("Loose clone", CLONE_SPRITE, 26, 5, Some(Kind::Strike), LOOSE);
    c.step = n;
    c
}

/// A clone blob: it soaks and folds. Water breaks it up.
fn blob(n: usize) -> Fighter {
    let mut b = foe("Clone blob", BLOB_SPRITE, 56, 8, Some(Kind::Water), BLOB);
    b.step = n;
    b
}

/// A security drone: it patrols in pairs. Water shorts it out.
fn drone(n: usize) -> Fighter {
    let mut d = foe("Security drone", DRONE_SPRITE, 52, 8, Some(Kind::Water), DRONE);
    d.def = 1;
    d.step = n;
    d
}

fn crow(n: usize) -> Fighter {
    let mut c = foe("Crow", CROW_SPRITE, 15, 5, Some(Kind::Shock), CROW);
    c.step = n;
    c
}

/// A hero's fighter: you, or Pip.
pub fn hero(story: &Story, pip: bool) -> Fighter {
    let up = if pip { story.pip_upgrades() } else { story.upgrades() };
    let (name, class, hp, max_hp, atk) = if pip {
        ("Pip".to_string(), story.pip_class(), story.pip_hp, story.pip_max_hp(), story.pip_attack())
    } else {
        let name = if story.name.is_empty() { "You".into() } else { story.name.clone() };
        (name, story.class.unwrap_or(Class::Fighter), story.hp, story.max_hp(), story.attack())
    };
    Fighter {
        name,
        sprite: if pip { "textures/hearthvale/characters/pip_east.png" } else { "textures/hearthvale/characters/hero_east.png" },
        hero: true,
        class: Some(class),
        hp: hp.clamp(1, max_hp),
        max_hp,
        atk,
        def: if class == Class::Fighter { 2 } else { 1 } + Perk::ToughSkin.held(story, pip) as i32,
        focus: 2 + 2 * Perk::QuickStart.held(story, pip) as i32,
        wet: 0,
        exposed: 0,
        guard: false,
        stagger: 0,
        stagger_max: 0,
        weak: None,
        pattern: &[],
        step: 0,
        staggered: false,
        aim: 0,
        up,
    }
}

/// Gold and experience for winning a fight.
pub fn reward(id: &str) -> (i32, i32) {
    match id {
        "dummy" => (5, 5),
        "rats_1" => (8, 8),
        "rats_2" => (12, 10),
        "rat_king" => (20, 20),
        "crows_road" | "rats_meadow" => (6, 15),
        "crows_crops" => (8, 20),
        "pasture" => (8, 18),
        "scarecrow" => (20, 40),
        "boars_west" | "boars_camp" => (8, 25),
        "boars_hollow" | "boars_ridge" => (10, 28),
        "boar_chief" => (30, 60),
        "crabs_bank" | "eels_reeds" => (10, 32),
        "crabs_shallows" => (12, 34),
        "eels_pond" => (12, 34),
        "snapper" => (40, 75),
        "slimes_road" => (10, 28),
        "bats_west" | "slimes_east" => (12, 30),
        "bats_deep" => (14, 32),
        "golem" => (50, 60),
        "pip_duel" => (25, 0),
        "wisps_edge" => (12, 34),
        "wolves_trail" => (14, 40),
        "thorns_hollow" => (16, 44),
        "wolves_bog" => (16, 46),
        "warden" => (60, 90),
        "straggler" => (50, 110),
        "drones_west" | "drones_east" => (18, 60),
        "sentry" => (70, 130),
        "strays" => (40, 120),
        "vats_drones" => (20, 60),
        "vats_west" => (20, 70),
        "vats_east" => (22, 80),
        "thirty_seven" => (80, 150),
        "sentries_west" => (24, 90),
        "sentries_east" => (26, 100),
        "vess" => (90, 180),
        "frost_pair" => (0, 110),
        "frost_pack" => (0, 120),
        "frost_big" => (0, 200),
        "spire_guards_west" => (0, 130),
        "spire_guards_east" => (0, 140),
        "director" => (0, 300),
        _ => (3, 3),
    }
}

/// What the end of a fight did to the story (`finish`).
pub struct Finished {
    /// The lines that follow it: a new level, the story's words on winning, or waking up at home.
    pub steps: Vec<Step>,
    /// The reward, to flash.
    pub note: Option<String>,
    /// Lost: you wake up at home, rested, and the foe is still there.
    pub blackout: bool,
}

/// The end of a fight, won or lost: the flag, the reward, levels, health and potions, and what is said after.
/// The game (`battle.rs`) and the story runner (`crate::runner`) both end fights through this.
pub fn finish(fight: &Fight, story: &mut Story) -> Finished {
    story.potions = fight.potions;
    // the Harvest Tournament is friendly: lose it and the feast goes on (Pip wins, and calls it a draw)
    let friendly = fight.id == "pip_duel" && fight.outcome() == Outcome::Lost;
    if friendly {
        story.flags.insert("duel_lost".into());
    }
    if fight.outcome() == Outcome::Won || friendly {
        // a hero who went down gets up with a little health
        let up = |h: &Fighter| h.hp.max(h.max_hp / 4).max(1);
        story.hp = up(fight.hero());
        if let Some(pip) = fight.fighters.get(1).filter(|f| f.hero) {
            story.pip_hp = up(pip);
        }
        story.flags.insert(fight.id.clone());
        let (gold, xp) = fight.reward();
        let before = story.level();
        story.gold += gold;
        story.xp += xp;
        let mut steps = vec![];
        if story.level() > before {
            let class = story.class.unwrap_or(hero(story, false).class.unwrap());
            story.rest();
            steps.push(Step::Say(
                "",
                format!("Level {}! Health +{}, attack +1. Everyone is fully healed.", story.level(), class.growth()),
            ));
        }
        steps.extend(story.won(&fight.id));
        Finished { steps, note: Some(format!("+{gold} gold  +{xp} XP")), blackout: false }
    } else {
        story.rest();
        let who = if story.purged() {
            Step::Say("Pip", "Up. Up, please. I've got you. Not you as well, not today.".into())
        } else {
            Step::Say("Bram", "Easy now. Your mother found you and carried you home. Rest, then try again.".into())
        };
        Finished {
            steps: vec![Step::Say("", "You black out...".into()), who],
            note: None,
            blackout: true,
        }
    }
}

/// Every fight there is, in the order a player meets them.
pub const FIGHTS: [&str; 48] = [
    "dummy",
    "rats_1",
    "rats_2",
    "rat_king",
    "crows_road",
    "rats_meadow",
    "crows_crops",
    "pasture",
    "scarecrow",
    "boars_west",
    "boars_camp",
    "boars_hollow",
    "boars_ridge",
    "boar_chief",
    "crabs_bank",
    "eels_reeds",
    "crabs_shallows",
    "snapper",
    "eels_pond",
    "slimes_road",
    "bats_west",
    "slimes_east",
    "bats_deep",
    "golem",
    "pip_duel",
    "wisps_edge",
    "wolves_trail",
    "thorns_hollow",
    "wolves_bog",
    "warden",
    "straggler",
    "drones_west",
    "drones_east",
    "sentry",
    "strays",
    "vats_drones",
    "vats_west",
    "vats_east",
    "thirty_seven",
    "sentries_west",
    "sentries_east",
    "vess",
    "frost_pair",
    "frost_pack",
    "frost_big",
    "spire_guards_west",
    "spire_guards_east",
    "director",
];

impl Fight {
    pub fn new(id: &str, story: &Story) -> Self {
        let mut fighters = vec![hero(story, false)];
        // the Harvest Tournament: you against Pip, one on one
        if story.has("pip_joined") && id != "pip_duel" {
            fighters.push(hero(story, true));
        }
        let party = fighters.len();
        match id {
            "dummy" => fighters.push(foe("Training dummy", DUMMY_SPRITE, 26, 6, None, DUMMY)),
            "rats_1" => fighters.extend([rat(0), rat(1)]),
            "rats_2" => fighters.extend([rat(0), rat(1), rat(2)]),
            "rat_king" => {
                let mut king = foe("Rat King", RAT_SPRITE, 26, 8, Some(Kind::Water), KING);
                king.def = 1;
                fighters.extend([king, rat(1)]);
            }
            "crows_road" => fighters.extend([crow(0), crow(2)]),
            "rats_meadow" => fighters.extend([field_rat(0), field_rat(1)]),
            "crows_crops" => fighters.extend([crow(0), crow(1), crow(2)]),
            "pasture" => fighters.extend([field_rat(0), crow(1)]),
            "scarecrow" => {
                let mut boss = foe("Scarecrow", SCARECROW_SPRITE, 64, 12, Some(Kind::Shock), SCARECROW);
                boss.def = 2;
                fighters.push(boss);
            }
            "boars_west" | "boars_camp" => fighters.extend([boar(0), boar(1)]),
            "boars_hollow" | "boars_ridge" => fighters.extend([boar(0), boar(2)]),
            "boar_chief" => {
                let mut boss = foe("Boar Chief", CHIEF_SPRITE, 120, 14, None, CHIEF);
                boss.def = 2;
                fighters.push(boss);
            }
            "crabs_bank" => fighters.extend([crab(0), crab(1)]),
            "eels_reeds" => fighters.extend([eel(0), eel(1)]),
            "crabs_shallows" => fighters.extend([crab(0), eel(1)]),
            "eels_pond" => fighters.extend([eel(0), eel(2)]),
            "snapper" => {
                let mut boss = foe("Old Snapper", SNAPPER_SPRITE, 150, 16, None, SNAPPER);
                boss.def = 3;
                fighters.push(boss);
            }
            "slimes_road" => fighters.extend([slime(0), slime(1)]),
            "bats_west" => fighters.extend([bat(0), bat(1)]),
            "slimes_east" => fighters.extend([slime(0), slime(2)]),
            "bats_deep" => fighters.extend([bat(0), slime(1), bat(2)]),
            "golem" => {
                let mut boss = foe("Rust golem", GOLEM_SPRITE, 230, 18, Some(Kind::Water), GOLEM);
                boss.def = 3;
                fighters.push(boss);
            }
            "wisps_edge" => fighters.extend([wisp(0), wisp(2)]),
            "wolves_trail" => fighters.extend([wolf(0), wolf(2)]),
            "thorns_hollow" => fighters.push(thorn_beast()),
            "wolves_bog" => fighters.extend([wolf(0), wisp(1), wolf(2)]),
            "warden" => {
                let mut boss = foe("Thorn Warden", THORN_SPRITE, 270, 16, Some(Kind::Water), WARDEN);
                boss.def = 3;
                fighters.push(boss);
            }
            "straggler" => {
                let mut boss = foe("Curator", STRAGGLER_SPRITE, 250, 17, Some(Kind::Shock), STRAGGLER);
                boss.def = 3;
                fighters.push(boss);
            }
            "drones_west" | "drones_east" | "vats_drones" => fighters.extend([drone(0), drone(2)]),
            "strays" => fighters.extend([clone(0), blob(1), clone(2)]),
            "vats_west" => fighters.extend([clone(0), clone(2)]),
            "vats_east" => fighters.extend([blob(0), clone(1), blob(2)]),
            "thirty_seven" => {
                let mut boss = foe("The Thirty-Seven", MASS_SPRITE, 310, 18, Some(Kind::Shock), MASS);
                boss.def = 3;
                fighters.push(boss);
            }
            "frost_pair" => fighters.extend([frost_thing(0, 68), frost_thing(2, 68)]),
            "frost_pack" => fighters.extend((0..3).map(|n| {
                let mut d = frost_thing(n, 44);
                d.name = "Young frost thing".into();
                d.pattern = FROST_YOUNG;
                d
            })),
            "frost_big" => {
                let mut boss = foe("Big frost thing", FROST_BIG_SPRITE, 320, 18, Some(Kind::Strike), FROST_BIG);
                boss.def = 3;
                fighters.push(boss);
            }
            "spire_guards_west" => fighters.extend([spire_guard(0), spire_guard(2)]),
            "spire_guards_east" => fighters.extend([spire_guard(1), eye_sentry(0)]),
            "director" => {
                let mut boss = foe("The Director", DIRECTOR_SPRITE, 400, 19, Some(Kind::Shock), DIRECTOR[0]);
                boss.def = 3;
                fighters.push(boss);
            }
            "sentries_west" => fighters.extend([eye_sentry(0), eye_sentry(1)]),
            "sentries_east" => fighters.extend([big_sentry(0), eye_sentry(1)]),
            "vess" => {
                let mut boss = foe("Captain Vess", VESS_SPRITE, 310, 17, Some(Kind::Shock), VESS);
                boss.def = 2;
                fighters.push(boss);
            }
            "sentry" => {
                let mut boss = foe("Sentry drone", DRONE_SPRITE, 250, 18, Some(Kind::Water), SENTRY);
                boss.def = 3;
                fighters.push(boss);
            }
            "pip_duel" => {
                let mut pip = foe("Pip", PIP_FOE_SPRITE, story.pip_max_hp(), 12, None, PIP_DUEL);
                pip.def = 1;
                fighters.push(pip);
            }
            _ => fighters.push(rat(0)),
        }
        let mut f = Fight {
            id: id.to_string(),
            party,
            fighters,
            potions: story.potions,
            turn: 1,
            beats: vec![],
            tips: id == "dummy",
            active: 0,
            acted: vec![false; party],
            knows_rewrite: story.has("rewrite"),
            rewritten: false,
            page: 0,
        };
        f.aim_foes();
        f.say(None, None, None, f.opening());
        f
    }

    fn opening(&self) -> String {
        match self.id.as_str() {
            "dummy" => "The training dummy squares up. Its next move shows above it.".into(),
            "rat_king" => "The Rat King adjusts its crown. A rat squeaks loyally.".into(),
            "scarecrow" => "The scarecrow turns its head. Whiskers hisses from its hat.".into(),
            "crows_road" | "crows_crops" => "Crows! They want your lunch, and possibly your eyes.".into(),
            "rats_meadow" => "Field rats, fat on Farmer Dunn's grain. They don't want to share.".into(),
            "pasture" => "A rat and a crow. They seem to be working together.".into(),
            "boar_chief" => "The Boar Chief rises. Its tusks are capped in steel. Bolted on.".into(),
            id if id.starts_with("boars") => "Boars! Two of them, and both look like rumps on legs.".into(),
            "snapper" => "Old Snapper heaves itself up. The bridge creaks. Its big claw opens, slowly.".into(),
            "crabs_bank" => "River crabs! They click their claws at you, in time with each other.".into(),
            id if id.starts_with("eels") => "Eels! Out of the water and not one bit happy about it.".into(),
            "crabs_shallows" => "A crab and an eel. They seem to have come to an arrangement.".into(),
            "slimes_road" | "slimes_east" => "Cave slimes! They wobble towards you, in step.".into(),
            id if id.starts_with("bats") => "Cave bats! They drop off the roof, squeaking.".into(),
            "golem" => "The rust golem turns. Its one teal eye finds you. CLANK.".into(),
            "wisps_edge" => "Wisps! Cold lights drifting in a loop. They turn, all at once, towards you.".into(),
            "wolves_trail" | "wolves_bog" => "Rot wolves! Grey, patchy, and silent until the very last moment.".into(),
            "thorns_hollow" => "The thorn beast unrolls. Every spike on it points at you.".into(),
            "warden" => "The Thorn Warden rises out of the moss. The stones round it hum, very low.".into(),
            "straggler" => "The Curator raises his rod. \"You are not on the list of persons,\" he says, almost kindly.".into(),
            "drones_west" | "drones_east" => "Security drones! Two lenses swing round together, politely, like a pair of bank clerks.".into(),
            "strays" => "Failed clones! Three faces that never settled, and a heap of somebody beside them. They turn, all together, like a herd.".into(),
            "vats_drones" => "Two drones drift round from behind the tanks. Nobody has told them the shift is over.".into(),
            "vats_west" => "Failed clones! One has Smith Harl's shoulders. It only got two of the arms.".into(),
            "vats_east" => "Clone blobs, and the one who was looking after them. They slide between you and the wall.".into(),
            "thirty_seven" => "The Thirty-Seven pulls itself up out of the drain, hand over hand over hand. Every face on it is looking at you.".into(),
            "frost_pair" => "Two frost things. They're either friendly or hungry. They're hungry.".into(),
            "frost_pack" => "Three young frost things stand up out of the frost. You had thought they were the frost.".into(),
            "frost_big" => "The big frost thing has been asleep in front of the Spire's door. It isn't now.".into(),
            "spire_guards_west" => "Two of the Director's guards. They bow, and then they raise their rods.".into(),
            "spire_guards_east" => "A guard and a sentry. The guard asks you, politely, to wipe your feet.".into(),
            "director" => "The Director opens the schedule and finds your page.".into(),
            "sentries_west" => "Archive sentries! They put down the cubes they were dusting.".into(),
            "sentries_east" => "Two archive sentries. The big one cracks its knuckles. It has had them fitted specially.".into(),
            "vess" => "Captain Vess takes off his face, folds it and puts it in his pocket. Underneath he is blue, and very calm.".into(),
            "sentry" => "The sentry drone is twice the size of the others. Its lens narrows to a slit, and the red light on the ceiling stays red.".into(),
            "pip_duel" => "The Harvest Tournament! Pip bows, very low, and nearly falls over.".into(),
            _ => "Rats! They look hungry, and slightly offended.".into(),
        }
    }

    /// You: the first hero.
    pub fn hero(&self) -> &Fighter {
        &self.fighters[0]
    }

    pub fn heroes(&self) -> impl Iterator<Item = (usize, &Fighter)> {
        self.fighters.iter().enumerate().take(self.party)
    }

    pub fn foes(&self) -> impl Iterator<Item = (usize, &Fighter)> {
        self.fighters.iter().enumerate().filter(|(_, f)| !f.hero && f.alive())
    }

    pub fn outcome(&self) -> Outcome {
        if !self.heroes().any(|(_, h)| h.alive()) {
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

    /// Damage a hero would take from a hit of `power` (what an enemy's intent shows).
    pub fn hit_on(&self, hero: usize, power: i32) -> i32 {
        let h = &self.fighters[hero];
        let d = (power - h.def).max(1);
        if h.guard { (d + 1) / 2 } else { d }
    }

    /// Damage you would take: for the training dummy's tips and the tests.
    pub fn hit_on_hero(&self, power: i32) -> i32 {
        self.hit_on(0, power)
    }

    /// The hero choosing now.
    pub fn actor(&self) -> &Fighter {
        &self.fighters[self.active]
    }

    /// Have another hero, who hasn't acted yet, go now.
    pub fn choose(&mut self, hero: usize) -> bool {
        let ok = hero < self.party && self.fighters[hero].alive() && !self.acted[hero];
        if ok {
            self.active = hero;
        }
        ok
    }

    /// The hero a potion would heal: whoever is hurt most, for their size.
    pub fn most_hurt(&self) -> usize {
        self.heroes()
            .filter(|(_, h)| h.alive())
            .min_by(|a, b| (a.1.hp * b.1.max_hp).cmp(&(b.1.hp * a.1.max_hp)))
            .map_or(0, |(i, _)| i)
    }

    pub fn can(&self, action: Action) -> bool {
        match action {
            Action::Potion => {
                let h = &self.fighters[self.most_hurt()];
                self.potions > 0 && h.hp < h.max_hp
            }
            Action::Skill(s) => self.actor().focus >= s.cost(),
            Action::Rewrite => self.knows_rewrite && !self.rewritten && self.active == 0 && self.foes().any(|(_, f)| !f.staggered),
            _ => true,
        }
    }

    /// Deal damage to a foe from hero `me`; returns the damage dealt.
    fn strike(&mut self, me: usize, target: usize, power: i32, kind: Kind, stagger: i32) -> i32 {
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
        self.say(Some(me), Some(target), Some((d, false)), text);
        self.fx(Fx::Hit(kind));
        d
    }

    /// The hero whose turn it is acts; once every hero has, every foe does what it showed.
    pub fn play(&mut self, action: Action, target: usize) {
        self.beats.clear();
        let target = if self.fighters.get(target).is_some_and(|f| !f.hero && f.alive()) {
            target
        } else {
            self.foes().next().map_or(self.party, |(i, _)| i)
        };
        let me_i = self.active;
        let me = self.fighters[me_i].name.clone();
        let atk = self.fighters[me_i].atk;
        if action == Action::Rewrite {
            // free: the same hero still has a turn to take
            self.rewritten = true;
            let f = &mut self.fighters[target];
            f.staggered = true;
            let text = format!("{me} rewrites it: {} forgets what it was about to do.", f.name);
            self.say(Some(me_i), Some(target), None, text);
            self.fx(Fx::Reel);
            return;
        }
        match action {
            Action::Rewrite => {}
            Action::Attack => {
                self.fighters[me_i].focus = (self.fighters[me_i].focus + 1).min(MAX_FOCUS);
                self.strike(me_i, target, atk, Kind::Strike, 1);
            }
            Action::Guard => {
                self.fighters[me_i].focus = (self.fighters[me_i].focus + 1).min(MAX_FOCUS);
                self.fighters[me_i].guard = true;
                self.say(Some(me_i), Some(me_i), None, format!("{me} raises a guard. Hits this turn are halved."));
                self.fx(Fx::Guard);
            }
            Action::Potion => {
                self.potions -= 1;
                let who = self.most_hurt();
                let h = &mut self.fighters[who];
                let healed = POTION_HEAL.min(h.max_hp - h.hp);
                h.hp += healed;
                let text = if who == me_i {
                    format!("{me} drinks a potion. {} left.", self.potions)
                } else {
                    format!("{me} hands {} a potion. {} left.", h.name, self.potions)
                };
                self.say(Some(who), Some(who), Some((healed, true)), text);
                self.fx(Fx::Heal);
            }
            Action::Skill(s) => {
                self.fighters[me_i].focus -= s.cost();
                let up = self.fighters[me_i].upgrade_for(s);
                match s {
                    Skill::Bash if up.is_some() => {
                        self.strike(me_i, target, atk + 5, Kind::Strike, 5);
                    }
                    Skill::Bash => {
                        self.strike(me_i, target, atk + 2, Kind::Strike, 3);
                    }
                    Skill::Splash => {
                        // a wave over every foe: the mage's answer to a crowd
                        let all: Vec<usize> = self.foes().map(|(i, _)| i).collect();
                        let (hit, soak) = if up.is_some() { (4, 5) } else { (2, 3) };
                        for &i in &all {
                            self.strike(me_i, i, hit, Kind::Water, 1);
                        }
                        let wet: Vec<usize> = all.into_iter().filter(|&i| self.fighters[i].alive()).collect();
                        for &i in &wet {
                            self.fighters[i].wet = soak;
                        }
                        if !wet.is_empty() {
                            let who = if wet.len() == 1 { "It's" } else { "They're" };
                            self.say(Some(me_i), Some(target), None, format!("{who} soaked. Now Spark!"));
                        }
                    }
                    Skill::Spark => {
                        // the others wet before the bolt lands jump with it
                        let others: Vec<usize> =
                            self.foes().filter(|&(i, f)| i != target && f.wet > 0).map(|(i, _)| i).collect();
                        self.strike(me_i, target, atk + 4, Kind::Shock, 1);
                        if up.is_some() {
                            for i in others {
                                self.strike(me_i, i, (atk + 4) / 2, Kind::Shock, 1);
                            }
                        }
                    }
                    Skill::Expose => {
                        let (hit, turns) = if up.is_some() { (4, 5) } else { (2, 3) };
                        self.strike(me_i, target, hit, Kind::Strike, 1);
                        if self.fighters[target].alive() {
                            self.fighters[target].exposed = turns;
                            let n = self.fighters[target].name.clone();
                            self.say(Some(me_i), Some(target), None, format!("{n} is exposed: it takes half again from hits."));
                        }
                    }
                    Skill::Cleave => {
                        let all: Vec<usize> = self.foes().map(|(i, _)| i).collect();
                        let hit = if up.is_some() { atk } else { atk - 2 };
                        for i in all {
                            self.strike(me_i, i, hit, Kind::Strike, 1);
                        }
                    }
                    Skill::Twin => {
                        let hit = if up.is_some() { atk + 2 } else { atk };
                        self.strike(me_i, target, hit, Kind::Strike, 1);
                        if self.fighters[target].alive() {
                            self.strike(me_i, target, hit, Kind::Strike, 1);
                        }
                    }
                }
            }
        }
        self.acted[me_i] = true;
        if self.outcome() != Outcome::Going {
            return;
        }
        self.turn_page();
        if let Some(next) = (0..self.party).find(|&i| !self.acted[i] && self.fighters[i].alive()) {
            self.active = next;
            return;
        }
        self.enemy_turn();
        if self.outcome() == Outcome::Going {
            self.turn += 1;
            self.acted = vec![false; self.party];
            self.active = (0..self.party).find(|&i| self.fighters[i].alive()).unwrap_or(0);
            self.aim_foes();
            if let Some(tip) = self.tip() {
                self.say(None, None, None, tip);
            }
        }
    }

    /// The Director turns to its next page at two thirds and one third of its health: a new set of moves from the top.
    fn turn_page(&mut self) {
        let Some(i) = self.foes().find(|(_, f)| f.sprite == DIRECTOR_SPRITE).map(|(i, _)| i) else { return };
        let f = &mut self.fighters[i];
        let page = if f.hp * 3 <= f.max_hp { 2 } else if f.hp * 3 <= f.max_hp * 2 { 1 } else { 0 };
        if page <= self.page {
            return;
        }
        self.page = page;
        f.pattern = DIRECTOR[page];
        f.step = 0;
        f.guard = false;
        self.say(Some(i), Some(i), None, match page {
            1 => "\"That isn't what I wrote,\" says the Director. It turns the page and starts to write as it goes.".into(),
            _ => "The Director turns the page. The next one is blank. It lets the schedule drop.".to_string(),
        });
        self.fx(Fx::Charge);
    }

    /// Each foe picks the hero its next move is aimed at: in turn, so both heroes have something to answer.
    fn aim_foes(&mut self) {
        let alive: Vec<usize> = self.heroes().filter(|(_, h)| h.alive()).map(|(i, _)| i).collect();
        if alive.is_empty() {
            return;
        }
        let turn = self.turn as usize;
        let foes: Vec<usize> = self.foes().map(|(i, _)| i).collect();
        for (k, i) in foes.into_iter().enumerate() {
            self.fighters[i].aim = alive[(k + turn) % alive.len()];
        }
    }

    /// The hero a foe will hit: the one it aims at, or another if that one is down.
    fn victim(&self, foe: usize) -> Option<usize> {
        let aim = self.fighters[foe].aim;
        if aim < self.party && self.fighters[aim].alive() {
            return Some(aim);
        }
        self.heroes().find(|(_, h)| h.alive()).map(|(i, _)| i)
    }

    /// One foe's blow on one hero.
    fn hit(&mut self, foe: usize, hero: usize, what: &str, power: i32, big: bool) {
        let d = self.hit_on(hero, power);
        let name = self.fighters[foe].name.clone();
        let h = &mut self.fighters[hero];
        h.hp = (h.hp - d).max(0);
        let guarded = if h.guard { " (guarded)" } else { "" };
        let who = if self.party > 1 { format!(" {}", h.name) } else { String::new() };
        let down = if h.alive() { String::new() } else { format!(" {} is down!", h.name) };
        self.say(Some(foe), Some(hero), Some((d, false)), format!("{name}: {what}{who}! {d} damage{guarded}.{down}"));
        self.fx(if big { Fx::Big } else { Fx::Hit(Kind::Strike) });
    }

    fn enemy_turn(&mut self) {
        let order: Vec<usize> = self.foes().map(|(i, _)| i).collect();
        for i in order {
            if self.outcome() != Outcome::Going {
                return;
            }
            if !self.fighters[i].alive() {
                continue;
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
                    if let Some(h) = self.victim(i) {
                        self.hit(i, h, what, p, matches!(m, Move::Big(..)));
                    }
                }
                Move::All(what, p) => {
                    let all: Vec<usize> = self.heroes().filter(|(_, h)| h.alive()).map(|(k, _)| k).collect();
                    for h in all {
                        self.hit(i, h, what, p, true);
                    }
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
                Move::Repair(what, p) => {
                    let f = &mut self.fighters[i];
                    let healed = p.min(f.max_hp - f.hp);
                    f.hp += healed;
                    self.say(Some(i), Some(i), Some((healed, true)), format!("{name}: {what}! It mends {healed}."));
                    self.fx(Fx::Heal);
                }
                Move::Summon(what) => {
                    // a boss calls one helper at a time, two at most standing with it (a boar is a lot of helper: one)
                    let most = if matches!(self.fighters[i].name.as_str(), "Scarecrow" | "Old Snapper" | "The Thirty-Seven") { 1 } else { 2 };
                    if self.foes().count() <= most {
                        let (kind, helper) = match self.fighters[i].name.as_str() {
                            "Scarecrow" => ("crow", crow(self.turn as usize)),
                            "Old Snapper" => ("young crab", young_crab(self.turn as usize)),
                            "The Thirty-Seven" => ("loose clone", loose_clone(self.turn as usize)),
                            _ => ("rat", rat(1)),
                        };
                        // the newcomer takes a beaten foe's place, so nobody stands where someone else does
                        // (one beaten earlier this round still blinks out in its place, so not that one)
                        let beats = &self.beats;
                        let free = |(k, f): &(usize, &Fighter)| {
                            !f.hero && !f.alive() && beats.iter().all(|bt| bt.hp.get(*k).is_none_or(|&hp| hp <= 0))
                        };
                        let n = match self.fighters.iter().enumerate().find(free).map(|(k, _)| k) {
                            Some(slot) => {
                                self.fighters[slot] = helper;
                                slot
                            }
                            None => {
                                self.fighters.push(helper);
                                self.fighters.len() - 1
                            }
                        };
                        self.fighters[n].aim = self.victim(i).unwrap_or(0);
                        self.say(Some(i), Some(n), None, format!("{name} {}. Another {kind} arrives!", what.to_lowercase()));
                        self.fx(Fx::Summon);
                    } else {
                        self.say(Some(i), None, None, format!("{name} {}. Nobody comes.", what.to_lowercase()));
                        self.fx(Fx::Idle);
                    }
                }
            }
        }
        for h in 0..self.party {
            self.fighters[h].guard = false;
        }
    }

    /// The training dummy teaches as it goes.
    fn tip(&self) -> Option<String> {
        if !self.tips {
            return None;
        }
        let dummy = self.fighters.get(self.party)?;
        Some(match dummy.intent()? {
            Move::Hit(..) => "Tip: attacks and Guard build Focus (the dots). Skills spend it.".into(),
            Move::Charge(..) => "Tip: it's winding up. Hit it hard to stagger it, or get ready to Guard.".into(),
            Move::Big(..) => "Tip: a big swing is coming! Guard halves it. A full stagger bar cancels it.".into(),
            Move::Idle(..) => "Tip: potions heal. You carry three; rest at home or the inn to refill.".into(),
            _ => return None,
        })
    }

    /// What an enemy's intent says, with who it's aimed at (when there's a choice) and the damage it would do.
    pub fn intent_text(&self, i: usize) -> Option<String> {
        let f = &self.fighters[i];
        if f.staggered {
            return Some("Staggered!".into());
        }
        let at = |p: i32| match self.victim(i) {
            Some(h) if self.party > 1 => format!(" {}: {}", self.fighters[h].name, self.hit_on(h, p)),
            Some(h) => format!(": {}", self.hit_on(h, p)),
            None => String::new(),
        };
        Some(match f.intent()? {
            Move::Idle(w) => w.to_string(),
            Move::Hit(w, p) | Move::Big(w, p) => format!("{w}{}", at(p)),
            Move::All(w, p) => {
                let worst = self.heroes().filter(|(_, h)| h.alive()).map(|(k, _)| self.hit_on(k, p)).max().unwrap_or(0);
                if self.party > 1 { format!("{w}: {worst} to all") } else { format!("{w}: {worst}") }
            }
            Move::Charge(w) => format!("{w}..."),
            Move::Guard(w) => w.to_string(),
            Move::Summon(w) => w.to_string(),
            Move::Repair(w, p) => format!("{w}: +{p}"),
        })
    }

    /// Whether an intent is a big one (drawn in red).
    pub fn danger(&self, i: usize) -> bool {
        matches!(self.fighters[i].intent(), Some(Move::Big(..) | Move::All(..))) && !self.fighters[i].staggered
    }

    /// Whether a big move is coming at this hero.
    pub fn danger_to(&self, hero: usize) -> bool {
        self.foes()
            .any(|(i, f)| self.danger(i) && (f.intent().is_some_and(Move::hits_all) || self.victim(i) == Some(hero)))
    }

    pub fn reward(&self) -> (i32, i32) {
        reward(&self.id)
    }
}

/// How a sensible player picks a move (the balance tests and the story runner, `crate::runner`, play this way).
#[cfg(test)]
impl Fight {
    /// Guard before a big move, drink when someone is low, otherwise the best skill: soak then shock as a Mage
    /// (`soaked` carries that from one move to the next), expose then strike as a Rogue. The move and its target.
    pub fn sensible(&self, soaked: &mut bool) -> (Action, usize) {
        let f = self;
        let target = f
            .foes()
            .find(|&(i, _)| f.danger(i) || matches!(f.fighters[i].intent(), Some(Move::Charge(_))))
            .or_else(|| f.foes().max_by_key(|(_, x)| x.max_hp))
            .map(|(i, _)| i)
            .unwrap();
        let me = f.active;
        let big = f.danger_to(me);
        let h = f.actor();
        let hurt = &f.fighters[f.most_hurt()];
        let [a, b] = Skill::of(h.class.unwrap());
        let action = if hurt.hp * 3 < hurt.max_hp && f.can(Action::Potion) {
            Action::Potion
        } else if big && f.fighters[target].stagger + 3 < f.fighters[target].stagger_max {
            Action::Guard
        } else if f.can(Action::Skill(a))
            && ((a == Skill::Splash && !*soaked && f.fighters[target].wet == 0 && !(f.fighters[target].hp <= 8 && f.foes().count() == 1))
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
        if a == Skill::Splash {
            *soaked = action == Action::Skill(Skill::Splash);
        }
        (action, target)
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

    /// The story as it stands when a fight is met: Pip along from chapter 2, and the XP a player has by then.
    fn story_for(class: Class, id: &str) -> Story {
        let mut s = story(class);
        let at = FIGHTS.iter().position(|f| *f == id).unwrap();
        s.xp = FIGHTS[..at].iter().map(|f| reward(f).1).sum();
        if at >= 4 {
            s.flags.insert("pip_joined".into());
        }
        // the first upgrade of the class from level 4, both from level 6
        let ups = crate::battle::rules::Upgrade::of(class);
        if s.level() >= 4 {
            s.flags.insert(ups[0].flag().into());
        }
        if s.level() >= 6 {
            s.flags.insert(ups[1].flag().into());
        }
        s.hp = s.max_hp();
        s.pip_hp = s.pip_max_hp();
        s
    }

    /// Rewrite is free, once a fight, only yours, and takes the move a foe was showing (a wind-up's blow with it).
    #[test]
    fn a_rewrite_takes_a_foes_move() {
        let mut s = story_for(Class::Mage, "vess");
        assert!(!Fight::new("vess", &s).can(Action::Rewrite), "not learnt yet");
        s.flags.insert("rewrite".into());
        let mut f = Fight::new("vess", &s);
        let vess = f.party;
        f.fighters[vess].step = 2; // ROD UP, and ROD DOWN after it
        assert!(f.can(Action::Rewrite));
        f.play(Action::Rewrite, vess);
        assert!(f.active == 0 && !f.acted[0] && f.beats.len() == 1, "it cost a turn");
        assert!(!f.can(Action::Rewrite), "twice in a fight");
        let hp: i32 = f.heroes().map(|(_, h)| h.hp).sum();
        f.play(Action::Guard, vess);
        assert!(!f.can(Action::Rewrite));
        f.play(Action::Guard, vess);
        assert_eq!(f.heroes().map(|(_, h)| h.hp).sum::<i32>(), hp, "the move still came");
        assert_eq!(f.fighters[vess].step, 4, "the wind-up's blow still comes");
    }

    /// The Director fights in three pages, each with its own moves, and says so when it turns one.
    #[test]
    fn the_director_turns_its_pages() {
        let mut f = Fight::new("director", &story_for(Class::Fighter, "director"));
        let d = f.party;
        let max = f.fighters[d].max_hp;
        for (hp, page) in [(max, 0), (max * 2 / 3, 1), (max / 3, 2)] {
            f.fighters[d].hp = hp;
            f.fighters[d].step = 2;
            f.beats.clear();
            f.turn_page();
            assert_eq!(f.page, page);
            assert_eq!(f.fighters[d].pattern, DIRECTOR[page]);
            assert_eq!((f.fighters[d].step, f.beats.len()), if page == 0 { (2, 0) } else { (0, 1) });
        }
        f.fighters[d].hp = max; // mended back up: it doesn't turn back
        f.turn_page();
        assert_eq!(f.page, 2);
    }

    /// The first log teaches you one of two things, and Pip the other.
    #[test]
    fn a_perk_each() {
        let mut s = story_for(Class::Mage, "vess");
        let (you, pip) = (hero(&s, false), hero(&s, true));
        s.flags.insert(Perk::QuickStart.flag().into());
        assert_eq!((hero(&s, false).focus, hero(&s, true).def), (you.focus + 2, pip.def + 1));
        s.flags.clear();
        s.flags.insert(Perk::ToughSkin.flag().into());
        assert_eq!((hero(&s, false).def, hero(&s, true).focus), (you.def + 1, pip.focus + 2));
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

    #[test]
    fn both_heroes_act_then_the_foes() {
        let mut f = Fight::new("crows_road", &story_for(Class::Mage, "crows_road"));
        assert_eq!(f.party, 2);
        let turn = f.turn;
        f.play(Action::Guard, 2);
        assert_eq!((f.turn, f.active), (turn, 1), "Pip's turn next, foes still waiting");
        assert!(f.beats.iter().all(|b| b.actor.is_none_or(|a| a < f.party)), "no foe moved yet");
        f.play(Action::Attack, 2);
        assert_eq!((f.turn, f.active), (turn + 1, 0));
        assert!(f.beats.iter().any(|b| b.actor.is_some_and(|a| a >= f.party)), "the foes moved");
        // and Pip can go first
        assert!(f.choose(1));
        f.play(Action::Guard, 2);
        assert_eq!(f.active, 0);
    }

    #[test]
    fn a_downed_hero_sits_out_and_the_fight_goes_on() {
        let mut f = Fight::new("crows_crops", &story_for(Class::Rogue, "crows_crops"));
        f.fighters[1].hp = 0;
        f.play(Action::Attack, 2);
        assert_eq!(f.active, 0, "Pip is down: you act again");
        assert!(f.beats.iter().all(|b| b.target != Some(1)), "nobody hits a downed hero");
        assert_eq!(f.outcome(), Outcome::Going);
    }

    #[test]
    fn a_potion_heals_whoever_is_hurt_most() {
        let mut f = Fight::new("crows_road", &story_for(Class::Fighter, "crows_road"));
        f.fighters[1].hp = 5;
        f.play(Action::Potion, 2);
        assert_eq!(f.fighters[1].hp, 5 + POTION_HEAL);
        assert_eq!(f.potions, 2);
    }

    #[test]
    fn foes_say_who_they_are_aiming_at() {
        let f = Fight::new("crows_road", &story_for(Class::Mage, "crows_road"));
        let aims: Vec<usize> = f.foes().map(|(i, _)| f.fighters[i].aim).collect();
        assert!(aims.contains(&0) && aims.contains(&1), "{aims:?}");
        for (i, _) in f.foes() {
            let text = f.intent_text(i).unwrap();
            if text.contains(':') {
                assert!(text.contains("Pip") || text.contains("Rowan"), "{text}");
            }
        }
    }

    /// Plays sensibly from a full rest: guard before big moves, drink when low, otherwise the best skill.
    fn sensible(story: &Story, id: &str) -> (Outcome, u32, i32, i32) {
        let mut f = Fight::new(id, story);
        let mut soaked = false;
        while f.outcome() == Outcome::Going && f.turn < 40 {
            let me = f.active;
            let (action, target) = f.sensible(&mut soaked);
            f.play(action, target);
            if std::env::var("FIGHT_LOG").is_ok() {
                println!("-- {} {action:?} -> {target}", f.fighters[me].name);
                for b in &f.beats {
                    println!("   {} {:?}", b.text, b.hp);
                }
            }
        }
        let left = f.heroes().map(|(_, h)| h.hp).sum();
        (f.outcome(), f.turn, left, f.potions)
    }

    /// Plays like tools/playtest.cjs: keep hitting the first foe, guard when a big move is coming at you, drink a
    /// potion below a third of your own health, the class's combo when focus allows.
    fn like_playtest(story: &Story, id: &str) -> (Outcome, u32, i32, i32) {
        let mut f = Fight::new(id, story);
        let mut target = f.foes().next().unwrap().0;
        let mut soaked = false;
        while f.outcome() == Outcome::Going && f.turn < 60 {
            if !f.fighters[target].alive() {
                target = f.foes().next().unwrap().0;
            }
            let me = f.active;
            let h = f.actor();
            let hurt = &f.fighters[f.most_hurt()];
            let mut action = Action::Attack;
            if hurt.hp * 3 < hurt.max_hp && f.can(Action::Potion) {
                action = Action::Potion;
            } else if f.danger_to(me) {
                action = Action::Guard;
            } else {
                match h.class.unwrap() {
                    Class::Fighter if h.focus >= 2 => action = Action::Skill(Skill::of(Class::Fighter)[0]),
                    Class::Mage if !soaked && h.focus >= 1 => {
                        action = Action::Skill(Skill::Splash);
                        soaked = true;
                    }
                    Class::Mage if soaked && h.focus >= 2 => {
                        action = Action::Skill(Skill::of(Class::Mage)[1]);
                        soaked = false;
                    }
                    Class::Rogue if h.focus >= 2 => action = Action::Skill(Skill::of(Class::Rogue)[1]),
                    _ => {}
                }
            }
            if !f.can(action) {
                action = Action::Attack;
            }
            f.play(action, target);
            if std::env::var("FIGHT_LOG").is_ok() {
                println!("-- {} {action:?} -> {target}", f.fighters[me].name);
                for b in &f.beats {
                    println!("   {} {:?}", b.text, b.hp);
                }
            }
        }
        let left = f.heroes().map(|(_, h)| h.hp).sum();
        (f.outcome(), f.turn, left, f.potions)
    }

    /// The playtest's simple play wins the scarecrow from where the playtest arrives: level 2, hurt, two potions.
    #[test]
    fn simple_play_beats_the_scarecrow_from_the_crops() {
        // where the playtest came in (sideways run 6: 22/31 and 20/34), and a little either side of it, since a
        // fight that is won only from exactly there is a coin toss for a player
        for class in Class::ALL {
            for (n, d) in [(3, 5), (2, 3), (3, 4)] {
                let mut s = story_for(class, "pasture");
                s.hp = s.max_hp() * n / d + 1;
                s.pip_hp = s.pip_max_hp() * n / d;
                s.potions = 2;
                let (out, turns, hp, pots) = like_playtest(&s, "scarecrow");
                println!("{class:?} L{} at {n}/{d}: {out:?} in {turns} turns, {hp} hp left, {pots} potions left", s.level());
                assert_eq!(out, Outcome::Won, "{class:?} at level {} lost to the scarecrow from {n}/{d}", s.level());
                // with room to spare: the playtest lost twice at 1 hp left here
                assert!(hp >= 10, "{class:?} only just won the scarecrow from {n}/{d}: {hp} hp left");
            }
        }
    }

    /// The Boar Chief is winnable at level 4 coming in hurt, with either upgrade, playing sensibly or the way the
    /// playtest plays; and every woods fight with either upgrade.
    #[test]
    fn the_woods_are_winnable_with_either_upgrade() {
        for class in Class::ALL {
            for up in Upgrade::of(class) {
                for id in ["boars_west", "boars_hollow", "boar_chief"] {
                    let mut s = story_for(class, id);
                    for u in Upgrade::ALL {
                        s.flags.remove(u.flag());
                    }
                    s.flags.insert(up.flag().into());
                    if id == "boar_chief" {
                        s.hp = s.max_hp() * 2 / 3;
                        s.pip_hp = s.pip_max_hp() * 2 / 3;
                        s.potions = 2;
                    }
                    for (how, play) in [("sensibly", sensible as fn(&Story, &str) -> _), ("like the playtest", like_playtest)] {
                        let (out, turns, hp, _) = play(&s, id);
                        assert_eq!(out, Outcome::Won, "{class:?} L{} with {} lost {id} playing {how}", s.level(), up.name());
                        if id == "boar_chief" {
                            println!("{class:?} {} {how}: {turns} turns, {hp} hp left", up.name());
                        }
                    }
                }
            }
        }
    }

    /// Old Snapper is winnable at level 6 coming in hurt off the bank, playing sensibly or the way the playtest plays;
    /// and at level 5 from full health, by a player who goes straight for the bridge. Every river fight is
    /// winnable with only either upgrade (someone who skipped the bank fights).
    #[test]
    fn the_river_is_winnable() {
        for class in Class::ALL {
            for id in ["crabs_bank", "eels_reeds", "crabs_shallows", "eels_pond", "snapper"] {
                let mut s = story_for(class, id);
                if id == "snapper" {
                    s.hp = s.max_hp() * 2 / 3;
                    s.pip_hp = s.pip_max_hp() * 2 / 3;
                    s.potions = 2;
                }
                for (how, play) in [("sensibly", sensible as fn(&Story, &str) -> _), ("like the playtest", like_playtest)] {
                    let (out, turns, hp, _) = play(&s, id);
                    assert_eq!(out, Outcome::Won, "{class:?} L{} lost {id} playing {how}", s.level());
                    if id == "snapper" {
                        println!("{class:?} L{} {how}: {turns} turns, {hp} hp left", s.level());
                    }
                }
            }
            // straight to the bridge from the end of chapter 3: level 5, one upgrade
            for up in Upgrade::of(class) {
                let mut s = story_for(class, "crabs_bank");
                for u in Upgrade::ALL {
                    s.flags.remove(u.flag());
                }
                s.flags.insert(up.flag().into());
                let (out, turns, hp, _) = sensible(&s, "snapper");
                println!("{class:?} L{} {} early: {out:?} in {turns} turns, {hp} hp left", s.level(), up.name());
                assert_eq!(out, Outcome::Won, "{class:?} L{} with {} lost to Old Snapper early", s.level(), up.name());
            }
        }
    }

    /// The rust golem is winnable at the level a player reaches it (7), coming down the shaft hurt from the
    /// galleries with two potions, playing sensibly or the way the playtest plays; every mine fight is winnable;
    /// and someone who skipped every gallery fight (level 6) can still win it from a rest on the bedroll.
    #[test]
    fn the_mine_is_winnable() {
        for class in Class::ALL {
            for id in ["slimes_road", "bats_west", "slimes_east", "bats_deep", "golem"] {
                let mut s = story_for(class, id);
                if id == "golem" {
                    s.hp = s.max_hp() * 2 / 3;
                    s.pip_hp = s.pip_max_hp() * 2 / 3;
                    s.potions = 2;
                }
                for (how, play) in [("sensibly", sensible as fn(&Story, &str) -> _), ("like the playtest", like_playtest)] {
                    let (out, turns, hp, _) = play(&s, id);
                    assert_eq!(out, Outcome::Won, "{class:?} L{} lost {id} playing {how}", s.level());
                    if id == "golem" {
                        println!("{class:?} L{} {how}: {turns} turns, {hp} hp left", s.level());
                    }
                }
            }
            let s = story_for(class, "slimes_road");
            let (out, turns, hp, _) = sensible(&s, "golem");
            println!("{class:?} L{} golem with no gallery fights: {out:?} in {turns} turns, {hp} hp left", s.level());
            assert_eq!(out, Outcome::Won, "{class:?} L{} lost to the golem without the galleries", s.level());
        }
    }

    /// Staggering the golem while its eye flickers stops the repair; left alone, it mends.
    #[test]
    fn staggering_the_golem_stops_its_repair() {
        for stagger in [false, true] {
            let mut f = Fight::new("golem", &story_for(Class::Fighter, "golem"));
            let g = f.party;
            f.fighters[g].step = 2; // its eye is flickering: REPAIR next
            f.fighters[g].hp = 100;
            f.fighters[g].staggered = stagger;
            for _ in 0..f.party {
                f.play(Action::Guard, g);
            }
            assert_eq!(f.fighters[g].hp, 100, "staggered: {stagger}: it mended while getting ready");
            // and the next turn: the repair itself (or, staggered, the swing after it)
            for _ in 0..f.party {
                f.play(Action::Guard, g);
            }
            assert_eq!(f.fighters[g].hp > 100, !stagger, "staggered: {stagger}, hp {}", f.fighters[g].hp);
        }
    }

    /// The Harvest Tournament is you against Pip alone, and every class can win it from the feast's rest.
    #[test]
    fn the_duel_is_one_on_one_and_winnable() {
        for class in Class::ALL {
            let s = story_for(class, "pip_duel");
            let f = Fight::new("pip_duel", &s);
            assert_eq!(f.party, 1, "Pip fights for both sides");
            assert_eq!(f.fighters[1].name, "Pip");
            for (how, play) in [("sensibly", sensible as fn(&Story, &str) -> _), ("like the playtest", like_playtest)] {
                let (out, turns, hp, _) = play(&s, "pip_duel");
                println!("{class:?} L{} duel {how}: {out:?} in {turns} turns, {hp} hp left", s.level());
                assert_eq!(out, Outcome::Won, "{class:?} lost the duel playing {how}");
            }
        }
    }

    /// Every Wyrmwood fight is winnable at the level a player has by then (8, 9 after the Warden), the Warden
    /// coming in hurt from the trail with two potions, played sensibly or the way the playtest plays; and a player
    /// who skipped every fight on the way (level 7) can still win it from the mushroom ring.
    #[test]
    fn the_wyrmwood_is_winnable() {
        for class in Class::ALL {
            for id in ["wisps_edge", "wolves_trail", "thorns_hollow", "wolves_bog", "warden"] {
                let mut s = story_for(class, id);
                if id == "warden" {
                    s.hp = s.max_hp() * 2 / 3;
                    s.pip_hp = s.pip_max_hp() * 2 / 3;
                    s.potions = 2;
                }
                for (how, play) in [("sensibly", sensible as fn(&Story, &str) -> _), ("like the playtest", like_playtest)] {
                    let (out, turns, hp, _) = play(&s, id);
                    assert_eq!(out, Outcome::Won, "{class:?} L{} lost {id} playing {how}", s.level());
                    if id == "warden" {
                        println!("{class:?} L{} {how}: {turns} turns, {hp} hp left", s.level());
                    }
                }
            }
            let s = story_for(class, "wisps_edge");
            let (out, turns, hp, _) = sensible(&s, "warden");
            println!("{class:?} L{} warden with no trail fights: {out:?} in {turns} turns, {hp} hp left", s.level());
            assert_eq!(out, Outcome::Won, "{class:?} L{} lost to the Warden without the trail fights", s.level());
        }
    }

    /// The Curator left at the Iron Door is winnable by every class at the level the story has by then (9 after the
    /// Warden), coming up the trail hurt (two thirds health, two potions), played sensibly or like the playtest.
    #[test]
    fn the_curator_at_the_door_is_winnable() {
        for class in Class::ALL {
            let mut s = story_for(class, "straggler");
            s.hp = s.max_hp() * 2 / 3;
            s.pip_hp = s.pip_max_hp() * 2 / 3;
            s.potions = 2;
            for (how, play) in [("sensibly", sensible as fn(&Story, &str) -> _), ("like the playtest", like_playtest)] {
                let (out, turns, hp, _) = play(&s, "straggler");
                println!("{class:?} L{} straggler {how}: {out:?} in {turns} turns, {hp} hp left", s.level());
                assert_eq!(out, Outcome::Won, "{class:?} L{} lost to the Curator at the door playing {how}", s.level());
            }
        }
    }

    /// The Observation Ring's fights are winnable by every class at the level the story has by then, coming in hurt
    /// (two thirds health, two potions): each pair of drones sensibly or like the playtest, then the sentry after
    /// both pairs, and the sentry on its own with the walkway's fights skipped.
    #[test]
    fn the_observation_ring_is_winnable() {
        for class in Class::ALL {
            for id in ["drones_west", "drones_east", "sentry"] {
                let mut s = story_for(class, id);
                s.hp = s.max_hp() * 2 / 3;
                s.pip_hp = s.pip_max_hp() * 2 / 3;
                s.potions = 2;
                for (how, play) in [("sensibly", sensible as fn(&Story, &str) -> _), ("like the playtest", like_playtest)] {
                    let (out, turns, hp, _) = play(&s, id);
                    println!("{class:?} L{} {id} {how}: {out:?} in {turns} turns, {hp} hp left", s.level());
                    assert_eq!(out, Outcome::Won, "{class:?} L{} lost {id} playing {how}", s.level());
                }
            }
            // the walkway's fights are optional: the sentry from the level the Curator at the door leaves you at
            let mut s = story_for(class, "drones_west");
            s.hp = s.max_hp() * 2 / 3;
            s.pip_hp = s.pip_max_hp() * 2 / 3;
            s.potions = 2;
            let (out, turns, hp, _) = sensible(&s, "sentry");
            println!("{class:?} L{} sentry with no walkway fights: {out:?} in {turns} turns, {hp} hp left", s.level());
            assert_eq!(out, Outcome::Won, "{class:?} L{} lost the sentry without the walkway fights", s.level());
        }
    }

    /// The Undercroft's strays (two failed clones and a blob in the north tunnel) are winnable by every class at the
    /// level the story has by then, coming in at two thirds health with two potions, sensibly or as the playtest plays.
    #[test]
    fn the_undercroft_strays_are_winnable() {
        for class in Class::ALL {
            let mut s = story_for(class, "strays");
            s.hp = s.max_hp() * 2 / 3;
            s.pip_hp = s.pip_max_hp() * 2 / 3;
            s.potions = 2;
            for (how, play) in [("sensibly", sensible as fn(&Story, &str) -> _), ("like the playtest", like_playtest)] {
                let (out, turns, hp, _) = play(&s, "strays");
                println!("{class:?} L{} strays {how}: {out:?} in {turns} turns, {hp} hp left", s.level());
                assert_eq!(out, Outcome::Won, "{class:?} L{} lost the strays playing {how}", s.level());
            }
        }
    }

    /// The Vats' fights are winnable by every class at the level the story has by then, coming in at two thirds health
    /// with two potions, sensibly or as the playtest plays; and the Thirty-Seven with every optional fight since the
    /// Curator at the door skipped.
    #[test]
    fn the_vats_are_winnable() {
        for class in Class::ALL {
            for id in ["vats_drones", "vats_west", "vats_east", "thirty_seven", "sentries_west", "sentries_east", "vess", "frost_pair", "frost_pack", "frost_big", "spire_guards_west", "spire_guards_east", "director"] {
                let hurt = |mut s: Story| {
                    s.hp = s.max_hp() * 2 / 3;
                    s.pip_hp = s.pip_max_hp() * 2 / 3;
                    s.potions = 2;
                    s
                };
                let s = hurt(story_for(class, id));
                for (how, play) in [("sensibly", sensible as fn(&Story, &str) -> _), ("like the playtest", like_playtest)] {
                    let (out, turns, hp, _) = play(&s, id);
                    println!("{class:?} L{} {id} {how}: {out:?} in {turns} turns, {hp} hp left", s.level());
                    assert_eq!(out, Outcome::Won, "{class:?} L{} lost {id} playing {how}", s.level());
                }
                if matches!(id, "thirty_seven" | "vess" | "frost_big" | "director") {
                    let mut s = story_for(class, id);
                    s.xp -= ["drones_west", "drones_east", "strays", "vats_drones"].iter().map(|f| reward(f).1).sum::<i32>();
                    let later = ["sentries_west", "sentries_east", "frost_pair", "frost_pack", "spire_guards_west", "spire_guards_east"];
                    let at = FIGHTS.iter().position(|f| *f == id).unwrap();
                    s.xp -= later.iter().filter(|f| FIGHTS[..at].contains(f)).map(|f| reward(f).1).sum::<i32>();
                    let s = hurt(s);
                    let (out, turns, hp, _) = sensible(&s, id);
                    println!("{class:?} L{} {id} with the optional fights skipped: {out:?} in {turns} turns, {hp} hp left", s.level());
                    assert_eq!(out, Outcome::Won, "{class:?} L{} lost {id} with the optional fights skipped", s.level());
                }
            }
        }
    }

    /// Staggering the Warden while its roots sink stops the regrowth; left alone, it mends.
    #[test]
    fn staggering_the_warden_stops_its_regrowth() {
        for stagger in [false, true] {
            let mut f = Fight::new("warden", &story_for(Class::Fighter, "warden"));
            let w = f.party;
            f.fighters[w].step = 3; // its roots are sinking: REGROW next
            f.fighters[w].hp = 200;
            f.fighters[w].staggered = stagger;
            for _ in 0..f.party {
                f.play(Action::Guard, w);
            }
            assert_eq!(f.fighters[w].hp, 200, "staggered: {stagger}: it mended while getting ready");
            for _ in 0..f.party {
                f.play(Action::Guard, w);
            }
            assert_eq!(f.fighters[w].hp > 200, !stagger, "staggered: {stagger}, hp {}", f.fighters[w].hp);
        }
    }

    /// Every upgrade changes what its skill does, and Pip has one from level 4.
    #[test]
    fn every_upgrade_does_something() {
        for up in Upgrade::ALL {
            let class = Class::ALL.into_iter().find(|c| Upgrade::of(*c).contains(&up)).unwrap();
            let play = |with: bool| {
                let mut s = story_for(class, "boars_hollow");
                for u in Upgrade::ALL {
                    s.flags.remove(u.flag());
                }
                if with {
                    s.flags.insert(up.flag().into());
                }
                let mut f = Fight::new("boars_hollow", &s);
                f.fighters[0].focus = 5;
                // a soaked herd, so Chain Spark has somewhere to jump
                for i in 2..f.fighters.len() {
                    f.fighters[i].wet = 2;
                }
                f.play(Action::Skill(up.skill()), 2);
                let foes: Vec<(i32, i32, i32)> = f.fighters[2..].iter().map(|x| (x.hp, x.wet, x.exposed * 10 + x.stagger)).collect();
                foes
            };
            assert_ne!(play(false), play(true), "{} changes nothing", up.name());
        }
        let s = story_for(Class::Mage, "boar_chief");
        assert!(s.level() >= 4 && !s.pip_upgrades().is_empty(), "Pip has no upgrade at level {}", s.level());
        let s = story_for(Class::Mage, "snapper");
        assert!(s.level() >= 6 && s.pip_upgrades().len() == 2, "Pip has one upgrade at level {}", s.level());
    }

    /// Henry 2026-12-15: beating the boss made the others vanish. What a boss called fights on once it falls, so
    /// the fight ends when every foe is down.
    #[test]
    fn helpers_fight_on_when_their_boss_falls() {
        for id in ["rat_king", "scarecrow", "snapper"] {
            let mut f = Fight::new(id, &story_for(Class::Fighter, id));
            let boss = f.foes().max_by_key(|(_, x)| x.max_hp).unwrap().0;
            while f.foes().count() < 2 {
                f.play(Action::Guard, boss);
            }
            f.fighters[boss].hp = 1;
            while f.fighters[boss].alive() {
                f.play(Action::Attack, boss);
            }
            assert_eq!(f.outcome(), Outcome::Going, "{id}: the helpers vanished with the boss");
        }
    }

    /// Ten boars a season come out of the woods, and ten rumps go home: the Boar Chief calls no boars of its own.
    #[test]
    fn the_boar_chief_calls_no_herd() {
        assert!(!CHIEF.iter().any(|m| matches!(m, Move::Summon(_))));
    }

    /// A newcomer never takes the place of a foe beaten earlier in the same round, which still blinks out there.
    #[test]
    fn a_newcomer_waits_for_a_beaten_foes_place() {
        for id in ["rat_king", "scarecrow", "snapper"] {
            let mut f = Fight::new(id, &story_for(Class::Fighter, id));
            for _ in 0..40 {
                if f.outcome() != Outcome::Going {
                    break;
                }
                let target = f.foes().min_by_key(|(_, x)| x.hp).unwrap().0;
                f.play(Action::Attack, target);
                for (k, bt) in f.beats.iter().enumerate() {
                    for (slot, &hp) in bt.hp.iter().enumerate() {
                        let earlier = f.beats[..k].iter().filter_map(|b| b.hp.get(slot)).copied();
                        let mut seen_dead_then_alive = false;
                        let mut dead = false;
                        for h in earlier.chain(std::iter::once(hp)) {
                            if h <= 0 { dead = true } else if dead { seen_dead_then_alive = true }
                        }
                        let was_alive = f.beats[..k].iter().filter_map(|b| b.hp.get(slot)).any(|&h| h > 0);
                        assert!(!(seen_dead_then_alive && was_alive), "{id}: slot {slot} reused in the round it was beaten");
                    }
                }
                for h in 0..f.party {
                    f.fighters[h].hp = f.fighters[h].max_hp;
                }
            }
        }
    }

    #[test]
    fn every_class_can_win_every_fight() {
        for class in Class::ALL {
            for id in FIGHTS {
                let (out, turns, hp, _) = sensible(&story_for(class, id), id);
                assert_eq!(out, Outcome::Won, "{class:?} vs {id} after {turns} turns, hp {hp}");
            }
        }
    }

    #[test]
    fn every_move_is_animated() {
        // every blow, heal and foe's move has a look (src/battle.rs `pose`/`effects`); a new move without one
        // would play as a line of text over fighters standing still. With one hero and with two.
        for class in Class::ALL {
            for id in FIGHTS {
                for pip in [false, true] {
                    let mut s = story_for(class, id);
                    if pip {
                        s.flags.insert("pip_joined".into());
                    } else {
                        s.flags.remove("pip_joined");
                    }
                    let mut f = Fight::new(id, &s);
                    let mut actions = vec![Action::Attack, Action::Guard, Action::Potion];
                    actions.extend(Skill::of(class).iter().map(|s| Action::Skill(*s)));
                    for turn in 0..30 {
                        if f.outcome() != Outcome::Going {
                            break;
                        }
                        for h in 0..f.party {
                            f.fighters[h].focus = MAX_FOCUS;
                            f.fighters[h].hp = f.fighters[h].max_hp;
                        }
                        let target = f.foes().next().map_or(1, |(i, _)| i);
                        f.play(actions[turn % actions.len()], target);
                        for b in &f.beats {
                            let foes_move = b.actor.is_some_and(|a| a >= f.party);
                            if b.popup.is_some() || foes_move {
                                assert_ne!(b.fx, Fx::None, "{class:?} vs {id}: {}", b.text);
                            }
                            assert!(b.target.is_none_or(|t| t < f.fighters.len()), "{}", b.text);
                        }
                    }
                }
            }
        }
    }

    #[test]
    #[ignore]
    fn balance_report() {
        if let Ok(only) = std::env::var("ONLY") {
            let (class, id) = only.split_once(':').unwrap();
            let class = Class::ALL.into_iter().find(|c| c.name() == class).unwrap();
            println!("{:?}", sensible(&story_for(class, id), id));
            return;
        }
        for class in Class::ALL {
            for id in FIGHTS {
                let s = story_for(class, id);
                let (out, turns, hp, pots) = sensible(&s, id);
                println!("{class:?} L{} {id}: {out:?} in {turns} turns, {hp} hp left, {pots} potions left", s.level());
            }
        }
    }

    /// The pasture is optional, so the scarecrow can be won at the level you have without it,
    /// coming in hurt from the crop-field crows with a potion gone (the playtest lost here at level 2 on 22/31
    /// and 20/34 hp, 2 potions).
    #[test]
    fn the_scarecrow_can_be_won_straight_from_the_crops() {
        for class in Class::ALL {
            let mut s = story_for(class, "pasture");
            s.hp = s.max_hp() * 2 / 3;
            s.pip_hp = s.pip_max_hp() * 2 / 3;
            s.potions = 2;
            let (out, turns, hp, pots) = sensible(&s, "scarecrow");
            println!("{class:?} L{}: {out:?} in {turns} turns, {hp} hp left, {pots} potions left", s.level());
            assert_eq!(out, Outcome::Won, "{class:?} at level {} lost to the scarecrow", s.level());
        }
    }

    /// The fights are not a walkover: mashing Attack against a boss loses, or costs real health.
    #[test]
    fn bosses_punish_button_mashing() {
        for class in Class::ALL {
            for id in ["rat_king", "scarecrow", "boar_chief", "snapper", "golem", "warden", "straggler", "sentry"] {
                let mut f = Fight::new(id, &story_for(class, id));
                while f.outcome() == Outcome::Going {
                    let t = f.foes().next().unwrap().0;
                    f.play(Action::Attack, t);
                }
                let (hp, max): (i32, i32) = f.heroes().fold((0, 0), |(a, b), (_, h)| (a + h.hp, b + h.max_hp));
                assert!(f.outcome() == Outcome::Lost || hp * 2 < max, "{class:?} won {id} easily with {hp}/{max}");
            }
        }
    }
}
