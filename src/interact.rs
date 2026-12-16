//! What a tap is aimed at: a person to talk to, something to look at, a door or a foe. The hero walks there
//! and acts on arrival. Doors and foes also work by walking into them.

use crate::Mode;
use crate::battle::StartFight;
use crate::map::{CurrentMap, ExitSpot, Foe, GoTo, Npc, ThingSpot, face_towards};
use crate::nav::NavGrid;
use crate::player::{FEET, Player, Route};
use crate::story::Story;
use crate::talk::StartTalk;
use bevy::{ecs::system::SystemParam, prelude::*};

/// How close the hero must be to talk to someone or look at something.
pub const REACH: f32 = 30.0;
/// How close a tap on someone or something walks the hero (well inside `REACH`).
pub const NEAR: f32 = 22.0;
/// Stepping this close to a door goes through it.
pub const EXIT_RADIUS: f32 = 9.0;
/// A tap this far outside a picture still counts as on it.
const FINGER: f32 = 4.0;
/// Walks keep this far from doors they aren't going through.
pub const DOOR_KEEP: f32 = EXIT_RADIUS + 2.0;
/// Touching a foe starts its fight.
pub const FOE_RADIUS: f32 = 14.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    Person(Entity),
    Thing(Entity),
    Exit(Entity),
    Foe(Entity),
}

/// Where a tap was aimed, and the spot to walk to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goal {
    pub aim: Aim,
    pub at: Vec2,
}

