use std::{
    collections::HashSet,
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
        let mut resolved = resolve_certainty(&self.positions);
        let total = resolved.sparse_iter().filter(|&(_, &c)| c != '#').count();
        walk(&mut resolved, 0, 0, total);
        //resolved.display();
        let total_cost = calculate_cost(&resolved);
        Ok(total_cost)
    }
}

fn walk(grid: &mut Matrix<char>, cx: isize, cy: isize, total: usize) -> bool {
    let width = grid.max_x() + 1;
    let height = grid.max_y() + 1;
    let mut x = cx;
    let mut y = cy;
    loop {
        if y == height {
            let start = grid.sparse_iter().find(|(_, &c)| c != '#').unwrap().0;
            debug!(?start, "end");
            //grid.display();
            return loop_length(grid, start.0, start.1, total) == Some(total);
        }
        if *grid.get(x, y).unwrap_or(&'#') == '.' {
            break;
        }
        x += 1;
        if x == width {
            x = 0;
            y += 1;
        }
    }

    let (nx, ny) = if x + 1 == width {
        (0, y + 1)
    } else {
        (x + 1, y)
    };
    for s in ['-', '|', 'F', '7', 'L', 'J'] {
        if !fits(grid, x, y, s) {
            continue;
        }
        debug!("Candidate '{}' @ ({},{})", s, x, y);
        grid.set(x, y, s);

        let closed_too_early = match loop_length(grid, x, y, total) {
            Some(length) => length < total,
            None => false,
        };
        if !closed_too_early && walk(grid, nx, ny, total) {
            debug!(x, y, "good");
            return true;
        }
    }
    debug!(x, y, "unroll");
    grid.set(x, y, '.');
    false
}

fn fits(grid: &Matrix<char>, x: isize, y: isize, s: char) -> bool {
    // Must be consistent with ALL neighbours
    // Up
    let (nx, ny) = (x, y - 1);
    let n = *grid.get(nx, ny).unwrap_or(&'#');
    if s == '|' || s == 'L' || s == 'J' {
        if n == '#' {
            return false;
        }
        if n == '-' || n == 'L' || n == 'J' {
            return false;
        }
    } else {
        if n == '|' || n == 'F' || n == '7' {
            return false;
        }
    }
    // Down
    let (nx, ny) = (x, y + 1);
    let n = *grid.get(nx, ny).unwrap_or(&'#');
    if s == '|' || s == 'F' || s == '7' {
        if n == '#' {
            return false;
        }
        if n == '-' || n == 'F' || n == '7' {
            return false;
        }
    } else {
        if n == '|' || n == 'L' || n == 'J' {
            return false;
        }
    }
    // Left
    let (nx, ny) = (x - 1, y);
    let n = *grid.get(nx, ny).unwrap_or(&'#');
    if s == '-' || s == '7' || s == 'J' {
        if n == '#' {
            return false;
        }
        if n == '|' || n == '7' || n == 'J' {
            return false;
        }
    } else {
        if n == '-' || n == 'F' || n == 'L' {
            return false;
        }
    }
    // Right
    let (nx, ny) = (x + 1, y);
    let n = *grid.get(nx, ny).unwrap_or(&'#');
    if s == '-' || s == 'F' || s == 'L' {
        if n == '#' {
            return false;
        }
        if n == '|' || n == 'F' || n == 'L' {
            return false;
        }
    } else {
        if n == '-' || n == '7' || n == 'J' {
            return false;
        }
    }
    // Consistent
    true
}

fn loop_length(grid: &Matrix<char>, x: isize, y: isize, total: usize) -> Option<usize> {
    let mut px = x;
    let mut py = y;

    let mut seen = HashSet::new();

    let (mut cx, mut cy) = match *grid.get(px, py)? {
        '.' => return None,
        '#' => return None,
        '-' => (px + 1, py),
        '|' => (px, py + 1),
        'F' => (px + 1, py),
        '7' => (px, py + 1),
        'L' => (px + 1, py),
        'J' => (px - 1, py),
        _ => panic!(),
    };

    seen.insert((px, py));
    seen.insert((cx, cy));

    let mut length = 1;

    loop {
        let c = *grid.get(cx, cy)?;
        let (nx, ny) = match c {
            '.' | '#' => vec![],
            '-' => vec![(cx + 1, cy), (cx - 1, cy)],
            '|' => vec![(cx, cy + 1), (cx, cy - 1)],
            'F' => vec![(cx + 1, cy), (cx, cy + 1)],
            '7' => vec![(cx, cy + 1), (cx - 1, cy)],
            'L' => vec![(cx + 1, cy), (cx, cy - 1)],
            'J' => vec![(cx - 1, cy), (cx, cy - 1)],
            _ => panic!(),
        }
        .into_iter()
        .find(|(tx, ty)| *tx != px || *ty != py)?;
        debug!("({},{})->({},{}) | {}", cx, cy, nx, ny, c);
        px = cx;
        py = cy;
        cx = nx;
        cy = ny;
        seen.insert((cx, cy));
        length += 1;
        if cx == x && cy == y {
            debug!(length, ?seen, "loop");
            //grid.display();
            return Some(length);
        }
        if length > total {
            debug!(length, seen = seen.len(), "excessive loop");
            //grid.display();
            return None;
        }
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
                debug!(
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
        debug!("Next loop");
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
    //grid.display();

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
