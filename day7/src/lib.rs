use regex::Regex;
use std::{
    collections::HashMap,
    io::{BufRead, BufReader},
};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};
use z3::{
    ast::{self, Ast},
    Config, Context, SatResult, Solver,
};

pub type ResultType = String;

#[derive(Debug, Default)]
pub struct Solution {
    instructions: HashMap<String, Vec<Instruction>>,
}
impl Solution {
    fn add_instruction(&mut self, label: String, instruction: Instruction) {
        self.instructions
            .entry(label.clone())
            .or_default()
            .push(instruction);
    }

    fn position_part1(
        &self,
        label: &str,
        known_positions: &HashMap<String, Position>,
    ) -> Option<Position> {
        debug!(label, "position");
        if let Some(position) = known_positions.get(label) {
            return Some(Position {
                x: position.x,
                y: position.y,
            });
        }
        let instructions = self.instructions.get(label)?;
        for instruction in instructions {
            if let Instruction::At(x, y) = instruction {
                return Some(Position { x: *x, y: *y });
            }
        }
        for instruction in instructions {
            match instruction {
                Instruction::At(x, y) => {
                    debug!(label, "found");
                    return Some(Position { x: *x, y: *y });
                }
                Instruction::From(x, y, other) => {
                    if let Some(other) = self.position_part1(other, known_positions) {
                        debug!(label, "found");
                        return Some(Position {
                            x: x + other.x,
                            y: y + other.y,
                        });
                    }
                }
                Instruction::Between(a, b) => {
                    if let Some(apos) = self.position_part1(a, known_positions) {
                        if let Some(bpos) = self.position_part1(b, known_positions) {
                            debug!(label, "found");
                            return Some(Position {
                                x: (apos.x + bpos.x) / 2,
                                y: (apos.y + bpos.y) / 2,
                            });
                        }
                    }
                }
            }
        }
        None
    }

    fn position_part2(&self, target: &str) -> Option<Position> {
        let ctx = Context::new(&Config::default());
        let solver = Solver::new(&ctx);

        let two = ast::Real::from_int(&ast::Int::from_i64(&ctx, 2));
        // Nodes
        let mut nodes = HashMap::new();
        let mut add_node = |label| {
            nodes
                .entry(format!("{}_x", label))
                .or_insert_with(|| ast::Real::new_const(&ctx, format!("{}_x", label).as_str()));
            nodes
                .entry(format!("{}_y", label))
                .or_insert_with(|| ast::Real::new_const(&ctx, format!("{}_y", label).as_str()));
        };
        debug!("create nodes");
        for (label, instructions) in &self.instructions {
            add_node(label);
            for instruction in instructions {
                match instruction {
                    Instruction::At(_x, _y) => {}
                    Instruction::From(_x, _y, other) => {
                        add_node(other);
                    }
                    Instruction::Between(a, b) => {
                        add_node(a);
                        add_node(b);
                    }
                }
            }
        }
        debug!("set relationships");
        // Relationships
        for (label, instructions) in &self.instructions {
            let lhs_x = nodes.get(&format!("{}_x", label)).unwrap();
            let lhs_y = nodes.get(&format!("{}_y", label)).unwrap();
            for instruction in instructions {
                match instruction {
                    Instruction::At(x, y) => {
                        let x = ast::Real::from_int(&ast::Int::from_i64(&ctx, *x));
                        let y = ast::Real::from_int(&ast::Int::from_i64(&ctx, *y));
                        solver.assert(&lhs_x._eq(&x));
                        solver.assert(&lhs_y._eq(&y));
                    }
                    Instruction::From(x, y, other) => {
                        let x = ast::Real::from_int(&ast::Int::from_i64(&ctx, *x));
                        let y = ast::Real::from_int(&ast::Int::from_i64(&ctx, *y));

                        let other_x = nodes.get(&format!("{}_x", other)).unwrap();
                        let other_y = nodes.get(&format!("{}_y", other)).unwrap();

                        let rhs_x = other_x + &x;
                        let rhs_y = other_y + &y;
                        solver.assert(&lhs_x._eq(&rhs_x));
                        solver.assert(&lhs_y._eq(&rhs_y));
                    }
                    Instruction::Between(a, b) => {
                        let a_x = nodes.get(&format!("{}_x", a)).unwrap();
                        let a_y = nodes.get(&format!("{}_y", a)).unwrap();

                        let b_x = nodes.get(&format!("{}_x", b)).unwrap();
                        let b_y = nodes.get(&format!("{}_y", b)).unwrap();

                        let rhs_x = (a_x + b_x).div(&two);
                        let rhs_y = (a_y + b_y).div(&two);

                        solver.assert(&lhs_x._eq(&rhs_x));
                        solver.assert(&lhs_y._eq(&rhs_y));
                    }
                }
            }
        }
        debug!("running");
        match solver.check() {
            SatResult::Sat => {
                let model = solver.get_model().unwrap();
                debug!(?model);
                let (x_num, x_den) = model
                    .get_const_interp(nodes.get(&format!("{}_x", target)).unwrap())
                    .unwrap()
                    .as_real()
                    .unwrap();
                let (y_num, y_den) = model
                    .get_const_interp(nodes.get(&format!("{}_y", target)).unwrap())
                    .unwrap()
                    .as_real()
                    .unwrap();
                let x = (x_num as f64 / x_den as f64) as i64;
                let y = (y_num as f64 / y_den as f64) as i64;
                debug!(?x, ?y);
                Some(Position { x, y })
            }
            SatResult::Unsat => todo!(),
            SatResult::Unknown => todo!(),
        }
    }
}