#[derive(SystemParam)]
pub struct Targets<'w, 's> {
    story: Res<'w, Story>,
    people: Query<'w, 's, (Entity, &'static Npc)>,
    things: Query<'w, 's, (Entity, &'static ThingSpot)>,
    exits: Query<'w, 's, (Entity, &'static ExitSpot)>,
    foes: Query<'w, 's, (Entity, &'static Foe)>,
}

impl Targets<'_, '_> {
    /// Where the doors are, but for the one being walked to.
    pub fn doors_but(&self, goal: Option<Goal>) -> Vec<Vec2> {
        self.exits
            .iter()
            .filter(|(e, _)| goal.is_none_or(|g| g.aim != Aim::Exit(*e)))
            .map(|(_, x)| Vec2::new(x.exit.x, x.exit.y))
            .collect()
    }

    /// What's under a tap at `p` (world), nearest first. People and foes are hit anywhere on their sprite, with
    /// a little to spare for a finger; things on their sprite or close to their spot.
    pub fn pick(&self, p: Vec2) -> Option<Goal> {
        let body = |feet: Vec2| Rect::new(feet.x - 11.0, feet.y - 4.0, feet.x + 11.0, feet.y + 30.0);
        // somebody big (Old Snapper, the Director) is wider than a person: all of their picture counts
        let bulk = |feet: Vec2, width: f32| {
            let more = (width - 32.0).max(0.0);
            let b = body(feet);
            Rect::new(b.min.x - more / 2.0, b.min.y, b.max.x + more / 2.0, b.max.y + more / 2.0)
        };
        let middle = |feet: Vec2| (feet + Vec2::new(0.0, 12.0)).distance(p);
        let person = self
            .people
            .iter()
            .filter(|(_, n)| !Story::overlay(&n.name))
            .filter(|(_, n)| bulk(n.feet, n.width).contains(p))
            .min_by(|a, b| middle(a.1.feet).total_cmp(&middle(b.1.feet)));
        if let Some((e, n)) = person {
            return Some(Goal { aim: Aim::Person(e), at: n.feet });
        }
        let foe = self
            .foes
            .iter()
            .filter(|(_, f)| bulk(f.feet, f.width).contains(p))
            .min_by(|a, b| middle(a.1.feet).total_cmp(&middle(b.1.feet)));
        if let Some((e, f)) = foe {
            return Some(Goal { aim: Aim::Foe(e), at: f.feet });
        }
        // how well a tap fits a thing: 0 in the middle of its picture (or on its spot), 24 at the picture's edge, more on
        // the ground before it or a finger's width outside
        let fit = |t: &ThingSpot| -> Option<f32> {
            let spot = t.at.distance(p);
            let Some(r) = t.picture else {
                return (spot <= 24.0).then_some(spot);
            };
            if r.contains(p) {
                let off = (p - r.center()).abs() / r.half_size();
                return Some((24.0 * off.max_element()).min(spot));
            }
            let outside = r.inflate(FINGER).contains(p) || r.union_point(t.at).contains(p);
            (outside || spot <= 10.0).then(|| 24.0 + p.clamp(r.min, r.max).distance(p))
        };
        let thing = self
            .things
            .iter()
            .filter(|(_, t)| self.story.tappable(&t.name))
            .filter_map(|(e, t)| fit(t).map(|f| (e, t, f)))
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let look = thing.map(|(e, t, f)| {
            // something long (the ring's window) is looked at from the part of it that was tapped
            let at = match t.picture {
                Some(r) if r.width() > 160.0 => Vec2::new(p.x.clamp(r.min.x + 24.0, r.max.x - 24.0), t.at.y),
                _ => t.at,
            };
            (Goal { aim: Aim::Thing(e), at }, f)
        });
        if let Some((goal, _)) = look.filter(|(_, f)| *f <= 24.0) {
            return Some(goal);
        }
        for (e, x) in &self.exits {
            let spot = Vec2::new(x.exit.x, x.exit.y);
            if spot.distance(p) <= 16.0 || x.rect.is_some_and(|r| r.inflate(FINGER).contains(p)) {
                return Some(Goal { aim: Aim::Exit(e), at: spot });
            }
        }
        look.map(|(goal, _)| goal)
    }
}

pub struct InteractPlugin;

impl Plugin for InteractPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (arrive, step_on)
                .chain()
                .after(crate::player::Walked)
                .run_if(in_state(Mode::Explore)),
        );
    }
}

/// Act on what the hero walked up to.
#[allow(clippy::too_many_arguments)]
fn arrive(
    player: Single<(&Transform, &mut Route), With<Player>>,
    mut people: Query<(&Npc, &Children)>,
    mut bodies: Query<&mut Sprite, With<crate::map::Body>>,
    things: Query<&ThingSpot>,
    exits: Query<&ExitSpot>,
    foes: Query<&Foe>,
    asset_server: Res<AssetServer>,
    current: Res<CurrentMap>,
    mut talk: ResMut<StartTalk>,
    mut acts: Acts,
) {
    let (transform, mut route) = player.into_inner();
    let Some(goal) = route.goal else {
        return;
    };
    if !route.points.is_empty() {
        return;
    }
    let feet = transform.translation.truncate() + FEET;
    // a door the hero stands on is step_on's to open, and it needs the goal to know it was tapped
    if matches!(goal.aim, Aim::Exit(_)) && feet.distance(goal.at) <= EXIT_RADIUS {
        return;
    }
    route.goal = None;
    if feet.distance(goal.at) > REACH {
        return;
    }
    match goal.aim {
        Aim::Person(e) => {
            let Ok((npc, children)) = people.get_mut(e) else {
                return;
            };
            if let Some(turned) = face_towards(npc, feet) {
                for &c in children {
                    if let Ok(mut sprite) = bodies.get_mut(c) {
                        sprite.image = asset_server.load(turned.clone());
                    }
                }
            }
            talk.0.extend(acts.story.talk(&npc.name));
        }
        Aim::Thing(e) => {
            if let Ok(t) = things.get(e) {
                talk.0.extend(acts.story.look(&t.name, &current.name));
            }
        }
        Aim::Exit(e) => {
            if let Ok(x) = exits.get(e) {
                acts.go(x, feet, &mut talk);
            }
        }
        Aim::Foe(e) => {
            if let Ok(f) = foes.get(e) {
                acts.fight(&f.id);
            }
        }
    }
}

#[derive(SystemParam)]
pub struct Acts<'w> {
    story: Res<'w, Story>,
    goto: MessageWriter<'w, GoTo>,
    fight: MessageWriter<'w, StartFight>,
    nav: Res<'w, NavGrid>,
    current: Res<'w, CurrentMap>,
}

impl Acts<'_> {
    fn go(&mut self, x: &ExitSpot, feet: Vec2, talk: &mut StartTalk) -> Option<Vec2> {
        let closed = self.story.road_closed(&x.exit.door);
        if let (Some(arrive), None) = (x.exit.arrive, &closed) {
            // Hearthvale's roads and doors lead to the burnt town once the purge has come
            let to = self.story.destination(&x.exit.to);
            self.goto.write(GoTo {
                map: to.clone(),
                feet: Vec2::from_array(arrive),
            });
            talk.0.extend(self.story.arrive(&to, &x.exit.door));
            None
        } else {
            // a closed road: say why and step back towards the middle of the map
            talk.0.extend(closed.unwrap_or_default());
            let back = (self.current.size / 2.0 - feet).normalize_or_zero() * 24.0;
            let to = feet + back;
            Some(if self.nav.walkable(self.nav.cell_at(to)) { to } else { feet })
        }
    }

    fn fight(&mut self, id: &str) {
        // the battle plugin opens the screen itself; setting the mode too re-enters Battle and clears the fight
        self.fight.write(StartFight(id.to_string()));
    }
}

