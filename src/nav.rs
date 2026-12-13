//! The walking grid: 16 px cells, each walkable or blocked. Tapping somewhere walks the hero there along the
//! shortest path, as in the 2010 version.

use bevy::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub const CELL: f32 = 16.0;

#[derive(Resource, Clone)]
pub struct NavGrid {
    pub width: i32,
    pub height: i32,
    blocked: Vec<bool>,
}

pub type Cell = IVec2;

impl NavGrid {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            blocked: vec![false; (width * height) as usize],
        }
    }

    pub fn cell_at(&self, pos: Vec2) -> Cell {
        (pos / CELL).floor().as_ivec2()
    }

    pub fn centre(&self, cell: Cell) -> Vec2 {
        (cell.as_vec2() + 0.5) * CELL
    }

    fn index(&self, cell: Cell) -> Option<usize> {
        (cell.x >= 0 && cell.y >= 0 && cell.x < self.width && cell.y < self.height)
            .then(|| (cell.y * self.width + cell.x) as usize)
    }

    pub fn walkable(&self, cell: Cell) -> bool {
        self.index(cell).is_some_and(|i| !self.blocked[i])
    }

    /// Block every cell a rectangle (world units, centre and half size) touches.
    pub fn block_rect(&mut self, centre: Vec2, half: Vec2) {
        let min = self.cell_at(centre - half + 0.01);
        let max = self.cell_at(centre + half - 0.01);
        for y in min.y..=max.y {
            for x in min.x..=max.x {
                if let Some(i) = self.index(IVec2::new(x, y)) {
                    self.blocked[i] = true;
                }
            }
        }
    }

    /// The walkable cell closest to `cell`, searching outwards ring by ring.
    pub fn nearest_walkable(&self, cell: Cell) -> Option<Cell> {
        if self.walkable(cell) {
            return Some(cell);
        }
        for r in 1..self.width.max(self.height) {
            let mut best: Option<(i32, Cell)> = None;
            for y in -r..=r {
                for x in -r..=r {
                    if x.abs() != r && y.abs() != r {
                        continue;
                    }
                    let c = cell + IVec2::new(x, y);
                    let d = x * x + y * y;
                    if self.walkable(c) && best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, c));
                    }
                }
            }
            if let Some((_, c)) = best {
                return Some(c);
            }
        }
        None
    }

    /// Shortest path of cells from `start` to `goal` (both included), moving in 8 directions without
    /// cutting the corners of blocked cells.
    pub fn path(&self, start: Cell, goal: Cell) -> Option<Vec<Cell>> {
        let (si, gi) = (self.index(start)?, self.index(goal)?);
        if !self.walkable(goal) {
            return None;
        }
        // costs in tenths of a cell: 10 straight, 14 diagonal
        let heuristic = |c: Cell| {
            let d = (c - goal).abs();
            10 * d.x.max(d.y) + 4 * d.x.min(d.y)
        };
        let mut cost = vec![i32::MAX; self.blocked.len()];
        let mut from = vec![usize::MAX; self.blocked.len()];
        let mut open = BinaryHeap::new();
        cost[si] = 0;
        open.push(Reverse((heuristic(start), si)));
        while let Some(Reverse((_, i))) = open.pop() {
            if i == gi {
                let mut path = vec![goal];
                let mut at = gi;
                while at != si {
                    at = from[at];
                    path.push(IVec2::new(at as i32 % self.width, at as i32 / self.width));
                }
                path.reverse();
                return Some(path);
            }
            let here = IVec2::new(i as i32 % self.width, i as i32 / self.width);
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let next = here + IVec2::new(dx, dy);
                if !self.walkable(next) {
                    continue;
                }
                let diagonal = dx != 0 && dy != 0;
                if diagonal
                    && !(self.walkable(here + IVec2::new(dx, 0))
                        && self.walkable(here + IVec2::new(0, dy)))
                {
                    continue;
                }
                let n = self.index(next).unwrap();
                let c = cost[i] + if diagonal { 14 } else { 10 };
                if c < cost[n] {
                    cost[n] = c;
                    from[n] = i;
                    open.push(Reverse((c + heuristic(next), n)));
                }
            }
        }
        None
    }

    /// Whether a body of radius `radius` can walk in a straight line from `a` to `b`.
    pub fn clear_line(&self, a: Vec2, b: Vec2, radius: f32) -> bool {
        let steps = (a.distance(b) / 4.0).ceil().max(1.0) as i32;
        (0..=steps).all(|s| {
            let p = a.lerp(b, s as f32 / steps as f32);
            [
                Vec2::ZERO,
                Vec2::new(radius, radius),
                Vec2::new(-radius, radius),
                Vec2::new(radius, -radius),
                Vec2::new(-radius, -radius),
            ]
            .iter()
            .all(|o| self.walkable(self.cell_at(p + *o)))
        })
    }

    /// World-space waypoints from `from` to the walkable spot nearest `to`, with corners cut where the
    /// straight line is clear. Empty if there is no way there.
    pub fn route(&self, from: Vec2, to: Vec2, radius: f32) -> Vec<Vec2> {
        let start = self.nearest_walkable(self.cell_at(from));
        let goal = self.nearest_walkable(self.cell_at(to));
        let (Some(start), Some(goal)) = (start, goal) else {
            return vec![];
        };
        let Some(cells) = self.path(start, goal) else {
            return vec![];
        };
        let end = if self.cell_at(to) == goal {
            to
        } else {
            self.centre(goal)
        };
        let mut points: Vec<Vec2> = cells.iter().map(|c| self.centre(*c)).collect();
        *points.last_mut().unwrap() = end;
        // string-pull: from each point, jump to the furthest point still in a clear line
        let mut route = vec![];
        let mut at = from;
        let mut i = 0;
        while i < points.len() {
            let mut j = points.len() - 1;
            while j > i && !self.clear_line(at, points[j], radius) {
                j -= 1;
            }
            at = points[j];
            route.push(at);
            i = j + 1;
        }
        route
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(rows: &[&str]) -> NavGrid {
        // rows are written top-down; y grows upwards in the world
        let h = rows.len() as i32;
        let mut g = NavGrid::new(rows[0].len() as i32, h);
        for (r, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch == '#' {
                    let c = IVec2::new(x as i32, h - 1 - r as i32);
                    g.block_rect(g.centre(c), Vec2::splat(CELL / 2.0));
                }
            }
        }
        g
    }

    #[test]
    fn path_goes_around_a_wall() {
        let g = grid(&["....", ".##.", ".#..", "...."]);
        let path = g.path(IVec2::new(0, 0), IVec2::new(2, 1)).unwrap();
        assert_eq!(path.first(), Some(&IVec2::new(0, 0)));
        assert_eq!(path.last(), Some(&IVec2::new(2, 1)));
        assert_eq!(path.len(), 4);
        assert!(path.iter().all(|c| g.walkable(*c)));
        // no step jumps more than one cell
        assert!(
            path.windows(2)
                .all(|w| (w[1] - w[0]).abs().max_element() == 1)
        );
    }

    #[test]
    fn no_corner_cutting() {
        let g = grid(&[".#", "#."]);
        assert_eq!(g.path(IVec2::new(0, 1), IVec2::new(1, 0)), None);
    }

    #[test]
    fn tapping_a_wall_walks_next_to_it() {
        let g = grid(&["....", ".##.", "....", "...."]);
        let target = g.centre(IVec2::new(1, 2));
        let route = g.route(g.centre(IVec2::new(0, 0)), target, 6.0);
        let end = *route.last().unwrap();
        assert!(g.walkable(g.cell_at(end)));
        assert!(end.distance(target) <= CELL * 1.5);
    }

    #[test]
    fn open_ground_is_one_straight_line() {
        let g = NavGrid::new(10, 10);
        let route = g.route(Vec2::new(8.0, 8.0), Vec2::new(150.0, 100.0), 6.0);
        assert_eq!(route, vec![Vec2::new(150.0, 100.0)]);
    }

    #[test]
    fn every_route_leg_is_clear() {
        let g = grid(&[
            "..........",
            "..#####...",
            "......#...",
            "..###.#...",
            "....#.....",
            "..........",
        ]);
        let route = g.route(g.centre(IVec2::new(0, 0)), g.centre(IVec2::new(5, 3)), 6.0);
        assert!(!route.is_empty());
        let mut at = g.centre(IVec2::new(0, 0));
        for p in route {
            assert!(g.clear_line(at, p, 6.0), "{at} -> {p}");
            at = p;
        }
    }
}
