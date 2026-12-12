use std::{
    collections::{HashSet, VecDeque},
    io::{BufRead, BufReader},
};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};
use utils::grid::Matrix;

pub type ResultType = u64;

#[derive(Debug, Default)]
pub struct Solution {
    positions: Matrix<char>,
}
impl Solution {
    fn set_position(&mut self, x: usize, y: usize, c: char) {
        self.positions.set(x as isize, y as isize, c);
    }
}

#[allow(unused_variables, unused_mut)]
impl<T: std::io::Read> TryFrom<BufReader<T>> for Solution {
    type Error = std::io::Error;

    fn try_from(reader: BufReader<T>) -> Result<Self, Self::Error> {
        let mut solution = Self::default();
        for (y, line) in reader.lines().map_while(Result::ok).enumerate() {
            for (x, c) in line.chars().enumerate() {
                solution.set_position(x, y, c);
            }
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        let resolved = resolve_certainty(&self.positions);
        let total_cost = calculate_cost(&resolved);
        Ok(total_cost)
    }

    fn answer_part2(&self, _is_full: bool) -> Self::Result {
        let total_cost = 0;
        Ok(total_cost)
    }
}

fn resolve_certainty(grid: &Matrix<char>) -> Matrix<char> {
    let mut resolved = grid.clone();
    let mut changed;
    loop {
        changed = false;
        let mut next_resolved = resolved.clone();
        for ((tx, ty), tc) in resolved.sparse_iter() {
            if *tc != '.' {
                continue;
            }
            let (connect_up, connect_down, connect_left, connect_right) =
                permitted(&resolved, *tx, *ty);
            if let Some(c) = match (connect_up, connect_down, connect_right, connect_left) {
                //(connect_up, connect_down, connect_right, connect_left)
                (None, None, None, None) => None, // 4 possibles
                (None, None, None, Some(false)) => None, // 3 possibles
                (None, None, None, Some(true)) => None, // 4 possibles
                (None, None, Some(false), None) => None, // 3 possibles
                (None, None, Some(false), Some(false)) => Some('|'), // 2 possibles, 0 certain
                (None, None, Some(false), Some(true)) => None, // 3 possibles
                (None, None, Some(true), None) => None, // 4 possibles
                (None, None, Some(true), Some(false)) => None, // 3 possibles
                (None, None, Some(true), Some(true)) => Some('-'), // 4 possible, 2 certain
                (None, Some(false), None, None) => None, // 3 possible, 0 certain
                (None, Some(false), None, Some(false)) => Some('L'), // 2 possible, 0 certain
                (None, Some(false), None, Some(true)) => None, // 3 possible, 1 certain
                (None, Some(false), Some(false), None) => Some('J'), // 2 possible, 0 certain
                (None, Some(false), Some(false), Some(false)) => None, // 1 possible, 0 certain
                (None, Some(false), Some(false), Some(true)) => Some('J'), // 2 possible, 1 certain
                (None, Some(false), Some(true), None) => None, // 3 possible, 1 certain
                (None, Some(false), Some(true), Some(false)) => Some('L'), // 2 possible, 1 certain
                (None, Some(false), Some(true), Some(true)) => Some('-'), // 3 possible, 2 certain
                (None, Some(true), None, None) => None, // 4 possible, 1 certain
                (None, Some(true), None, Some(false)) => None, // 3 possible, 1 certain
                (None, Some(true), None, Some(true)) => Some('7'), // 4 possible, 2 certain
                (None, Some(true), Some(false), None) => None, // 3 possible, 1 certain
                (None, Some(true), Some(false), Some(false)) => Some('|'), // 2 possible, 1 certain
                (None, Some(true), Some(false), Some(true)) => Some('7'), // 3 possible, 2 certain
                (None, Some(true), Some(true), None) => Some('F'), // 4 possible, 2 certain
                (None, Some(true), Some(true), Some(false)) => Some('F'), // 3 possible, 2 certain
                (None, Some(true), Some(true), Some(true)) => None, // 4 possible, 3 certain

                //(connect_up, connect_down, connect_right, connect_left)
                (Some(false), None, None, None) => None, // 3 possible, 0 certain
                (Some(false), None, None, Some(false)) => Some('F'), // 2 possible, 0 certain
                (Some(false), None, None, Some(true)) => None, // 3 possible, 1 certain
                (Some(false), None, Some(false), None) => Some('7'), // 2 possible, 0 certain
                (Some(false), None, Some(false), Some(false)) => None, // 1 possible, 0 certain
                (Some(false), None, Some(false), Some(true)) => Some('7'), // 2 possible, 1 certain
                (Some(false), None, Some(true), None) => None, // 3 possible, 1 certain
                (Some(false), None, Some(true), Some(false)) => Some('F'), // 2 possible, 1 certain
                (Some(false), None, Some(true), Some(true)) => Some('-'), // 3 possible, 2 certain
                (Some(false), Some(false), None, None) => Some('-'), // 2 possible, 0 certain
                (Some(false), Some(false), None, Some(false)) => None, // 1 possible, 0 certain
                (Some(false), Some(false), None, Some(true)) => Some('-'), // 2 possible, 1 certain
                (Some(false), Some(false), Some(false), None) => None, // 1 possible, 0 certain
                (Some(false), Some(false), Some(false), Some(false)) => None, // 0 possible, 0 certain
                (Some(false), Some(false), Some(false), Some(true)) => None, // 1 possible, 1 certain
                (Some(false), Some(false), Some(true), None) => Some('-'), // 2 possible, 1 certain
                (Some(false), Some(false), Some(true), Some(false)) => None, // 1 possible, 1 certain
                (Some(false), Some(false), Some(true), Some(true)) => Some('-'), // 2 possible, 2 certain
                (Some(false), Some(true), None, None) => None, // 3 possible, 1 certain
                (Some(false), Some(true), None, Some(false)) => Some('F'), // 2 possible, 1 certain
                (Some(false), Some(true), None, Some(true)) => Some('7'), // 3 possible, 2 certain
                (Some(false), Some(true), Some(false), None) => Some('7'), // 2 possible, 1 certain
                (Some(false), Some(true), Some(false), Some(false)) => None, // 1 possible, 1 certain
                (Some(false), Some(true), Some(false), Some(true)) => Some('7'), // 2 possible, 2 certain
                (Some(false), Some(true), Some(true), None) => Some('F'), // 3 possible, 2 certain
                (Some(false), Some(true), Some(true), Some(false)) => Some('F'), // 2 possible, 2 certain
                (Some(false), Some(true), Some(true), Some(true)) => None, // 3 possible, 3 certain

                //(connect_up, connect_down, connect_right, connect_left)
                (Some(true), None, None, None) => None, // 4 possible, 1 certain
                (Some(true), None, None, Some(false)) => None, // 3 possible, 1 certain
                (Some(true), None, None, Some(true)) => Some('J'), // 4 possible, 2 certain
                (Some(true), None, Some(false), None) => None, // 3 possible, 1 certain
                (Some(true), None, Some(false), Some(false)) => Some('|'), // 2 possible, 1 certain
                (Some(true), None, Some(false), Some(true)) => Some('J'), // 3 possible, 2 certain
                (Some(true), None, Some(true), None) => Some('L'), // 4 possible, 2 certain
                (Some(true), None, Some(true), Some(false)) => Some('L'), // 3 possible, 2 certain
                (Some(true), None, Some(true), Some(true)) => None, // 4 possible, 3 certain
                (Some(true), Some(false), None, None) => None, // 3 possible, 1 certain
                (Some(true), Some(false), None, Some(false)) => Some('L'), // 2 possible, 1 certain
                (Some(true), Some(false), None, Some(true)) => Some('J'), // 3 possible, 2 certain
                (Some(true), Some(false), Some(false), None) => Some('J'), // 2 possible, 1 certain
                (Some(true), Some(false), Some(false), Some(false)) => None, // 1 possible, 1 certain
                (Some(true), Some(false), Some(false), Some(true)) => Some('J'), // 2 possible, 2 certain
                (Some(true), Some(false), Some(true), None) => Some('L'), // 3 possible, 2 certain
                (Some(true), Some(false), Some(true), Some(false)) => Some('L'), // 2 possible, 2 certain
                (Some(true), Some(false), Some(true), Some(true)) => None, // 3 possible, 3 certain
                (Some(true), Some(true), None, None) => Some('|'),         // 4 possible, 2 certain
                (Some(true), Some(true), None, Some(false)) => Some('|'),  // 3 possible, 2 certain
                (Some(true), Some(true), None, Some(true)) => None,        // 4 possible, 3 certain
                (Some(true), Some(true), Some(false), None) => Some('|'),  // 3 possible, 2 certain
                (Some(true), Some(true), Some(false), Some(false)) => Some('|'), // 2 possible, 2 certain
                (Some(true), Some(true), Some(false), Some(true)) => None, // 3 possible, 3 certain
                (Some(true), Some(true), Some(true), None) => None,        // 4 possible, 3 certain
                (Some(true), Some(true), Some(true), Some(false)) => None, // 3 possible, 3 certain
                (Some(true), Some(true), Some(true), Some(true)) => None,  // 4 possible, 4 certain
            } {
                info!(
                    ?tx,
                    ?ty,
                    ?connect_up,
                    ?connect_down,
                    ?connect_right,
                    ?connect_left,
                    ?c
                );
                next_resolved.set(*tx, *ty, c);
                changed = true;
            }
        }
        if !changed {
            break resolved;
        }
        resolved = next_resolved;
        info!("Next loop");
    }
}

fn permitted(
    resolved: &Matrix<char>,
    tx: isize,
    ty: isize,
) -> (Option<bool>, Option<bool>, Option<bool>, Option<bool>) {
    let connect_up = match resolved.get(tx, ty - 1).unwrap_or(&'#') {
        '#' => Some(false),
        '.' => None,
        '|' => Some(true),
        '-' => Some(false),
        'F' => Some(true),
        '7' => Some(true),
        'L' => Some(false),
        'J' => Some(false),
        c => panic!("unexpected tile: {}", c),
    };
    let connect_down = match resolved.get(tx, ty + 1).unwrap_or(&'#') {
        '#' => Some(false),
        '.' => None,
        '|' => Some(true),
        '-' => Some(false),
        'F' => Some(false),
        '7' => Some(false),
        'L' => Some(true),
        'J' => Some(true),
        c => panic!("unexpected tile: {}", c),
    };
    let connect_right = match resolved.get(tx + 1, ty).unwrap_or(&'#') {
        '#' => Some(false),
        '.' => None,
        '|' => Some(false),
        '-' => Some(true),
        'F' => Some(false),
        '7' => Some(true),
        'L' => Some(false),
        'J' => Some(true),
        c => panic!("unexpected tile: {}", c),
    };
    let connect_left = match resolved.get(tx - 1, ty).unwrap_or(&'#') {
        '#' => Some(false),
        '.' => None,
        '|' => Some(false),
        '-' => Some(true),
        'F' => Some(true),
        '7' => Some(false),
        'L' => Some(true),
        'J' => Some(false),
        c => panic!("unexpected tile: {}", c),
    };
    (connect_up, connect_down, connect_left, connect_right)
}

fn calculate_cost(grid: &Matrix<char>) -> ResultType {
    grid.display();

    let mut total_cost = 0 as ResultType;
    for ((x, y), c) in grid.sparse_iter() {
        let base_cost = match c {
            '|' => 2,
            '-' => 3,
            'F' => 5,
            '7' => 7,
            'L' => 11,
            'J' => 13,
            _ => 0,
        };
        let position_factor = 1 + y + (1000 * x);
        total_cost += (position_factor * base_cost) as ResultType;
    }
    total_cost
}