/// Whether a walk ending at `end` is a walk to the door at `door`.
fn heads_through(door: Vec2, end: Vec2) -> bool {
    door.distance(end) <= EXIT_RADIUS * 3.0
}

/// Walking onto a door goes through it; walking into a foe starts a fight.
fn step_on(
    player: Single<(&Transform, &mut Route), With<Player>>,
    exits: Query<(Entity, &ExitSpot)>,
    foes: Query<&Foe>,
    mut inside: Local<Option<Vec2>>,
    mut talk: ResMut<StartTalk>,
    mut acts: Acts,
) {
    let (transform, mut route) = player.into_inner();
    let feet = transform.translation.truncate() + FEET;
    if let Some(f) = foes.iter().find(|f| f.feet.distance(feet) <= FOE_RADIUS) {
        route.points.clear();
        route.goal = None;
        acts.fight(&f.id);
        return;
    }
    let here = exits
        .iter()
        .find(|(_, x)| Vec2::new(x.exit.x, x.exit.y).distance(feet) <= EXIT_RADIUS);
    let spot = here.map(|(_, x)| Vec2::new(x.exit.x, x.exit.y));
    // a tapped walk only goes through the door it was tapped to, not one it passes on the way
    let passing = |door: Vec2| route.points.last().is_some_and(|end| !heads_through(door, *end));
    // only on stepping in, so arriving next to a door (or being turned back) doesn't loop
    // (or on tapping the door already stood on: a hatch that opened under the hero's feet)
    let tapped = here.is_some_and(|(e, _)| route.points.is_empty() && route.goal.is_some_and(|g| g.aim == Aim::Exit(e)));
    if let Some((_, x)) = here
        && (tapped || *inside != spot && !passing(Vec2::new(x.exit.x, x.exit.y)))
    {
        route.goal = None;
        route.points.clear();
        if let Some(back) = acts.go(x, feet, &mut talk) {
            route.points = vec![back];
        }
    }
    *inside = spot;
}

