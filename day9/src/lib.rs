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
        let resolved = resolve_global_loop(&self.positions);
        let total_cost = calculate_cost(&resolved);
        // Implement for problem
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

fn resolve_permitted(grid: &Matrix<char>, tx: isize, ty: isize) -> Vec<char> {
    assert_eq!(Some(&'.'), grid.get(tx, ty));
            let (connect_up, connect_down, connect_left, connect_right) =
                permitted(&grid, tx, ty);
            let mut permitted = HashSet::new();
            permitted.insert('-');
            permitted.insert('|');
            permitted.insert('F');
            permitted.insert('7');
            permitted.insert('L');
            permitted.insert('J');

            if matches!(connect_up, Some(false)) {
                permitted.remove(&'|');
                permitted.remove(&'L');
                permitted.remove(&'J');
            }
            if matches!(connect_up, Some(true)) {
                permitted.remove(&'-');
                permitted.remove(&'7');
                permitted.remove(&'F');
            }
            if matches!(connect_down, Some(false)) {
                permitted.remove(&'|');
                permitted.remove(&'F');
                permitted.remove(&'7');
            }
            if matches!(connect_down, Some(true)) {
                permitted.remove(&'-');
                permitted.remove(&'L');
                permitted.remove(&'J');
            }
            if matches!(connect_left, Some(false)) {
                permitted.remove(&'-');
                permitted.remove(&'7');
                permitted.remove(&'J');
            }
            if matches!(connect_left, Some(true)) {
                permitted.remove(&'|');
                permitted.remove(&'F');
                permitted.remove(&'L');
            }
            if matches!(connect_right, Some(false)) {
                permitted.remove(&'-');
                permitted.remove(&'F');
                permitted.remove(&'L');
            }
            if matches!(connect_right, Some(true)) {
                permitted.remove(&'|');
                permitted.remove(&'7');
                permitted.remove(&'J');
            }

            if tx == 1 && ty == 0 && permitted.contains(&'F'){
                info!(?connect_up, ?connect_down, ?connect_left, ?connect_right, ?permitted);
            }

            permitted.into_iter().collect()
}

fn resolve_global_loop(grid: &Matrix<char>) -> Matrix<char> {
    let mut grid = grid.clone();

    let mut unknowns = grid
        .sparse_iter()
        .filter(|(pos, c)| **c == '.')
        .map(|(pos, _)| pos)
        .cloned()
        .collect::<Vec<_>>();
    info!(unknowns = unknowns.len());

    let final_grid = search(&mut grid, &unknowns).unwrap();
    final_grid
}

fn search(grid: &mut Matrix<char>, unknowns: &Vec<(isize, isize)>) -> Option<Matrix<char>> {
    let mut unknowns = unknowns.clone();
    match unknowns.pop() {
        // No cells unassigned
        None => {
            // Evaluate solution - if all cells either '#' or in loop, return success
            // Otherwise failure
            match has_loop(grid, 0, 0) {
                (true, l) => {
                    let desired = grid.sparse_iter().filter(|(_p, c)| **c != '#').count();
                    debug!(l = l.len(), desired, "loop");
                    for (pos, c) in grid.sparse_iter() {
                        if *c != '#' && !l.contains(pos) {
                            return None;
                        }
                    }
                    Some(grid.clone())
                }
                _ => None,
            }
        }
        Some((cx, cy)) => {
            // 1. Work out possible cell orientations
            let p = resolve_permitted(grid, cx, cy);
            let (connect_up, connect_down, connect_left, connect_right) = permitted(&grid, cx, cy);
            let connect_up = connect_up.unwrap_or(true);
            let connect_down = connect_down.unwrap_or(true);
            let connect_left = connect_left.unwrap_or(true);
            let connect_right = connect_right.unwrap_or(true);
            let mut p = Vec::new();
            if connect_up && connect_down {
                p.push('|');
            }
            if connect_up && connect_left {
                p.push('J');
            }
            if connect_up && connect_right {
                p.push('L');
            }
            if (connect_down && connect_left) {
                p.push('7');
            }
            if (connect_down && connect_right) {
                p.push('F');
            }
            if (connect_left && connect_right) {
                p.push('-');
            }
            // 2. Try them all - early exit if search returns found
            for c in p {
                grid.set(cx, cy, c);
                if let Some(r) = search(grid, &unknowns) {
                    return Some(r);
                }
            }
            // 3. Otherwise, set cell back to '.' and return None (upstream must have at least one issue)
            grid.set(cx, cy, '.');
            None
        }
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

fn has_loop(grid: &Matrix<char>, sx: isize, sy: isize) -> (bool, HashSet<(isize, isize)>) {
    let mut seen = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((sx, sy));
    while let Some((cx, cy)) = queue.pop_front() {
        if !seen.insert((cx, cy)) {
            // Already existed
            continue;
        }
        match grid.get(cx, cy).unwrap_or(&'.') {
            '.' => return (false, seen),
            '#' => return (false, seen),
            '|' => {
                queue.push_back((cx, cy - 1));
                queue.push_back((cx, cy + 1));
            }
            '-' => {
                queue.push_back((cx - 1, cy));
                queue.push_back((cx + 1, cy));
            }
            'F' => {
                queue.push_back((cx + 1, cy));
                queue.push_back((cx, cy + 1));
            }
            '7' => {
                queue.push_back((cx - 1, cy));
                queue.push_back((cx, cy + 1));
            }
            'L' => {
                queue.push_back((cx + 1, cy));
                queue.push_back((cx, cy - 1));
            }
            'J' => {
                queue.push_back((cx - 1, cy));
                queue.push_back((cx, cy - 1));
            }
            c => panic!("unknown cell {}", c),
        }
    }
    (true, seen)
}

#[cfg(test)]
mod test {
    use std::io::BufReader;

    use tracing_test::traced_test;
    use utils::{grid::Matrix, Solution};

    use super::*;

    #[test]
    #[traced_test]
    fn loop_detect_1() {
        let mut grid = Matrix::<char>::new();
        for y in 0..=2 {
            for x in 0..=2 {
                grid.set(x, y, '.');
            }
        }
        grid.set(0, 0, 'F');
        grid.set(1, 0, '7');
        grid.set(0, 1, 'L');
        grid.set(1, 1, 'J');

        assert!(has_loop(&grid, 0, 0).0);
    }

    #[test]
    #[traced_test]
    fn loop_detect_2() {
        let mut grid = Matrix::<char>::new();
        for y in 0..=4 {
            for x in 0..=4 {
                grid.set(x, y, '.');
            }
        }
        grid.set(0, 0, 'F');
        grid.set(1, 0, '-');
        grid.set(2, 0, '7');
        grid.set(2, 1, '|');
        grid.set(2, 2, 'J');
        grid.set(1, 2, '-');
        grid.set(0, 2, 'L');
        grid.set(0, 1, '|');

        assert!(has_loop(&grid, 0, 0).0);
    }

    #[test]
    #[traced_test]
    fn loop_detect_3() {
        let mut grid = Matrix::<char>::new();
        for y in 0..=4 {
            for x in 0..=4 {
                grid.set(x, y, '.');
            }
        }
        grid.set(0, 0, 'F');
        grid.set(1, 0, '-');
        grid.set(2, 0, '7');
        grid.set(2, 1, '|');
        grid.set(2, 2, 'J');
        grid.set(1, 2, '-');
        grid.set(0, 2, 'L');

        assert!(!has_loop(&grid, 0, 0).0);
    }
}
