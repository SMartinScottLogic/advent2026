use std::{
    collections::HashMap,
    io::{BufRead, BufReader},
};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};

pub type ResultType = u64;

#[derive(Debug, Default)]
pub struct Solution {
    data: Vec<ResultType>,
}
impl Solution {
    fn add_data(&mut self, line: ResultType) {
        self.data.push(line);
    }
}

#[allow(unused_variables, unused_mut)]
impl<T: std::io::Read> TryFrom<BufReader<T>> for Solution {
    type Error = std::io::Error;

    fn try_from(reader: BufReader<T>) -> Result<Self, Self::Error> {
        let mut solution = Self::default();
        for (id, line) in reader.lines().map_while(Result::ok).enumerate() {
            solution.add_data(line.parse::<ResultType>().unwrap());
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        let mut data = self
            .data
            .iter()
            .fold(HashMap::new(), |mut acc, v| {
                *acc.entry(v).or_insert(0) += 1;
                acc
            })
            .into_iter()
            .collect::<Vec<_>>();
        data.sort_by_key(|(_, count)| -count);
        let r = data.iter().take(3).fold(1, |mut acc, v| {
            acc *= v.0;
            acc
        });

        // Implement for problem
        Ok(r)
    }

    fn answer_part2(&self, _is_full: bool) -> Self::Result {
        let mut data = self
            .data
            .iter()
            .fold(HashMap::new(), |mut acc, v| {
                *acc.entry(v).or_insert(0) += 1;
                acc
            })
            .into_iter()
            .collect::<Vec<_>>();
        data.sort_by_key(|(_, count)| *count);
        let r = data.iter().take(3).fold(1, |mut acc, v| {
            acc *= v.0;
            acc
        });

        // Implement for problem
        Ok(r)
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
        let input = "10\n11\n12";
        let r = BufReader::new(input.as_bytes());
        let s = crate::Solution::try_from(r).unwrap();
        assert_eq!(1320 as ResultType, s.answer_part1(false).unwrap());
    }
}
