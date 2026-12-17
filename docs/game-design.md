# Game design

How it plays, and why. The numbers live in `src/battle/rules.rs` (fights), `src/story.rs` (shops, rewards) and the tests that
hold them in balance.

## Pillars

1. **Plays with one thumb.** Everything works with a tap, on a phone held either way up. The whole game also plays with a mouse,
   or with the keyboard alone.
2. **Fights you have to think about.** Foes show what they are about to do. Fights are lost through bad choices, never slow
   thumbs.
3. **Nothing is wasted on the way.** No random fights, no crafting, no game over. The goal line always says what to do next.

## On a phone

- The game fills the window, sideways or upright, at whole-number pixel sizes ([architecture](architecture.md#the-screen)). On a narrow
  screen the talk box, goal line and fight log wrap, and fights stack the foes above the heroes.
- It installs to the home screen and plays offline. A full-screen button sits top right whenever the page isn't full screen; on an
  iPhone, which has no such thing, it explains Add to Home Screen. Nothing else is drawn in that corner.
- Everything loads behind the title screen, so nothing pops in later.
- The game saves by itself: on every change of map, after fights, and every few seconds of walking. One game at a time; New game asks before it
  writes over it.
- Sound starts on the first tap, as browsers require, and stops when you switch away.

## Walking and tapping

- Tap or hold to walk there. The hero finds the shortest way round things. On a keyboard, see [below](#on-a-keyboard).
- **What you see is what you tap.** A person, thing, door or foe takes taps over its whole picture, with a few pixels to spare for a finger. Where
  pictures overlap, the one tapped nearest its middle wins.
- A tap on someone walks to the near side of them, across a counter if need be, and talks.
- **An open way is a door, not a look.** A hatch or door is looked at while it is shut; once open, every tap goes through, also when you
  are standing on it.
- Walks keep clear of doors they aren't going through.
- Pip follows a step behind, steps up beside you when you stop facing up the screen, and never stops on anybody.
- What a quest sends you to find twinkles while you need it, so it can't pass for scenery.
- Notes ("New goal", gold) are shown one at a time, below the HUD.
- Anything to read waits for a tap: talk, and the line a fight opens with. Only blows being struck go by on a timer, and a tap
  hurries them.

## On a keyboard

| Key | On the map | In a talk | In a fight | On the title |
|---|---|---|---|---|
| Arrows, WASD | Walk | Pick an answer | Left, right: action. Up, down: foe | Pick a button |
| Space, Enter, E | Talk, look or fight what is marked | Go on, answer | Go on, do it | Press it |
| 1 to 6 | | That answer | That action | |
| Tab | | | Swap hero | |
| H | | | Help | |

- The nearest person, thing or foe in reach has a small gold arrow over it, like the one over the hero whose move it is in a fight. What the hero faces goes before what is a little nearer.
- **Talking and looking take the key**, so walking past somebody starts nothing. Doors and foes work by walking into them.
- A gold frame shows what the key would pick. It passes over actions that can't be used.
- **A mouse highlights too:** the button, foe or card it is over gets the same gold frame, and what it is over on the map the arrow.
  A phone has no hovering, so a finger shows none of it.
- The keyboard's marks come with the first key and go with the next tap or click. Fight prompts say tap, click or the key to press. Story lines name none
  of them.
- Just after a choice or a hero's move comes up the action key does nothing for a moment, so hurrying along never picks by accident. New game over
  a saved one starts on Back.

## Fights

Foes stand on the map and wander a little. Walking into one, or tapping it, starts its fight. Beaten foes stay beaten.

- **Your side acts, then theirs.** You and Pip act once each, in any order: tap a hero's card to have them go first.
- **Foes show their next move** above them, with who it aims at and what it would do. Big moves are red, and are announced a turn
  ahead by a tell. Answering them is the puzzle.
- **Focus.** Attack and Guard each give 1, skills spend it.
- **Guard** halves hits for the turn.
- **Stagger.** Hits fill a foe's orange bar, more when it is weak to them. Full, it loses its next move, a big one, a repair or an UNDO included.
- **Combos.** A soaked foe takes double from Spark. An exposed one takes half again from everything.
- **Potions.** Three between you, filled again by resting. They go to whoever is hurt most.
- **Down, not out.** A hero at 0 sits out the rest. The fight is lost only when both are down, and then you wake up rested at
  the nearest safe place (home, later the camp or the hatch) with the foe still there.
- **What a boss called fights on when it falls.**

| Class | Skills | Upgrades |
|---|---|---|
| **Fighter**: most health | **Bash**, a heavy blow that staggers. **Cleave** hits every foe | Heavy Bash, Wide Cleave |
| **Mage**: least health | **Splash** soaks every foe. **Spark** is lightning | Flood, Chain Spark |
| **Rogue** | **Expose** opens a foe up. **Twin cut** strikes twice | Deep Expose, Keen Twin |

Pip covers a role you don't: a Rogue, or a Fighter if you are the Rogue.

### Growing

- Every fight gives experience. Each level raises both heroes' health and attack, and heals them.
- Level 4: choose one of your class's two upgrades. Pip takes one too. Level 6: you both learn the other.
- The Archive's first log: choose **Quick Start** (2 Focus to begin with) or **Tough Skin** (1 less from every hit). Pip gets the other.
- The third log: **Rewrite**. Once a fight, for free, the foe you aim at loses the move it is showing. Being a copy that didn't come out
  as planned is what lets you do it.
- Two shops, Harl's and Tally's, never with more than three things for sale.

### Balance

- Ordinary fights take 3 to 5 turns and cost a fifth to a third of your health. Bosses take about 7 to 15.
- Every fight on the way is winnable by every class at the level you have by then, coming in at two thirds health with two potions,
  both by sensible play (guard the big moves, use the combo) and by plain play (hit the first foe, guard when it's red, drink when low).
- Bosses are also winnable by someone who skipped every optional fight before them.
- Mashing Attack on a boss loses, or costs more than half your health.

All of this is tested. `cargo test balance_report -- --ignored --nocapture` prints how every fight goes (`FIGHT_LOG=1` for every
turn).

### The bosses

| Boss | The question it asks |
|---|---|
| Training dummy | What do the bars and buttons mean? |
| Rat King | What do you do about the others while it calls for more? |
| Scarecrow | Can you stop a storm while it spins up? |
| Boar Chief | Do you guard the stampede, or stagger it first? |
| Old Snapper | Do you waste a big hit on a shut shell? |
| Rust golem | Can you break its repair? |
| Pip | One on one. Lose, and the story goes on: Pip calls it a draw. |
| Thorn Warden | Three big moves and a heal, in one long fight |
| Curator at the door, sentry | A rod that hums; a lock-on beam |
| The Thirty-Seven | It heals by gathering itself, and lets loose clones go |
| Captain Vess | Two announced blows, the first with Rewrite in hand |
| The big frost thing | A blizzard, a crush and a refreeze |
| The Director | Three pages: it reads its moves, then writes as it goes and undoes damage, then only wants you to STAY |

## Sound

One theme plays throughout, looped. It loads with everything else behind the title screen.