#[cfg(test)]
mod tests {
    /// Entering Battle while already in it leaves and re-enters it, which runs the screen's `clear` and wipes the
    /// fight: so only the battle plugin may set the mode (a fight is started with `StartFight` alone).
    #[test]
    fn setting_battle_twice_runs_its_exit() {
        use bevy::state::app::StatesPlugin;
        #[derive(Resource, Default)]
        struct Exits(u32);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<Mode>()
            .init_resource::<Exits>()
            .add_systems(OnExit(Mode::Battle), |mut n: ResMut<Exits>| n.0 += 1);
        app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Battle);
        app.update();
        app.world_mut().resource_mut::<NextState<Mode>>().set(Mode::Battle);
        app.update();
        assert_eq!(app.world().resource::<Exits>().0, 1, "a second set(Battle) re-enters it");
    }

    use super::*;

    /// What a real tap gets, at every checkpoint of the story: the map is spawned as the game spawns it, and nine
    /// taps over each picture (a person, a foe, a thing to look at, a door) picks that one. Every tap bug Henry
    /// found by playing was one target's picture lying over another's, which the runner (it walks to spots) never sees.
    #[test]
    fn a_tap_on_a_picture_picks_what_it_shows() {
        use crate::{nav::NavGrid, runner::Run, story::Class};
        use bevy::ecs::system::SystemState;
        let mut wrong = std::collections::BTreeSet::new();
        for c in &Run::whole_story(Class::Mage).checkpoints {
            let (story, name) = (c.story.clone(), c.story.map.clone());
            let map = crate::map::get(&name);
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Image>().insert_resource(story.clone());
            let world = app.world_mut();
            let mut spawn = SystemState::<(Commands, Res<AssetServer>)>::new(world);
            {
                let (mut commands, assets) = spawn.get_mut(world).unwrap();
                let mut nav = NavGrid::for_size(Vec2::new(map.width, map.height));
                crate::map::objects::spawn(&mut commands, &assets, &mut nav, &name, map, &story);
            }
            spawn.apply(world);
            let mut state = SystemState::<(Targets, Query<&Npc>, Query<&Foe>, Query<&ThingSpot>, Query<&ExitSpot>)>::new(world);
            let (targets, npcs, foes, things, exits) = state.get(world).unwrap();
            let hit = |p: Vec2| match targets.pick(p).map(|g| g.aim) {
                Some(Aim::Person(e)) => format!("person {}", npcs.get(e).unwrap().name),
                Some(Aim::Foe(e)) => format!("foe {}", foes.get(e).unwrap().id),
                Some(Aim::Thing(e)) => format!("thing {}", things.get(e).unwrap().name),
                Some(Aim::Exit(e)) => format!("door {}", exits.get(e).unwrap().exit.door),
                None => "nothing".into(),
            };
            // the walking grid, as the game has it: a tap must also lead somewhere near enough to act (`arrive`)
            let mut nav = NavGrid::for_size(Vec2::new(map.width, map.height));
            crate::map::objects::block(map, &mut nav, &|who| story.present(&name, who));
            let from = Vec2::from_array(map.spawn);
            // tap nine points over a picture: most must get it (something standing before a corner of it may take one)
            let mut check = |r: Rect, want: String| {
                let mut got = vec![];
                for (i, j) in (0..9).map(|k| (k % 3, k / 3)) {
                    let p = r.min + r.size() * (Vec2::new(i as f32, j as f32) * 0.3 + 0.2);
                    let Some(goal) = targets.pick(p) else {
                        got.push("nothing".to_string());
                        continue;
                    };
                    let what = hit(p);
                    let near = nav.reach(from, goal.at, NEAR).is_some_and(|(c, _)| nav.centre(c).distance(goal.at) <= REACH);
                    if !near && !what.starts_with("door") {
                        wrong.insert(format!("{name} at {}: a tap on {what} at {p} walks nowhere near it", c.name));
                    }
                    got.push(what);
                }
                // (a foe standing in front of something is what you see, and what you tap)
                let ok = |g: &String| *g == want || want.starts_with("thing") && g.starts_with("foe");
                if got.iter().filter(|g| ok(g)).count() < 6 || !ok(&got[4]) {
                    wrong.insert(format!("{name} at {}: taps on {want} get {got:?}", c.name));
                }
            };
            let body = |feet: Vec2| Rect::new(feet.x - 9.0, feet.y, feet.x + 9.0, feet.y + 26.0);
            let spot = |at: Vec2| Rect::from_center_size(at, Vec2::splat(16.0));
            for n in npcs.iter().filter(|n| !Story::overlay(&n.name)) {
                check(body(n.feet), format!("person {}", n.name));
            }
            for f in &foes {
                check(body(f.feet), format!("foe {}", f.id));
            }
            for t in things.iter().filter(|t| story.tappable(&t.name)) {
                check(t.picture.unwrap_or(spot(t.at)), format!("thing {}", t.name));
            }
            for x in exits.iter().filter(|x| story.road_closed(&x.exit.door).is_none()) {
                check(x.rect.unwrap_or(spot(Vec2::new(x.exit.x, x.exit.y))), format!("door {}", x.exit.door));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.into_iter().collect::<Vec<_>>().join("\n"));
    }

    /// Every open door, at every checkpoint, goes through when its picture is tapped, also by a hero already standing on
    /// its spot (Henry 2026-12-16: the hatch opened under his feet, and taps on it did nothing).
    #[test]
    fn a_tap_on_an_open_door_goes_through() {
        use crate::{runner::Run, story::Class};
        use bevy::ecs::system::SystemState;
        #[derive(Resource, Default)]
        struct Went(Vec<String>);
        let mut tried = std::collections::BTreeSet::new();
        for c in &Run::whole_story(Class::Mage).checkpoints {
            let (story, name) = (c.story.clone(), c.story.map.clone());
            let map = crate::map::get(&name);
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .init_asset::<Image>()
                .insert_resource(story.clone())
                .insert_resource(CurrentMap { name: name.clone(), size: Vec2::new(map.width, map.height) })
                .init_resource::<StartTalk>()
                .init_resource::<Went>()
                .add_message::<GoTo>()
                .add_message::<StartFight>()
                .add_systems(Update, ((arrive, step_on).chain(), |mut m: MessageReader<GoTo>, mut w: ResMut<Went>| {
                    w.0.extend(m.read().map(|g| g.map.clone()));
                }).chain());
            let world = app.world_mut();
            let mut nav = NavGrid::for_size(Vec2::new(map.width, map.height));
            let mut spawn = SystemState::<(Commands, Res<AssetServer>)>::new(world);
            {
                let (mut commands, assets) = spawn.get_mut(world).unwrap();
                crate::map::objects::spawn(&mut commands, &assets, &mut nav, &name, map, &story);
            }
            spawn.apply(world);
            world.insert_resource(nav);
            // only the doors are on trial: a foe by one would start its fight
            let foes: Vec<Entity> = world.query_filtered::<Entity, With<Foe>>().iter(world).collect();
            foes.into_iter().for_each(|f| { world.despawn(f); });
            let hero = world.spawn((Player, Transform::default(), Route::default())).id();
            let doors: Vec<(Vec2, Vec2, String)> = world
                .query::<&ExitSpot>()
                .iter(world)
                .filter(|x| x.exit.arrive.is_some() && story.road_closed(&x.exit.door).is_none())
                .map(|x| {
                    let spot = Vec2::new(x.exit.x, x.exit.y);
                    (spot, x.rect.map_or(spot, |r| r.center()), x.exit.door.clone())
                })
                .collect();
            for (spot, tap, door) in doors {
                let stand = |app: &mut App, at: Vec2, goal| {
                    let mut e = app.world_mut().entity_mut(hero);
                    e.get_mut::<Transform>().unwrap().translation = (at - FEET).extend(0.0);
                    let mut r = e.get_mut::<Route>().unwrap();
                    r.points.clear();
                    r.goal = goal;
                    app.update();
                    std::mem::take(&mut app.world_mut().resource_mut::<Went>().0)
                };
                // off every door, then onto this one, then tap it while standing there
                stand(&mut app, Vec2::splat(-500.0), None);
                assert_eq!(stand(&mut app, spot, None).len(), 1, "{name} at {}: stepping onto {door}", c.name);
                assert_eq!(stand(&mut app, spot, None).len(), 0, "{name} at {}: {door} goes twice", c.name);
                let goal = {
                    let world = app.world_mut();
                    let mut s = SystemState::<Targets>::new(world);
                    s.get(world).unwrap().pick(tap)
                };
                assert!(matches!(goal.map(|g| g.aim), Some(Aim::Exit(_))), "{name} at {}: a tap on {door} gets {goal:?}", c.name);
                assert_eq!(stand(&mut app, spot, goal).len(), 1, "{name} at {}: a tap on {door} from its spot", c.name);
                tried.insert(door);
            }
        }
        for door in ["grey_door", "ring_door", "under_hatch", "vats_ladder", "row_nine", "archive_lift", "surface_lift", "spire_gate"] {
            assert!(tried.contains(door), "never tried {door}");
        }
    }

    /// Everything to look at can be tapped on its picture, not only on a small spot by it. These few are a place and not
    /// one object (a ring of mushrooms, the mill's wheel beside its door): a tap near their spot looks.
    #[test]
    fn everything_to_look_at_has_a_picture_to_tap() {
        const PLACES: &[&str] = &[
            "woods/den", "river/wheel", "mine/notice", "wyrmwood/mushroom_ring", "wyrmwood/mushroom_ring_east",
            "wyrmwood/stone_circle", "wyrmwood/tangle", "burning/hall_front", "mill/marks",
        ];
        let mut bare = vec![];
        for name in crate::map::MAP_NAMES {
            let map = crate::map::get(name);
            for t in &map.things {
                if crate::map::objects::picture_rect(map, &t.name, Vec2::new(t.x, t.y)).is_none()
                    && !PLACES.contains(&format!("{name}/{}", t.name).as_str())
                {
                    bare.push(format!("{name}/{}", t.name));
                }
            }
        }
        assert!(bare.is_empty(), "no picture to tap: {}", bare.join(", "));
    }

    #[test]
    fn a_walk_past_a_door_does_not_go_in() {
        // the inn to Pip at the east end passes the smithy door on the street
        let smithy = Vec2::new(784.0, 336.0);
        assert!(!heads_through(smithy, Vec2::new(896.0, 344.0)));
        assert!(heads_through(smithy, Vec2::new(784.0, 330.0)));
    }
}
