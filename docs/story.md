# Story

Spoilers for the whole game. This is what the world is, what happens in it, and what every line of text must agree with.

## The idea

Hearthvale is the most ordinary fantasy village there has ever been: boar rumps, herbs for dinner, a forest nobody may
cross. Everything is a cliché, and that is the joke, until the jokes stop adding up. The cows have four eyes. The smith
has three arms. The sun sets in the north.

Hearthvale is an exhibit. Blue-skinned beings called the **Curators** grow villages of humans under a dome and watch them.
When you cross the forest they burn the town, and the rest of the game is about finding out why, and deciding what happens
to everyone who is left.

1. **Generic on purpose, then not.** The village plays a standard RPG with a straight face and a wink. The cracks grow
   slowly. After the burning the tone turns serious, and the comedy comes from the Curators getting humans wrong.
2. **Every oddity is a clue.** Each strange detail early on has an explanation later.
3. **A scripted life against a chosen one.** A generic RPG is a scripted life, and breaking out of the genre is the same act
   as breaking out of the dome.

## The truth

- **The Threshold Test.** Long ago humans left their caves and walked across the world. The Curators, an ancient people who
  keep things and make nothing new, want to know why, and it frightens them. They grow a village from templates, forbid the
  forest, and see who leaves. When someone does, the town is burned and grown again.
- **The numbers.** Thirty-seven towns came before this one. Yours is the thirty-eighth, and so are you. Thirty-nine is
  already growing. The population is always sixty-four.
- **You and Pip were grown in tanks**, with sixteen years of memories loaded, and woke on the morning of your naming. You
  come from Template B (Dad) and Template H (Mum). They grow a Bram every time, and some Bram always goes first.
- **Reset** means a memory wiped. Everyone else is burned, or poured down the drain.
- **The oddities** are bad copying (four-eyed cows, a third arm), guesswork from fossils (teepees beside log cabins), a fake sky
  over a bowl (the sun sets in the north, east for long enough brings you home from the west), and fixed settings (things
  that happen the same way every year).
- **The first humans never died out. They left.** The evidence is on the Surface and in the Spire, and it is what the
  hidden ending turns on.

## People

| Who | Where | What they are |
|---|---|---|
| **You** | | Named by Elder Wenna, who forgets what you look like. You pick a name and a class. |
| **Pip** | Pip's house, then with you | Your best friend and loud rival. Joins at the east gate, fights beside you to the end. |
| **Bram** (Dad) | Home | Half remembers the towns before. Asks you to go past the Wyrmwood, and dies in the burning. |
| **Hilde** (Mum) | The inn | Taken alive for reset. You stop it at 74 per cent: she has lost the inn and how to make stew, not her family. |
| **Elder Wenna** | Her lodge | Names you. |
| **Smith Harl, Farmer Dunn, Vet Hollis, Rook, Oswin, Cobb** | Smithy, paddock, the Fields, the woods, the mill, the mine | The village's jobs, each with something slightly off. |
| **Mayor Gorrin** | The hall | A Curator. Reads *Ordinary Human Customs*, counts to sixty-four, writes in a small black book. |
| **Captain Vess** | The Archive | A Curator. Gives the town's guards their orders and burns the towns. Polite, not cruel, and means what he says. |
| **Seven** | The Undercroft, then with you | A junior Curator who feeds the Discards, has named every one of you and never wanted it burned. Comes along in the story, not in fights. |
| **The Discards** | The Undercroft | People from earlier towns: grown wrong, or ran when theirs burned. Elder Nine (from the ninth, an old woman, grown from Dunn), Tally the trader, the kid Wick. |
| **The Director** | The Spire | Called "it". Very old and small, in a black coat. Writes a schedule for each day. Not evil, just certain. |

## What happens

The code numbers the areas (`ch1` to `ch15`, in `src/runner/` and in story flags such as `ch5_done`). The game itself never
speaks of chapters: the goal line flows on from one place to the next.

