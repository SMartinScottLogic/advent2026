#![allow(clippy::single_range_in_vec_init)]
use regex::Regex;
use std::{
    io::{BufRead, BufReader},
    ops::Range,
};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};
pub type ResultType = i64;

#[derive(Debug, Default)]
pub struct Solution {
    instructions: Vec<Instruction>,
}
impl Solution {
    fn add_instruction(&mut self, instruction: Instruction) {
        self.instructions.push(instruction);
    }
}

#[allow(unused_variables, unused_mut)]
impl<T: std::io::Read> TryFrom<BufReader<T>> for Solution {
    type Error = std::io::Error;

    fn try_from(reader: BufReader<T>) -> Result<Self, Self::Error> {
        let mut solution = Self::default();
        for (id, line) in reader.lines().map_while(Result::ok).enumerate() {
            let instruction = Instruction::from(line.as_str());
            solution.add_instruction(instruction);
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        let mut acc = 2026;
        for instruction in &self.instructions {
            acc = instruction.execute(acc);
            debug!(acc);
        }
        Ok(acc)
    }

    fn answer_part2(&self, _is_full: bool) -> Self::Result {
        let mut possible_ranges = vec![2026..2027];
        for instruction in self.instructions.iter().rev() {
            let mut next_possible_ranges = Vec::new();
            let pertinent_range: std::ops::Range<i64> = match instruction {
                Instruction::Increment(_) => ResultType::MIN..ResultType::MAX,
                Instruction::Subtract(_) => ResultType::MIN..ResultType::MAX,
                Instruction::CondIncrement(_, op, o) => match op.as_str() {
                    "<" => ResultType::MIN..*o,
                    ">" => o + 1..ResultType::MAX,
                    _ => panic!(),
                },
                Instruction::CondSubtract(_, op, o) => match op.as_str() {
                    "<" => ResultType::MIN..*o,
                    ">" => o + 1..ResultType::MAX,
                    _ => panic!(),
                },
            };
            let mut push = |range: Range<ResultType>| {
                if !range.is_empty() {
                    next_possible_ranges.push(range);
                }
            };
            for &Range { start, end } in &possible_ranges {
                // Outside pertinent range
                push(start..end.min(pertinent_range.start));
                push(start.max(pertinent_range.end)..end);

                let Range {
                    start: from,
                    end: to,
                } = match instruction {
                    Instruction::Increment(v) => start - v..end - v,
                    Instruction::Subtract(v) => v - end + 1..v - start + 1,
                    Instruction::CondIncrement(v, _, _) => start - v..end - v,
                    Instruction::CondSubtract(v, _, _) => v - end + 1..v - start + 1,
                };
                push(from.max(pertinent_range.start)..to.min(pertinent_range.end));
            }
            next_possible_ranges.sort_unstable_by_key(|range| range.start);
            next_possible_ranges.dedup_by(|next, range| {
                if next.start <= range.end {
                    range.end = range.end.max(next.end);
                    true
                } else {
                    false
                }
            });
            possible_ranges = next_possible_ranges;
            debug!(?instruction);
        }

        let r = possible_ranges
            .iter()
            .map(|range| range.end - range.start)
            .sum();
        Ok(r)
    }
}

#[derive(Debug)]
enum Instruction {
    Increment(ResultType),
    Subtract(ResultType),
    CondIncrement(ResultType, String, ResultType),
    CondSubtract(ResultType, String, ResultType),
}
impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let r1 = Regex::new(r"^acc = acc \+ (?<value>[-+]?\d+)$").unwrap();
        let r2 = Regex::new(r"^acc = (?<value>[-+]?\d+) - acc$").unwrap();

        let r3 =
            Regex::new(r"^acc = acc \+ (?<value>[-+]?\d+) if acc (?<comp>.) (?<value2>[-+]?\d+)$")
                .unwrap();
        let r4 =
            Regex::new(r"^acc = (?<value>[-+]?\d+) - acc if acc (?<comp>.) (?<value2>[-+]?\d+)$")
                .unwrap();

        if let Some(captures) = r1.captures(value) {
            let v = captures.name("value").unwrap().as_str().parse().unwrap();
            Self::Increment(v)
        } else if let Some(captures) = r2.captures(value) {
            let v = captures.name("value").unwrap().as_str().parse().unwrap();
            Self::Subtract(v)
        } else if let Some(captures) = r3.captures(value) {
            let v = captures.name("value").unwrap().as_str().parse().unwrap();
            let comp = captures.name("comp").unwrap().as_str();
            let v2 = captures.name("value2").unwrap().as_str().parse().unwrap();
            Self::CondIncrement(v, comp.to_string(), v2)
        } else if let Some(captures) = r4.captures(value) {
            let v = captures.name("value").unwrap().as_str().parse().unwrap();
            let comp = captures.name("comp").unwrap().as_str();
            let v2 = captures.name("value2").unwrap().as_str().parse().unwrap();
            Self::CondSubtract(v, comp.to_string(), v2)
        } else {
            panic!("Can't parse {}", value);
        }
    }
}

impl Instruction {
    fn execute(&self, acc: ResultType) -> ResultType {
        match self {
            Instruction::Increment(v) => acc + v,
            Instruction::Subtract(v) => v - acc,
            Instruction::CondIncrement(v, c, o) => match c.as_str() {
                ">" => {
                    if acc > *o {
                        acc + v
                    } else {
                        acc
                    }
                }
                "<" => {
                    if acc < *o {
                        acc + v
                    } else {
                        acc
                    }
                }
                s => panic!("Unknown comparator '{}'", s),
            },
            Instruction::CondSubtract(v, c, o) => match c.as_str() {
                ">" => {
                    if acc > *o {
                        v - acc
                    } else {
                        acc
                    }
                }
                "<" => {
                    if acc < *o {
                        v - acc
                    } else {
                        acc
                    }
                }
                s => panic!("Unknown comparator '{}'", s),
            },
        }
    }
}
