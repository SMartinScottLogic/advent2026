use regex::Regex;
use std::{
    collections::{HashMap, VecDeque},
    io::{BufRead, BufReader},
};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};
use utils::grid::Matrix;

pub type ResultType = u64;

#[derive(Debug, Default)]
pub struct Solution {
    rooms: HashMap<char, Room>,
}
impl Solution {
    fn add_room(&mut self, name: char, recursive: Matrix<char>, mundane: Matrix<char>) {
        self.rooms.insert(name, Room { recursive, mundane });
    }
}
#[derive(Debug)]
struct Room {
    mundane: Matrix<char>,
    recursive: Matrix<char>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

#[allow(unused_variables, unused_mut)]
impl<T: std::io::Read> TryFrom<BufReader<T>> for Solution {
    type Error = std::io::Error;

    fn try_from(reader: BufReader<T>) -> Result<Self, Self::Error> {
        let mut solution = Self::default();
        let name_r = Regex::new(r#"^Room \"(?<name>.)\":"#).unwrap();
        let lines = reader.lines().map_while(Result::ok).collect::<Vec<_>>();

        let mut room_name: char;
        let mut i = 0;

        while i < lines.len() {
            let line = lines[i].trim();

            if let Some(capture) = name_r.captures(line) {
                room_name = capture
                    .name("name")
                    .unwrap()
                    .as_str()
                    .chars()
                    .next()
                    .unwrap();
            } else {
                i += 1;
                continue;
            }
            let mut j = i + 1;
            while lines[j].trim().is_empty() {
                j += 1;
            }
            let n = lines[j].trim().len();
            let mut recursive = Matrix::new();
            for y in 0..n {
                for (x, c) in lines[j + y].chars().enumerate() {
                    recursive.set(x as isize, y as isize, c);
                }
            }
            j += n;
            while lines[j].trim().is_empty() {
                j += 1;
            }
            let mut mundane = Matrix::new();
            for y in 0..n {
                for (x, c) in lines[j + y].chars().enumerate() {
                    mundane.set(x as isize, y as isize, c);
                }
            }
            solution.add_room(room_name, recursive, mundane);
            j += n;
            i = j;
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        let mut current = HashMap::new();
        for (id, room) in &self.rooms {
            debug!(?id);
            current.insert(*id, RoomProcessing::new(room));
        }
        for _ in 0..=8 {
            let mut next = HashMap::new();
            for (id, room) in current.iter() {
                let r = room.recurse(&current);
                next.insert(*id, r);
            }
            current = next;
        }
        debug!(?current);

        let r = current
            .get(&'T')
            .expect("to find room T")
            .cost_rl
            .expect("To find a solution");

        Ok(r)
    }

    fn answer_part2(&self, _is_full: bool) -> Self::Result {
        // Implement for problem
        Ok(0)
    }
}

#[derive(Debug)]
struct RoomProcessing {
    recursive: Matrix<char>,
    cost_tr: Option<ResultType>,
    cost_tb: Option<ResultType>,
    cost_tl: Option<ResultType>,
    cost_rb: Option<ResultType>,
    cost_rl: Option<ResultType>,
    cost_bl: Option<ResultType>,
}
impl RoomProcessing {
    fn new(Room { mundane, recursive }: &Room) -> Self {
        let cost_grid = |start: (isize, isize)| {
            let mut distances: HashMap<(isize, isize), u64> = HashMap::new();
            let mut queue = VecDeque::new();
            debug!(?start);
            queue.push_back((start, 0u64));
            while let Some(((posx, posy), cost)) = queue.pop_front() {
                if *mundane.get(posx, posy).unwrap_or(&'#') == '#' {
                    continue;
                }
                let distance = distances.entry((posx, posy)).or_insert(u64::MAX);
                if *distance < cost {
                    continue;
                }
                *distance = cost;
                for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                    queue.push_back(((posx + dx, posy + dy), cost + 1));
                }
            }
            debug!(?distances);
            distances
        };
        let w = mundane.max_x();
        let h = mundane.max_y();
        let (top, right, bottom, left) = (
            (0..=w)
                .map(|x| (x, 0))
                .find(|(x, y)| *mundane.get(*x, *y).unwrap_or(&'#') == '.')
                .expect("To find an opening"),
            (0..=h)
                .map(|y| (w, y))
                .find(|(x, y)| *mundane.get(*x, *y).unwrap_or(&'#') == '.')
                .expect("To find an opening"),
            (0..=w)
                .map(|x| (x, h))
                .find(|(x, y)| *mundane.get(*x, *y).unwrap_or(&'#') == '.')
                .expect("To find an opening"),
            (0..=h)
                .map(|y| (0, y))
                .find(|(x, y)| *mundane.get(*x, *y).unwrap_or(&'#') == '.')
                .expect("To find an opening"),
        );
        let costs_from_top = cost_grid(top);
        let costs_from_right = cost_grid(right);
        Self {
            recursive: recursive.clone(),
            cost_tr: costs_from_top.get(&right).copied(),
            cost_tb: costs_from_top.get(&bottom).copied(),
            cost_tl: costs_from_top.get(&left).copied(),
            cost_rb: costs_from_right.get(&bottom).copied(),
            cost_rl: costs_from_right.get(&left).copied(),
            cost_bl: cost_grid(bottom).get(&left).copied(),
        }
    }

    fn rec_distances(
        &self,
        starts: impl IntoIterator<Item = (((isize, isize), Side), ResultType)>,
        others: &HashMap<char, Self>,
    ) -> HashMap<((isize, isize), Side), ResultType> {
        let mut distances = HashMap::new();
        let mut queue = VecDeque::new();

        queue.extend(starts);

        while let Some((((posx, posy), side), cost)) = queue.pop_front() {
            let Some(r) = self.recursive.get(posx, posy).and_then(|id| others.get(id)) else {
                continue;
            };
            if distances
                .get(&((posx, posy), side))
                .is_some_and(|old| *old < cost)
            {
                continue;
            }
            distances.insert(((posx, posy), side), cost);
            let (external, internal) = match side {
                Side::Top => (
                    ((posx, posy - 1), Side::Bottom),
                    [
                        (Side::Left, r.cost_tl),
                        (Side::Bottom, r.cost_tb),
                        (Side::Right, r.cost_tr),
                    ],
                ),
                Side::Right => (
                    ((posx + 1, posy), Side::Left),
                    [
                        (Side::Top, r.cost_tr),
                        (Side::Left, r.cost_rl),
                        (Side::Bottom, r.cost_rb),
                    ],
                ),
                Side::Bottom => (
                    ((posx, posy + 1), Side::Top),
                    [
                        (Side::Left, r.cost_bl),
                        (Side::Top, r.cost_tb),
                        (Side::Right, r.cost_rb),
                    ],
                ),
                Side::Left => (
                    ((posx - 1, posy), Side::Right),
                    [
                        (Side::Top, r.cost_tl),
                        (Side::Right, r.cost_rl),
                        (Side::Bottom, r.cost_bl),
                    ],
                ),
            };
            queue.push_back((external, cost + 1));
            for (s, c) in internal {
                if let Some(c) = c {
                    queue.push_back((((posx, posy), s), c + cost));
                }
            }
        }

        distances
    }

    fn recurse(&self, others: &HashMap<char, Self>) -> Self {
        let w = self.recursive.max_x();
        let h = self.recursive.max_y();

        let costs_from_top = self.rec_distances((0..=w).map(|x| (((x, 0), Side::Top), 0)), others);
        let costs_from_right =
            self.rec_distances((0..=h).map(|y| (((w, y), Side::Right), 0)), others);
        let costs_from_bottom =
            self.rec_distances((0..=w).map(|x| (((x, h), Side::Bottom), 0)), others);

        Self {
            recursive: self.recursive.clone(),
            cost_tr: (0..=h)
                .map(|y| ((w, y), Side::Right))
                .filter_map(|k| costs_from_top.get(&k).copied())
                .min(),
            cost_tb: (0..=w)
                .map(|x| ((x, h), Side::Bottom))
                .filter_map(|k| costs_from_top.get(&k).copied())
                .min(),
            cost_tl: (0..=h)
                .map(|y| ((0, y), Side::Left))
                .filter_map(|k| costs_from_top.get(&k).copied())
                .min(),
            cost_rb: (0..=w)
                .map(|x| ((x, h), Side::Bottom))
                .filter_map(|k| costs_from_right.get(&k).copied())
                .min(),
            cost_rl: (0..=h)
                .map(|y| ((0, y), Side::Left))
                .filter_map(|k| costs_from_right.get(&k).copied())
                .min(),
            cost_bl: (0..=h)
                .map(|y| ((0, y), Side::Left))
                .filter_map(|k| costs_from_bottom.get(&k).copied())
                .min(),
        }
    }
}
