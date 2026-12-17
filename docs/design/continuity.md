# Continuity: what the game has said so far

Read this before writing a new area, and update it when you finish one. The game must agree with itself: whatever a
line, goal or sign mentions (a person, a place, a door, an item, a rule, a price, a direction, a time of day) exists in
the game, where and as the line says. Henry's examples (2026-12-15): the mine's dialogue talked about a guard reading
permits with no guard in sight; the mine's lanterns lit the ground but not the people standing by them; Mum said the
trapdoor was behind the bar when it is across the room.

## The checks

| What | Where |
|---|---|
| Where a line says something is (east of, past, by, at the north end) matches the map | `story.rs` test `where_lines_say_things_are_is_where_they_are`: a table of (part of the line, map, thing, relation, other thing). A new line that gives a place gets a row. |
| Everyone who speaks stands on some map | `story.rs` test `everyone_who_speaks_is_someone_on_a_map` |
| Every goal can be done: the person it names talks, the road it names opens, the thing it names is there | `story.rs` test `the_goal_line_never_strands_you` |
| Underground maps are dark over everyone, and every lantern lights the floor round it | `map.rs` test `dark_maps_are_lit_by_their_lanterns_and_light_whoever_is_there`; `tools/art/maps.py` (`lit_problems`) |
| A line names no chapter | `story.rs` test `every_line_fits_the_box` |
| Whoever speaks in what happens on a map (talking, looking, arriving, winning a fight there) is on that map at that point of the story, or is Pip walking with you | `story.rs` test `whoever_speaks_is_there` |
| A line that says something moves, flows, turns, glows, burns, blinks or is lit is shown so: an animation the story switches on with its flag, the river's ripples, a sprite drawn that way, or (gestures, figures of speech) classed as said | `story.rs` test `what_lines_say_moves_moves_on_screen` (the `MOVES` table) |
| Every door has a partner door back; as the story goes on, no map you could reach becomes unreachable, home is always reachable, the town's west road opens once you have seen the Millrun | `story.rs` test `every_road_goes_both_ways_and_stays_open` |
| A game saved on any map (at each arrival, the spawn, even on a door) loads back onto that map, on free ground, off every door | `map.rs` test `a_game_saved_on_any_map_loads_back_there`; the playtest reloads in the mine (same map, same flags) |
| A game saved at any point in the story loads back into the same world: every road open or shut, who stands where, foes left, the wheel and the river, Pip, what each door says, the goal line | `story.rs` test `a_saved_world_loads_back_the_same` (every stage of the story, round-tripped through the save); the playtest reloads after Snapper and walks the west road to the Millrun and back |
| A look spot never sits on a door | `map.rs` test `no_look_spot_sits_on_a_door` |
| The story played through (each area's script, each class): the goal line names someone present, a thing, a foe left or a door on a map you can reach; whoever speaks is on the map; every road walked has a walkable, open door back; saves round-trip on every map arrived on | the story runner, `src/runner.rs` ([`story-runner.md`](story-runner.md)) |
| Every capitalised name in a line is a person on a map, a map, a thing, a fight, a flag, or absent on purpose with the reason | `runner.rs` test `every_name_a_line_uses_exists` (each area's `mentions`) |
| A beaten boss stays where it fell, looking beaten, through talking to it and a reload, or the win's words say where it went; nobody on screen vanishes when turned to face you | the story runner (each area's `bosses`); `runner.rs` tests `every_boss_stays_or_goes`, `nobody_vanishes_when_turned` |

What no test can catch, check by hand when writing: who is in the room when a line is spoken, the time of day, and
what each person can know.

## Rules

- Someone who speaks stands where the line is spoken, or the line says how they got there (Pip passes Mum's message
  on after the duel; Mum doesn't shout across the square).
- A crowd, a bard or a guard only gets mentioned if they are on the map. Narrated events (the feast) may gather people
  into a room for the scene, as one or two lines, and everyone is back at their spot after.
- A road or door the story calls closed is closed (`road_closed`), and the person who closes it stands at it: the
  east-road guard, the north-road guard (reads the permit), the fallen-in shaft.
- A light lights everything near it: the dark on a dark map is one sheet over ground, objects, the hero, Pip and foes.
- Pip is with you from the gate on (`Story::pip_along`), except at home after the duel: Dad talks to you alone.
- A scene the story describes is staged on the map: the feast has its laid table, the spit before the fire and the
  people it names sat round the table (`Story::feasting`); their usual places are empty meanwhile.
- A beaten boss either stays where it fell, as a set piece you can look at (the Boar Chief in its den, the
  maintenance drone kneeling where the golem stood), or the lines say where it went (Snapper slides into the river,
  the Rat King bolts into its hole, the scarecrow falls apart). Nothing vanishes without a line.
- Call a thing what the picture shows: the grey wall at the bottom of the mine is drawn as a huge door standing open
  a crack, so the words call it a door; the hint of the world's edge is what you see through the crack.
- What the story says moves, moves on screen, and what it says is still, is still: the mill wheel and millstones
  stand still and the Millrun shows no ripples until Snapper is beaten (`Story::animated`, `Story::flowing`).

## Facts so far (chapters 1–6)

**Places.** Hearthvale: home (west end of the street), inn with cellar (trapdoor across the room from the bar, past the fire),
Mayor's hall, Pip's cottage, smithy, Elder Wenna's lodge (south-east, by the teepees), the training yard west of
Bess's paddock, the well, the quest board. Roads: east to the Fields (guarded until Pip joins), north to the Old Mine
(guarded; the guard reads Gorrin's permit), west to the Millrun (its bridge "is out"; the road opens once you come
home that way). South: the Wyrmwood (the signpost says DON'T; a road runs south between the pond and the training yard, shut with a sign at its start (THE WYRMWOOD. DON'T.) until Dad's request, open after). Fields east of town, Boarback Woods east of
the Fields, the Millrun east of the woods and west of Hearthvale: going east, east, east brings you home from the west.
The mine road north, the Old Mine (west gallery, east gallery, old shaft at the north end), the deep mine (ladder,
bedroll, the big cave south with the huge grey door standing open a crack).

The Wyrmwood: the road from town gives out at the first trunk and a trail winds south and east (bog and rot either
side, wisps, rot wolves, a thorn beast), past a dead tree with a B cut in it and two rings of mushrooms to rest in, to a
ring of six standing stones with the Thorn Warden in it. East of the circle the trail runs on through a wall of
thorns the Warden grew: shut (they hum like the stones) until it falls, then gone. A teal light blinks
beyond them.

The Iron Door: a night clearing at the trail's far end (dark but for the door's lights and the glowing mushrooms), a grey
door set in a cliff (taller than the mill, no handle, no hinges, lights that blink slowly teal), a big bush at the east
side to hide behind. Nobody is there until you look at the door; then it grinds open and three Curators (a robed one, two
guards with glowing rods) step out, say the thirty-eighth Hearthvale is compromised ("proceed with purging", "fire is
quickest, by the south road tonight", "sixty-four is not sixty-four"), and march away down the trail towards the
Wyrmwood and the town. The door shuts and goes back to its slow blink. Pip and you know; nobody else does yet.

**People and where they stand.** Bram (home), Hilde (inn, between the bar and the fire), Mayor Gorrin (hall),
Smith Harl (smithy), Farmer Dunn (by the paddock), two guards (east road, north road), Elder Wenna (lodge), Pip (Pip's
house, then with you), Vet Hollis and Whiskers (vet's cottage, Fields), Rook (camp, Boarback Woods), Oswin (mill),
Cobb (outside the Old Mine).

**Who knows what.** Bram went down the mine at your age, saw the grey door, dreams of an iron door with little lights
past the Wyrmwood, can't go himself (his feet walk him home), has told no one, not even Hilde. You and Pip know the
golem had a plate: MAINTENANCE UNIT M-4, PROPERTY OF THE ARCHIVE, ITERATION 38. Gorrin writes in a small black book and
asked to hear about "anything that blinks". The vet knows the cows' four eyes aren't normal and says otherwise.

**Running oddities (keep them consistent).** *(Chapter 6 adds: a TURN BACK sign nailed up by someone already in the wood,
pointing back at town; wisps that drift in exactly the same loop; a B cut deep in a dead tree, older than you, at Dad's
shoulder height (Dad says he has never been); moss on every side of the standing stones; stones that hum like Dunn's
barn; wolves in matching pairs with no paw prints; a teal light that keeps time; Gorrin knowing where you have been.)* The number 38 (bridge plank, flour sacks, Cobb's pick, the golem's
plate). Sixty-four people in Hearthvale, always. Painted-on things (the mine cart's ore); a rowboat that never rocks. Four
eyes on Dunn's cows, four ears on Whiskers. Things that happen the same way every year (Pip's duel, Cobb's "everything's
new, every year", Rook's notch-stick). Humming (Bess, the barn, the grey door). The sun sets in the north (Wenna's
test). The mine's grey door is warm, with no handle; through its crack, more grey curves away up into the dark. The Millrun
stopped three days before you came and flows again once Snapper is gone; the wheel and the millstones turn with it.
The Boar Chief lies switched off in its den; the drone kneels in the deep mine, its hatch open on cogs.

**Time.** Days are never counted exactly: Hilde at the feast says "not bad for a week"; the trip to the mill and
home from the west is one day ("You set out east this morning"); the feast is the evening the spit is mended (Harl:
"the feast is tonight"). Pip's duel is "always the same day" every year. The Wyrmwood walk fills the afternoon: by the
tangle "it's getting dark" (Pip: we could go home and think); the Iron Door is that same evening, and the Curators plan
to start "tonight": they came in the night, and you come home at first light, too late.

**Money and gear.** Rats 30 gold (Hilde). Shop items and prices live in `story.rs` (`shop`); sharper edge, vest,
steel (needs the sword), plate (needs the vest).

## Facts from chapter 8 (Hearthvale Burning)

**What the purge left.** From the Curators' scene at the Iron Door on (`ch7_done`), Hearthvale's roads and doors lead
to the burnt town (`Story::destination`); the old town, home, the inn and cellar, Pip's house, the smithy, the lodge,
the Fields, the woods, the river, the mill and the mine are out of the game (`Story::lost`); a save in any of them wakes
in the burnt street. What is left: the Wyrmwood, the Iron Door, the burnt street and the Mayor's hall.
The burnt street: the same layout as the town (home and Pip's house black shells with half a roof, the inn and smithy on fire, fire
standing on four roofs, teepees and lodge rags and ash, an empty paddock, the dummy scorched, the well's rope burnt
through, a purge drone over the square). The east, west and north roads are walls of smoke and fire; the south trail
to the Wyrmwood is the only way. The Mayor's hall is whole and open: Gorrin is gone and his desk has the margin
note (SUBJECT CROSSED THE WYRMWOOD. ITERATION 38 COMPROMISED. PURGE: 64).
**Who is where.** Dad lies on the ground by the wall of what was home (west end of the street) and dies after his last words;
he stays there. Mum was taken alive "for reset" by the guards (Captain Vess named). Pip is with you. Nobody else of
Hearthvale (Harl, Dunn, Wenna, Gorrin, the guards, Hollis, Rook, Oswin, Cobb) is on any map you can reach.
**Who knows what.** Dad: the guards were never guards; they took their faces off; Mum was taken through the grey door
in the hill; he has stood in a street like this before ("some of me has been here every time"). Pip: his own house is gone.


## Facts from chapter 9 (the Long Corridor)

**Back at the door.** After Dad (`ch8_done`) the goal sends you back up the south trail and east to the Iron Door. The
trail is quiet (nobody runs; the mushroom rings and the B in the dead tree are as they were). One Curator was left behind
to lock up (a rod, a grey cuirass, red eyes; not one of the three who marched out): he stands in front of the shut door
until you beat him, and lies against the cliff where he falls (`straggler_down`, present from the win on). Beside the door
stands a grey post with a smooth teal plate the size of a hand (the scanner); laying his hand on it opens the door, drawn
open over the shut one (`door_open`). Level 9, two upgrades each; no level-8 pair yet.
**The corridor.** One long white hall, no shadows, a sealed door at its east end and three pale squares in the floor, each ringed and numbered 1, 2, 3; the next one to step on pulses teal, the rest lie dim.
Each square brings back a memory of your making ("it comes back to you"), shown as a full-screen cut-in: waking in a tank (38 on the glass); the templates
(Template B, Template H: Dad's shoulders, Mum's hands) and sixteen years of memories loaded; the thirty-seven tanks before,
and "Threshold Test failed. Subject crossed the forest. Reset pending". The squares must be visited in order (out of order, the line points back to the bright one). The
sealed door opens on the dark when you reach it; far below, small, round and green: the dome. Pip names it.
**Who knows what now.** You and Pip know you were grown, as iteration 38, from two templates, with a made-up past; that
there were thirty-seven before you; that the Curators call this the Threshold Test. Not yet known: why they run it (the
Observation Ring and the Undercroft tell that), who "Seven" is, what Captain Vess is. The old town, Dad and Mum's
kitchen are memories someone loaded; Pip says so with his usual jokes and none of them land.
**Running oddities (more).** Teal on a plate that "thinks"; a hall with no shadows; a door that "doesn't know your hand";
the B in the dead tree and "template B" (a Bram in every iteration).


## Facts from chapter 10 (the Observation Ring)

**The ring.** Beyond the corridor's sealed door (open from the third square on): a long dark walkway, teal light along the wall's
foot, three consoles, planters whose shrubs are all one height, benches and a coin telescope facing a window set in the floor,
and a maintenance hatch at the east end. Drones patrol it (two pairs, optional) and a bigger sentry drops in front of the hatch when
the third console is read. The window shows the whole dome (the woods, the Fields, the Millrun, the Wyrmwood, a black scar where
Hearthvale was); the grey wall at the bottom of the mine was the bowl's edge.
**What the consoles say.** The town's schedule (the bard sings one song, the Mayor counts sixty-four, the farmer loses one cow);
the hero's name typed in the margin by someone. The Threshold Test: to learn what made the old humans leave their caves and whether it
can be kept from spreading; settlement raised from templates, forest forbidden, record who crosses; thirty-seven crossed, thirty-seven
reset; some of Template B crossed first every time. The reset queue: Subject H (Hilde), taken alive from the inn, held in the Vats
below the ring.
**Who knows what now.** You and Pip know what the test is for and that the Curators are frightened, not curious; that Mum is alive
and held below; that somebody up here names subjects. Not yet known: who that is (Seven), the Discards, what lies down the hatch
(warm light, hay, a cow).



## Facts from chapter 11 (the Undercroft)

**The camp.** Down the ring's hatch (a ladder, west end of the Undercroft): a wide concrete maintenance tunnel lit only by warm bulbs
on poles and an oil-drum fire (the map is dark; the lamps and the fire light the ground and whoever stands by them). Three teepees of
sheet metal and tarp (the door flap is a road sign: HEARTHVALE 3 MILES), Tally's stall, crates of hay stencilled COW, 4-EYED (40), and
four-eyed cows (three to look at, plus Clover the calf once found). A north tunnel runs to a hatch ringed in teal paint, down to the Vats.
**The Discards.** Clones rejected for defects or escaped; they wear the faces of villagers from earlier iterations (the elder is Dunn's
grandad "a round or two back", the trader has Harl's chin, the kid Wick has Pip's ears). Elder Nine tells the Threshold Test from the
other side: a town raised from templates, the forest forbidden, whoever crossed was reset, thirty-seven times; some of Template B crossed
first every time ("you have the look about the eyes"). The four-eyed cows are the Curators' failed herd; Vet Hollis's "perfectly normal" was
a man who knew.
**Seven.** A junior Curator technician (exhibit care) who feeds the Discards and files no report. He typed the hero's name in console 1's
margin and wore the coin telescope's stand smooth, watching the Fields; he has named every iteration. He comes with you (`seven_met`):
he stands at the Vats' hatch and opens it with his hand, which logs him. Companion in the story only until a later area decides whether
the party grows to three in fights.
**Who knows what now.** You and Pip know the Discards are clones like you; that Hilde is in row nine of the Vats, "third tank from the
lit one"; that the Vats' hatch reads a Curator's hand and logs it, so the Curators will know. Not yet known: what the Vats hold besides
Hilde, what Captain Vess is for. Hilde is not rescued yet; the Vats are the next area.
**Running oddities (more).** The shop is a Discard's stall; the failed clones in the north tunnel were "sent down when they weren't
somebody"; the dark map is lit by lamps, so what stands in their light is lit (smoke test).

## Facts from chapter 12 (the Vats)

**The place.** Down the teal-ringed hatch: eight numbered rows of tanks, dark but for the tanks' own light, a terminal, a trolley of jars,
one tank broken from inside. A west and an east wing, each with a coolant valve on the wall. The shutter to row nine is in the east wing
and was locked because the hatch logged Seven's hand. Row nine: the bright tank (Subject 39, no name yet), Template P 39, Template B 39,
Mum's tank (third from the bright one), the reset terminal, a drain as wide as a cart, and a lift: VATS, ARCHIVE, SURFACE.
**Numbers.** Thirty-seven were reset before you; you are the thirty-eighth; iteration 39 is growing. All of them are still asleep.
**The Thirty-Seven.** Everyone who was reset was poured down row nine's drain and stayed there. It is beaten and gone back down; the water
runs clear.
**Hilde.** Free since `hilde_free`. Her reset stopped at 74 per cent: she lost the inn, the feast and how to make stew, not her family. She
knows Dad is dead (you told her). She walks with you from here on, in the story only.
**Who knows what now.** Hilde saw the Archive on the way down: Captain Vess showed her a room of shelves, "That's your husband, madam.
All of him." Seven says every Hearthvale is written down there. Not yet known: what the surface is.
**The dome from above** (the ring's window and telescope) is one valley that agrees with the signposts: the burnt town in the middle, the
river west, the Fields east, the hill north, the Wyrmwood south.

## Facts from chapter 13 (the Archive)

**The place.** Up the lift from row nine: rows of dark shelves holding glowing cubes. Each cube is a log, one day in one town. Some shelves
are empty. Three log readers on stands, two crates of logs by the south wall, a terminal (LOGS WATCHED: NONE), Dad's shelf with a gold
light, and a second lift, to the surface, that opens for a captain's badge.
**The Brams.** 1: one step into the forest. 19: cut the B in the Wyrmwood's dead tree. 37: reached the grey door, could not open it, said to
send the child next time. 38 is Dad, and he did.
**Captain Vess.** Burned every town. His reason: the first humans went everywhere and then were gone; the Curators stay and keep things.
Blue under a folded human face. Beaten, he leaves his badge on the floor and walks away between the shelves; alive.
**Who knows what now.** You have the badge and can Rewrite. Mum carries Dad's log in her apron pocket. Dad broke the blue jug.

## Facts from chapters 14 and 15 (the Surface, the Spire)

**The Surface.** Grey frost, ice, crystals and purple rocks under a violet sky with two moons. The hatch (over the Archive's lift) is in the
south-west, the dome of Hearthvale beside it, the Spire in the north-east. It is cold; nothing is said about the air.
**The first humans.** They left. The evidence: stones with two red handprints and an arrow pointing past the Spire at the hills, and boots left by
an open door with a note, SPARES. HELP YOURSELF. Nobody says how far they got.
**The Director.** Called "it". A very old, small Curator in a black coat and hood. Sent to find out what was wrong with humans; grows a
village and tells it to stay; has burned thirty-eight. Writes a schedule for each day. Only the Director can open the dome.
**Seven** has worked under the hatch for eleven years and had never been out.
**After the end.** The three endings don't change the saved world: the game stays in the hall with the Director on the step.

## How later scenes are written, and what they settled (Henry 2026-12-16)

Henry: the later areas' talk was a little messy; simpler reads better. Every scene from the Iron Door on: says where you are and what you
see in plain words; gives one fact at a time and says what it means for you; has Pip react once, as a friend would; ends on where to go
next. No riddles, no closing aphorisms, no joke on top of a joke.

- **You and Pip were grown in tanks**, with sixteen years of memories loaded. You woke on the morning of your naming. Seven has watched you since.
- **You are grown from Template B (Bram) and Template H (Hilde).** Dad "has been here every time" because they grow a Bram every time.
- **The test:** long ago humans left their caves and walked across the world. The Curators want to know why, and it frightens them. They
  grow a village, forbid the forest and see who leaves. Someone always has: thirty-seven towns, each burned and grown again.
- **Reset** means a memory wiped. Hilde is kept for that; everyone else is burned or poured away.
- **The Discards** are from earlier towns: grown wrong, or ran when theirs was burned. Elder Nine is from the ninth town, grown from the same
  Dunn as Farmer Dunn.
- **Seven** never wanted it burned. He feeds the Discards and doesn't write it down. Opening the hatch logs him, so he can't go back.

## Facts from the art review (2026-12-16)

Every cow has four eyes, two over two, and shows all four; the calf Clover (`undercroft/calf`) too. Whiskers has four ears: two
on top, two at the sides. Smith Harl's third arm is up, waving, in every direction. The cairn has two red handprints and
an arrow pointing right on its top stone. Cobb stands; Dad and the beaten Curator lie. The Director stands on a low
step (`dais`) and sits down on it. Captain Vess has burned the town thirty-eight times (this one too); thirty-seven towns came
before this one. Nobody in Hearthvale was ever a child: no log shows one. Until Dad has spoken nobody says Mum is alive.

**From the second review.** The burnt town is north of the Wyrmwood, the way you walk home. The Mayor's hall is the same picture
in both towns: not a mark on it. A wall of thorns (`thorn_wall`) stands across the Wyrmwood's trail until the Warden falls, then it
is gone. The Iron Door's clearing has the Wyrmwood's floor. The Boar Chief has a den and a square bed of straw. Elder
Nine is an old woman and has no beard. Mum and Seven wait by the Archive's lift until the third log, then stand near Captain
Vess. Captain Vess gives the town's guards their orders (the north road's guard says so). The big frost thing lies curled up
asleep before the Spire. The Director, beaten, is old and no taller than you. A purge closes the roads with smoke and
fire; the Fields and the hill past it are whole (the ring's window shows them).

**From the third review.** The Boar Chief, beaten, lies on its straw in front of its den. Rocks fill the mine's shaft
(`rockfall`) until you have dug down with Cobb's pick; the rails run up to them. Whoever sleeps in a tank looks like
themselves (their own picture behind the glass, eyes shut); the broken tank's glass lies on the floor before it. The
burnt town's three other roads end in fire and smoke (`road_fire`). Pip's house burnt is still Pip's house. The cairn
has a red hand on each of two stones and a red arrow painted on top; the arrow points past the Spire, which stands to
its right. The frost things have one eye. The logs say TOWN BURNED, and so does the Director.

**From the fourth review.** The big frost thing is one white-blue beast with horns, tusks and spikes, asleep and awake. No
copy of the hero is seen in the Vats before row nine's bright tank (the hall has Dunns, Brams and empty tanks). Dad's eyes
are shut once he has said his last words (`bram_still`). The lift to the surface stops behind a low metal door. Vess holds
his face at his side in the fight. Cobb stands; he doesn't sit. TURN BACK has a hand pointing north, to the town.

**From the fifth review.** The Iron Door stands open while the Curators are out (`door_open`) and shuts once they have
marched off. The ring's light strip is red (`alarm_light`) from the third console until the sentry falls. The way home from the
Iron Door is the trail west. Dad's gold log is the night of the Harvest Feast, just after you leave. Logs 9 and 22 end in
TOWN BURNED too. The standing stones are as tall as you. The burnt pond's water is black.

**From the sixth review.** Pip follows you from the east end of the street on, so you fight Pip by the dummy, you don't meet Pip
there. The spares in the Vats' hall are Dunn, Harl and Wenna; the only spare Dad is in row nine. The shutter doesn't move until
both valves are shut. The mine's notice hangs on the left lantern at its mouth. Dad's B is on a bare patch of the dead tree.
`carved_seen` and `viewer_seen` remember whether you looked at the B and the telescope.

**From the seventh look.** Ten rumps a season come out of the woods, from nine boars: the Chief's counts as two. Captain Vess is
first in line in the hidden ending. Pip's house is east of the square, not next door to yours.