| # | Area | What happens |
|---|---|---|
| 1 | **Hearthvale** ([map](maps/hearthvale.png)) | Dad wakes you; Wenna names you, asks five silly questions and gives you a class. The dummy teaches fighting. Rats in the inn's cellar, then the Rat King. Pip joins. |
| 2 | **The Fields** ([map](maps/fields.png)) | Sage for dinner. Bess the cow hums; the vet can't think without Whiskers the cat, who is on the Scarecrow's hat. |
| 3 | **Boarback Woods** ([map](maps/woods.png)) | Ten boar rumps for the Harvest Feast, from nine boars: the Boar Chief's counts as two. It has a restock tag. |
| 4 | **Millrun River** ([map](maps/river.png)) | A letter for a Tamsin nobody remembers. The river has stopped. Old Snapper sits on the bridge; beaten, the river starts like a tap. Home from the west. |
| 5 | **The Old Mine** ([road](maps/mine_road.png), [mine](maps/mine.png), [deep](maps/mine_deep.png)) | Metal to mend the spit. A permit, Cobb's pick, and a rust golem that is a maintenance drone, before a huge grey door in the rock. The feast, the duel with Pip, and Dad's request. |
| 6 | **The Wyrmwood** ([map](maps/wyrmwood.png)) | The trail through bog and rot, a B cut in a dead tree, and the Thorn Warden in a ring of stones. |
| 7 | **The Iron Door** ([map](maps/irondoor.png)) | Hiding behind a bush, you hear three Curators: the town is compromised, proceed with purging. |
| 8 | **Hearthvale burning** ([map](maps/burning.png)) | Home at first light, too late. Dad's last words. Mum has been taken. The Mayor's hall hasn't a mark on it. |
| 9 | **The Long Corridor** ([map](maps/corridor.png)) | The Curator left to lock up, his hand on the plate, and a white hall with three numbered squares that bring back how you were made. |
| 10 | **The Observation Ring** ([map](maps/ring.png)) | A window in the floor onto the whole dome. Three consoles explain the test; the third sets off the alarm and the sentry. |
| 11 | **The Undercroft** ([map](maps/undercroft.png)) | The Discards' camp. Elder Nine tells it from the other side, Wick has lost a calf, and Seven opens the way down. |
| 12 | **The Vats** ([hall](maps/vats.png), [row nine](maps/row_nine.png)) | Two valves hold a shutter. Past it, the next you asleep in a tank, Mum's reset to stop, and the Thirty-Seven, everyone who was ever poured away. |
| 13 | **The Archive** ([map](maps/archive.png)) | One glowing log per day of every town. Three earlier Dads, each getting further. Captain Vess. Dad's own log. |
| 14 | **The Surface** ([map](maps/surface.png)) | A violet sky and two moons. A pile of stones with two red handprints and an arrow. The big frost thing. |
| 15 | **The Spire** ([map](maps/spire.png)) | Today's schedule says you say yes. The Director offers you Hearthvale back. |

### The endings

| Ending | How |
|---|---|
| **The dome opens** | "Open the dome." Everyone walks out over the frost. |
| **Home** | "Take us home.", before the fight or after it. The kitchen on the first morning; the thirty-ninth town. |
| **They went that way** (hidden) | "They never died out. Look.", offered once you have found all five logs, the stones and the boots in the Spire. It is an argument, not an item. Captain Vess is the first Curator to walk on. |

Each ends in the credits, which count the endings seen, and then the title. Continue puts you back in the hall with the
Director, so you can choose again or go back for what you missed.

## How it is written

- Plain words. One fact at a time: what you see, what it means for you, where to go next.
- Pip reacts once, as a friend would. No riddles, no closing aphorisms, no joke on top of a joke.
- The goal line always names something that is there and can be done now.
- Whoever speaks is there, and knows what they say by then. Nobody says Mum is alive until Dad has.
- A line that looks back ("my rematch", "that tree") checks that it happened.
- Whatever a line names exists: the person, the door, the direction, the price.
- What the words say moves, glows, opens or burns does so on screen, on that line; what they say is still is still.
- A thing is called what its picture shows.
- A scene the story describes is staged on the map (the feast has its table, the spit and its guests), and their usual places
  stand empty meanwhile.
- A beaten boss stays where it fell, or the words say where it went.
- A road the story calls shut is shut, and tapping what shuts it says why.

Most of these are tests ([architecture.md](architecture.md#testing)). Who is in the room, the time of day and what each person
can know are checked by reading the script in order: `SCRIPT=1 cargo test the_story_plays_through -- --nocapture`.

## Facts

**The valley.** Home is at the west end of the street. The inn has a cellar: the trapdoor is across the room from the bar,
past the fire. Wenna's lodge is south-east by the teepees, the training yard west of the paddock, Pip's house east of the
square. Roads: east to the Fields, then Boarback Woods, then the Millrun, which brings you home from the west; north to the
mine; south to the Wyrmwood (a DON'T sign at the start). The guard on the east road stops you until Pip joins, the one on the north
road until you have the Mayor's permit. The west road is said to be out until you come home that way.

**Beyond.** The Wyrmwood's trail winds south and east to the stone circle. A wall of thorns shuts the way on until the Warden
falls. East of it is the Iron Door's clearing, lit only by the door's lights and the mushrooms. The way home is the trail west.

**What the burning took.** From the Curators' scene on, the town's roads lead to the burnt street. Every room in town but the
Mayor's hall, the Fields, the woods, the river and the mine are out of the game. Three of the four roads end in fire.

**Below and above.** The ring's hatch leads down to the Undercroft, its teal hatch to the Vats, the lift in row nine up to the
Archive, and the Archive's lift, with Vess's badge, to the Surface. The window's valley agrees with the signposts.

**Counts.** Cows have four eyes, two over two, and so does Clover the calf. Whiskers has four ears. Harl's third arm is up,
waving. The stones have one red hand on each of two, and an arrow pointing past the Spire. The frost things have one eye. The number 38 is on a
bridge plank, the flour sacks, Cobb's pick and the golem's plate.

**Time.** Days are never counted exactly. The trip to the mill and home is one day, the feast is the evening the spit is mended.
The Iron Door is the same evening as the Wyrmwood; the Curators come in the night, and you are home at first light.

**The logs.** Dad 1 took one step into the forest. Dad 19 cut the B. Dad 37 reached the grey door and said to send the
child next time. Elder Nine's log has her getting away with a calf; another has you and Pip racing to the sign. Dad's own is the night of
the feast, and he is the only Dad who did send the child.
