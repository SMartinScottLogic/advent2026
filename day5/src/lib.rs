use std::{
    collections::HashSet,
    io::{BufRead, BufReader},
};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};

pub type ResultType = u64;

#[derive(Debug, Default)]
pub struct Solution {
    tokens: Vec<Token>,
}
impl Solution {
    fn add_token(&mut self, token: Token) {
        self.tokens.push(token)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Backspace,
    Octal,
    Divide(ResultType),
    Multiply(ResultType),
    Number(ResultType),
    Transform(String, String),
}
impl From<&str> for Token {
    fn from(value: &str) -> Self {
        let value = value.trim_matches(|c| c == '[' || c == ']');
        match value {
            "bksp" => Token::Backspace,
            "oct" => Token::Octal,
            s if s.starts_with('/') => Token::Divide(s[1..].parse::<ResultType>().unwrap()),
            s if s.starts_with('*') => Token::Multiply(s[1..].parse::<ResultType>().unwrap()),
            s if s.len() == 1 && s.chars().nth(0).unwrap().is_ascii_digit() => {
                Token::Number(s.chars().nth(0).unwrap().to_digit(10).unwrap() as ResultType)
            }
            s => {
                let (l, r) = s.split_once("->").unwrap();
                Token::Transform(l.to_string(), r.to_string())
            }
        }
    }
}

impl Token {
    fn apply(&self, input: ResultType) -> ResultType {
        match self {
            Token::Backspace => input / 10,
            Token::Octal => format!("{:o}", input).parse::<u64>().unwrap(),
            Token::Divide(s) => input
                .checked_div(*s)
                .unwrap(),
            Token::Multiply(s) => input
                .checked_mul(*s)
                .unwrap(),
            Token::Number(c) => {
                input * 10 + c
            }
            Token::Transform(l, r) => format!("{}", input).replace(l, r).parse::<ResultType>().unwrap(),
        }
    }
}

#[allow(unused_variables, unused_mut)]
impl<T: std::io::Read> TryFrom<BufReader<T>> for Solution {
    type Error = std::io::Error;

    fn try_from(reader: BufReader<T>) -> Result<Self, Self::Error> {
        let mut solution = Self::default();
        for (id, line) in reader.lines().map_while(Result::ok).enumerate() {
            for token in line.split_whitespace() {
                debug!(token);
                let token = Token::from(token);
                solution.add_token(token);
            }
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        // Three presses
        let mut queue = vec![(0, 0)];
        let mut seen = HashSet::new();

        while let Some((depth, input)) = queue.pop() {
            if depth > 3 {
                continue;
            }
            seen.insert(input);
            for token in &self.tokens {
                let output = token.apply(input);
                debug!(input, output, token = ?token);
                queue.push((depth + 1, output));
            }
        }

        let r = seen.iter().sum();
        Ok(r)
    }

    fn answer_part2(&self, _is_full: bool) -> Self::Result {
        let mut queue = vec![0];
        let mut seen = HashSet::new();

        while let Some(input) = queue.pop() {
            if seen.contains(&input) {
                continue;
            }
            seen.insert(input);
            for token in &self.tokens {
                let output = token.apply(input);
                if output > 9999 {
                    continue;
                }
                debug!(input, output, token = ?token);
                queue.push(output);
            }
        }
        let r = seen.iter().sum();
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
        let input = "replace for problem";
        let r = BufReader::new(input.as_bytes());
        let s = crate::Solution::try_from(r).unwrap();
        assert_eq!(0 as ResultType, s.answer_part1(false).unwrap());
    }
}
