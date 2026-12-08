use std::io::{BufRead, BufReader};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};

pub type ResultType = String;

#[derive(Debug, Default)]
pub struct Solution {
    seed: String,
    start: usize,
    length: usize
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
                _ => panic!()
            }
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        let password = calculate_password(&self.seed, self.start as u64, self.length as u64);
        // Implement for problem
        Ok(password)
    }

    fn answer_part2(&self, _is_full: bool) -> Self::Result {
        let password = calculate_password(&self.seed, 100000000000000_u64 + self.start as u64, self.length as u64);
        // Implement for problem
        Ok(password)
    }
}

fn calculate_password(seed: &str, start: u64, length: u64) -> String {
        let mut blob = String::new();
        blob.push_str(seed);
        let mut pos = 1;
        loop {
            let chars = blob.chars().skip(pos - 1).take(pos).collect::<String>();
            let chars = chars.chars().rev().collect::<String>();
            blob.push_str(&chars);
            debug!(pos, blob);
            if blob.len() > (start + length) as usize {
                break;
            }
            pos += 1;
        }

        blob.chars().skip((start - 1) as usize).take(length as usize).collect()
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
        let input = "replace for problem";
        let r = BufReader::new(input.as_bytes());
        let s = crate::Solution::try_from(r).unwrap();
        assert_eq!(0 as ResultType, s.answer_part1(false).unwrap());
    }
}
