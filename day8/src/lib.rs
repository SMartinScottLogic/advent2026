use itertools::Itertools;
use std::io::{BufRead, BufReader};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};

pub type ResultType = String;

#[derive(Debug, Default)]
pub struct Solution {
    seed: String,
    start: usize,
    length: usize,
}
impl Solution {
    fn set_seed(&mut self, seed: &str) {
        self.seed = seed.to_string();
    }

    fn set_start(&mut self, start: &str) {
        self.start = start.parse().unwrap();
    }

    fn set_length(&mut self, length: &str) {
        self.length = length.parse().unwrap();
    }
}

#[allow(unused_variables, unused_mut)]
impl<T: std::io::Read> TryFrom<BufReader<T>> for Solution {
    type Error = std::io::Error;

    fn try_from(reader: BufReader<T>) -> Result<Self, Self::Error> {
        let mut solution = Self::default();
        for (id, line) in reader.lines().map_while(Result::ok).enumerate() {
            // Implement for problem
            let (_a, p) = line.split_once(": ").unwrap();
            match id {
                0 => solution.set_seed(p),
                1 => solution.set_start(p),
                2 => solution.set_length(p),
                _ => panic!(),
            }
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        let password = calculate_password(&self.seed, self.start, self.length);
        // Implement for problem
        Ok(password)
    }

    fn answer_part2(&self, _is_full: bool) -> Self::Result {
        let password = calculate_password(&self.seed, 100000000000000 + self.start, self.length);
        // Implement for problem
        Ok(password)
    }
}

fn letter(seed: &[char], i: usize) -> char {
    let mut idx = i;
    if idx < seed.len() {
        return seed[idx];
    }

    idx -= seed.len();

    // triangular root
    let root = ((8 * idx + 1).isqrt() - 1) / 2;

    // triangular number
    let start = root * (root + 1) / 2;

    letter(seed, 2 * root - (idx - start))
}

fn calculate_password(seed: &str, start: usize, length: usize) -> String {
    let mut result = String::new();

    for i in start..start + length {
        result.push(letter(&seed.chars().collect_vec(), i - 1));
    }
    result
}
