use std::{collections::VecDeque, io::{BufRead, BufReader}};
use itertools::Itertools;
use regex::Regex;
use tracing::warn;
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};

pub type ResultType = u64;

#[derive(Debug, Default)]
pub struct Solution {
    barcodes: Vec<String>,
}
impl Solution {
    fn add_barcode(&mut self, barcode: String) {
        self.barcodes.push(barcode);
    }
}

#[allow(unused_variables, unused_mut)]
impl<T: std::io::Read> TryFrom<BufReader<T>> for Solution {
    type Error = std::io::Error;

    fn try_from(reader: BufReader<T>) -> Result<Self, Self::Error> {
        let mut solution = Self::default();
        for (id, line) in reader.lines().map_while(Result::ok).enumerate() {
            solution.add_barcode(line);
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        let mut total = 0;
        for (id, barcode) in self.barcodes.iter().enumerate() {
            let shortest = find_shortest(barcode);
            info!(id, barcode, shortest);
            total += shortest.len() as ResultType;
        }
        // Implement for problem
        Ok(total)
    }

    fn answer_part2(&self, _is_full: bool) -> Self::Result {
        let mut total = 0;
        
        let barcode = self.barcodes.iter().join("");
            
            let shortest = find_shortest_p2(&barcode);
            info!(id = 0, barcode, shortest);
            total += shortest as ResultType;

        Ok(total)
    }
}

fn find_shortest_p2(barcode: &str) -> ResultType {
    let mut len = 1;
    loop {
        if is_consistent(barcode, len) {
            return len as ResultType;
        }
        len += 1;
        if len > barcode.len() {
            panic!("No consistent length found for {}", barcode);
        }
    }
}

fn is_consistent(barcode: &str, len: usize) -> bool {
    let mut barcode = barcode.to_string();
    let mut probe = Vec::new();
    for i in 0..len {
        barcode.push('?');
        probe.push('?');
    }
    for (i, c) in barcode.chars().enumerate() {
        let pi = i % len;
        let r = match (probe[pi], c) {
            ('?', c) => c,
            (c, '?') => c,
            (c1, c2) if c1 == c2 => c1,
            (c1, c2) => {
                info!("Inconsistent characters at position {}: {} and {}", i, c1, c2);
                return false;
            },
        };
        probe[pi] = r;
    }
    true
}

fn find_shortest(barcode: &str) -> String {
    let mut queue = VecDeque::new();
    queue.push_back("".to_string());
    while let Some(probe) = queue.pop_front() {
        if matches(barcode, &probe) {
            return probe.to_string();
        }
        debug!(probe, barcode, "does not match");
        match barcode.chars().nth(probe.len()) {
            None => {
                warn!("probe is too long");
                continue;
            }
            Some('?') => {
        for c in "roygbv".chars() {
            let new_probe = format!("{}{}", probe, c);
            if new_probe.len() <= barcode.len() {
                queue.push_back(new_probe);
            }
        }
            }
            Some(c) => {
                let new_probe = format!("{}{}", probe, c);
                if new_probe.len() <= barcode.len() {
                    queue.push_back(new_probe);
                }
            }
        }
    }
    "[failed]".to_string()
}

fn matches(barcode: &str, pattern: &str) -> bool {
    if pattern.len() == 0 || pattern.len() > barcode.len() {
        return false;
    }
    let barcode_r = Regex::new(&format!("^{}$", barcode.replace('?', ".")))
        .unwrap();
    let possible: String = pattern.repeat(1 + barcode.len() / pattern.len()).chars().take(barcode.len()).collect();
    barcode_r.is_match(&possible)
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::BufReader;

    use tracing_test::traced_test;
    use utils::Solution;

    #[test]
    #[traced_test]
    fn test_matches() {
        assert!(matches("abcabc", "abc"));
        assert!(matches("ab?abc", "abc"));
        assert!(!matches("abcabd", "abc"));
    }
}
