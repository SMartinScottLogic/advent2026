use itertools::Itertools;
use std::{
    fmt::Debug,
    io::{BufRead, BufReader},
};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};

pub type ResultType = u64;

#[derive(Default)]
pub struct Solution {
    barcodes: Vec<String>,
}
impl Solution {
    fn add_barcode(&mut self, barcode: String) {
        self.barcodes.push(barcode);
    }
}
impl Debug for Solution {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Solution")
            .field("barcodes", &self.barcodes.len())
            .finish()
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
            let shortest = find_shortest_p2(barcode);
            debug!(id, barcode = barcode.len(), shortest);
            total += shortest as ResultType;
        }
        // Implement for problem
        Ok(total)
    }

    fn answer_part2(&self, _is_full: bool) -> Self::Result {
        let mut total = 0;

        let barcode = self.barcodes.iter().join("");

        let shortest = find_shortest_p2(&barcode);
        debug!(id = 0, barcode = barcode.len(), shortest);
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
    let mut probe = vec!['?'; len];
    for _ in 0..len {
        barcode.push('?');
    }
    for (i, c) in barcode.chars().enumerate() {
        let pi = i % len;
        let r = match (probe[pi], c) {
            ('?', c) => c,
            (c, '?') => c,
            (c1, c2) if c1 == c2 => c1,
            (c1, c2) => {
                debug!(
                    "Inconsistent characters at position {}: {} and {}",
                    i, c1, c2
                );
                return false;
            }
        };
        probe[pi] = r;
    }
    true
}

#[cfg(test)]
mod test {
    use super::*;
    use tracing_test::traced_test;

    #[test]
    #[traced_test]
    fn test_matches() {
        assert!(is_consistent("abcabc", 3));
        assert!(is_consistent("ab?abc", 3));
        assert!(!is_consistent("abcabd", 3));
    }
}
