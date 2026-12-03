use std::io::{BufRead, BufReader};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};

pub type ResultType = u64;

#[derive(Debug, Default)]
pub struct Solution {
    grid: utils::grid::Matrix<char>,
}
impl Solution {
    fn set(&mut self, x: usize, y: usize, c: char) {
        self.grid.set(x as isize, y as isize, c);
    }
}

#[allow(unused_variables, unused_mut)]
impl<T: std::io::Read> TryFrom<BufReader<T>> for Solution {
    type Error = std::io::Error;

    fn try_from(reader: BufReader<T>) -> Result<Self, Self::Error> {
        let mut solution = Self::default();
        for (y, line) in reader.lines().map_while(Result::ok).enumerate() {
            for (x, c) in line.chars().enumerate() {
                solution.set(x, y, c);
            }
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        let (max_x, max_y) = self.grid.dimensions();
        // Find squares of '#' in the grid
        let mut count = 0;
        for y in 0..=max_y {
            for x in 0..=max_x {
                if let Some('#') = self.grid.get(x, y) {
                    // Found a '#' at (x, y)
                    for delta in 1..=max_x {
                        if let Some('#') = self.grid.get(x + delta, y) {
                            if let Some('#') = self.grid.get(x, y + delta) {
                                if let Some('#') = self.grid.get(x + delta, y + delta) {
                                    // Found a square of '#' at (x, y), (x + delta, y), (x, y + delta), (x + delta, y + delta)
                                    count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
        // Implement for problem
        Ok(count)
    }

    fn answer_part2(&self, _is_full: bool) -> Self::Result {
        let (max_x, max_y) = self.grid.dimensions();
        // Find *rotated* squares of '#' in the grid
        let mut count = 0;
        for y in 0..=max_y {
            for x in 0..=max_x {
                if let Some('#') = self.grid.get(x, y) {
                    // Found a '#' at (x, y)
                    for dx in 1..=max_x {
                        for dy in 0..=max_y {
                            if let Some('#') = self.grid.get(x + dx, y + dy) {
                                if let Some('#') = self.grid.get(x + dx - dy, y + dy + dx) {
                                    if let Some('#') = self.grid.get(x - dy, y + dx) {
                                        // Found a square of '#' at (x, y), (x + dx, y), (x, y + dy), (x + dx, y + dy)
                                        count += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // Implement for problem
        Ok(count)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::BufReader;

    use tracing_test::traced_test;
    use utils::Solution;

    #[test]
    #[traced_test]
    fn read() {
        let input = "#######\n#######\n#######\n#######\n#######\n#######\n#######";
        let r = BufReader::new(input.as_bytes());
        let s = crate::Solution::try_from(r).unwrap();
        assert_eq!(91 as ResultType, s.answer_part1(false).unwrap());
    }
}