#[derive(Debug)]
struct Position {
    x: i64,
    y: i64,
}

#[derive(Debug, Clone)]
enum Instruction {
    At(i64, i64),
    From(i64, i64, String),
    Between(String, String),
}
impl From<&str> for Instruction {
    fn from(value: &str) -> Self {
        let at_regex = Regex::new(r"^is at (?<x>[-+]?\d+),(?<y>[-+]?\d+)$").unwrap();
        let from_regex =
            Regex::new(r"^is (?<x>[-+]?\d+),(?<y>[-+]?\d+) from (?<other>[[:alpha:]]+)$").unwrap();
        let between_regex =
            Regex::new(r"^is between (?<a>[[:alpha:]]+) and (?<b>[[:alpha:]]+)$").unwrap();
        if let Some(captures) = at_regex.captures(value) {
            let x = captures.name("x").unwrap().as_str().parse().unwrap();
            let y = captures.name("y").unwrap().as_str().parse().unwrap();
            Instruction::At(x, y)
        } else if let Some(captures) = from_regex.captures(value) {
            let other = captures.name("other").unwrap().as_str();
            let x = captures.name("x").unwrap().as_str().parse().unwrap();
            let y = captures.name("y").unwrap().as_str().parse().unwrap();
            Instruction::From(x, y, other.to_string())
        } else if let Some(captures) = between_regex.captures(value) {
            let a = captures.name("a").unwrap().as_str();
            let b = captures.name("b").unwrap().as_str();
            Instruction::Between(a.to_string(), b.to_string())
        } else {
            panic!("unknown instruction: {}", value);
        }
    }
}

#[allow(unused_variables, unused_mut)]
impl<T: std::io::Read> TryFrom<BufReader<T>> for Solution {
    type Error = std::io::Error;

    fn try_from(reader: BufReader<T>) -> Result<Self, Self::Error> {
        let mut solution = Self::default();
        for (id, line) in reader.lines().map_while(Result::ok).enumerate() {
            let (label, instr) = line.split_once(' ').unwrap();
            let instruction = Instruction::from(instr);
            solution.add_instruction(label.to_string(), instruction);
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        let r = self.position_part1("SHOVEL", &HashMap::new()).unwrap();
        debug!(?r, "shovel");
        // Implement for problem
        Ok(format!("{},{}", r.x, r.y))
    }

    fn answer_part2(&self, is_full: bool) -> Self::Result {
        if is_full {
            let r = self.position_part2("X").unwrap();
            debug!(?r, "X");
            // Implement for problem
            Ok(format!("{},{}", r.x, r.y))
        } else {
            Ok("0,0".to_string())
        }
    }
}
