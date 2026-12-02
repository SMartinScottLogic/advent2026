use std::{
    collections::HashMap,
    io::{BufRead, BufReader},
};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};

pub type ResultType = u64;

#[derive(Debug, Default)]
pub struct Solution {
    program: String,
}
impl Solution {
    fn set_program(&mut self, line: String) {
        self.program = line;
    }
}

#[allow(unused_variables, unused_mut)]
impl<T: std::io::Read> TryFrom<BufReader<T>> for Solution {
    type Error = std::io::Error;

    fn try_from(reader: BufReader<T>) -> Result<Self, Self::Error> {
        let mut solution = Self::default();
        for (id, line) in reader.lines().map_while(Result::ok).enumerate() {
            solution.set_program(line);
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        Ok(run_program(&self.program))
    }

    fn answer_part2(&self, _is_full: bool) -> Self::Result {
        let mut program = String::new();
        // Count the number of times each color appears in the program
        let color_counts = self.program.chars().fold(HashMap::new(), |mut acc, c| {
            *acc.entry(c).or_insert(0) += 1;
            acc
        });

        // Reconstruct the program such that each step is maximal distance from the previous step, while maintaining the same number of each color
        ['r', 'v', 'b', 'g', 'y', 'o'].iter().for_each(|c| {
            let count = color_counts.get(c).unwrap_or(&0);
            program.push_str(&c.to_string().repeat(*count));
        });

        Ok(run_program(&program))
    }
}

fn build_jump_table() -> HashMap<(char, char), usize> {
    let waypoints = "roygbv";
    let mut jump_table = HashMap::new();
    for start_idx in 0..waypoints.len() {
        for end_idx in 0..waypoints.len() {
            let distance = if end_idx <= start_idx {
                end_idx + waypoints.len() - start_idx
            } else {
                end_idx - start_idx
            };
            jump_table.insert(
                (
                    waypoints.chars().nth(start_idx).unwrap(),
                    waypoints.chars().nth(end_idx).unwrap(),
                ),
                distance,
            );
        }
    }
    jump_table
}

fn run_program(program: &str) -> ResultType {
    let jump_table = build_jump_table();

    let mut cur = 'r';
    let mut total_distance = 0;
    for c in program.chars() {
        let jump = jump_table.get(&(cur, c)).unwrap();
        debug!("Jumping from {} to {}: {}", cur, c, jump);
        total_distance += jump;
        cur = c;
    }

    total_distance as ResultType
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
        let s = crate::Solution::try_from(BufReader::new("roygbv".as_bytes())).unwrap();
        assert_eq!(11 as ResultType, s.answer_part1(false).unwrap());
        let s = crate::Solution::try_from(BufReader::new("vbgyor".as_bytes())).unwrap();
        assert_eq!(30 as ResultType, s.answer_part1(false).unwrap());
        let s = crate::Solution::try_from(BufReader::new("vvvvvv".as_bytes())).unwrap();
        assert_eq!(35 as ResultType, s.answer_part1(false).unwrap());
    }
}
