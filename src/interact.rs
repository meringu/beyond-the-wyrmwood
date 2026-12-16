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
        let middle = |feet: Vec2| (feet + Vec2::new(0.0, 12.0)).distance(p);
        let person = self
            .people
            .iter()
            .filter(|(_, n)| !Story::overlay(&n.name))
            .filter(|(_, n)| body(n.feet).contains(p))
            .min_by(|a, b| middle(a.1.feet).total_cmp(&middle(b.1.feet)));
        if let Some((e, n)) = person {
            return Some(Goal { aim: Aim::Person(e), at: n.feet });
        }
        let foe = self
            .foes
            .iter()
            .filter(|(_, f)| body(f.feet).contains(p))
            .min_by(|a, b| middle(a.1.feet).total_cmp(&middle(b.1.feet)));
        if let Some((e, f)) = foe {
            return Some(Goal { aim: Aim::Foe(e), at: f.feet });
        }
        let thing = self
            .things
            .iter()
            .filter(|(_, t)| self.story.tappable(&t.name))
            .filter(|(_, t)| t.rect.map_or(t.at.distance(p) <= 16.0, |r| r.contains(p) || t.at.distance(p) <= 10.0))
            .min_by(|a, b| a.1.at.distance(p).total_cmp(&b.1.at.distance(p)));
        if let Some((e, t)) = thing {
            return Some(Goal { aim: Aim::Thing(e), at: t.at });
        }
        for (e, x) in &self.exits {
            let spot = Vec2::new(x.exit.x, x.exit.y);
            if spot.distance(p) <= 16.0 || x.rect.is_some_and(|r| r.contains(p)) {
                return Some(Goal { aim: Aim::Exit(e), at: spot });
            }
        }
        None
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
    route.goal = None;
    let feet = transform.translation.truncate() + FEET;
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
            // a door the hero stands on is step_on's to open
            if let Ok(x) = exits.get(e)
                && Vec2::new(x.exit.x, x.exit.y).distance(feet) > EXIT_RADIUS
            {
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
    exits: Query<&ExitSpot>,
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
        .find(|x| Vec2::new(x.exit.x, x.exit.y).distance(feet) <= EXIT_RADIUS);
    let spot = here.map(|x| Vec2::new(x.exit.x, x.exit.y));
    // a tapped walk only goes through the door it was tapped to, not one it passes on the way
    let passing = |door: Vec2| route.points.last().is_some_and(|end| !heads_through(door, *end));
    // only on stepping in, so arriving next to a door (or being turned back) doesn't loop
    if spot.is_some() && *inside != spot && !passing(spot.unwrap()) {
        let x = here.unwrap();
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

    #[test]
    fn a_walk_past_a_door_does_not_go_in() {
        // the inn to Pip at the east end passes the smithy door on the street
        let smithy = Vec2::new(784.0, 336.0);
        assert!(!heads_through(smithy, Vec2::new(896.0, 344.0)));
        assert!(heads_through(smithy, Vec2::new(784.0, 330.0)));
    }
}
