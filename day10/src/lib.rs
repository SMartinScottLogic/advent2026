use pathfinding::directed::astar::astar;
use std::{
    collections::HashSet,
    io::{BufRead, BufReader},
};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};
use utils::grid::Matrix;

pub type ResultType = u64;

#[derive(Debug, Default)]
pub struct Solution {
    regions: Vec<Matrix<char>>,
}
impl Solution {
    fn add_region(&mut self, region: Matrix<char>) {
        self.regions.push(region);
    }
}

#[allow(unused_variables, unused_mut)]
impl<T: std::io::Read> TryFrom<BufReader<T>> for Solution {
    type Error = std::io::Error;

    fn try_from(reader: BufReader<T>) -> Result<Self, Self::Error> {
        let mut solution = Self::default();
        let mut empty = true;
        let mut region = Matrix::<char>::new();
        let mut ry = 0;
        for (y, line) in reader.lines().map_while(Result::ok).enumerate() {
            let line = line.trim();
            if line.is_empty() {
                if !empty {
                    solution.add_region(region);
                }
                region = Matrix::new();
                empty = true;
                ry = 0;
            } else {
                empty = false;
                for (x, c) in line.chars().enumerate() {
                    region.set(x as isize, ry as isize, c);
                }
                ry += 1;
            }
        }
        if !empty {
            solution.add_region(region);
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        let mut total_cost = 1;

        for region in &self.regions {
            let subregions = find_subregions(region);
            let mut regioncost = 0;
            for subregion in subregions {
                let cost = min_distance_region(&subregion);
                regioncost += cost;
            }
            total_cost *= regioncost;
        }
        Ok(total_cost as ResultType)
    }

    fn answer_part2(&self, _is_full: bool) -> Self::Result {
        let mut total_cost = 1;

        for region in &self.regions {
            let subregions = find_subregions(region);
            total_cost += min_distance_broadcast(subregions);
        }
        Ok(total_cost as ResultType)
    }
}

fn min_distance_broadcast(regions: Vec<Matrix<char>>) -> ResultType {
    // 1. Find all robots
    let robots = regions
        .iter()
        .map(|region| {
            let mut robots_in_region = region
                .sparse_iter()
                .filter(|(_, c)| **c == '@')
                .map(|(p, _)| p)
                .cloned()
                .collect::<Vec<_>>();
            assert!(robots_in_region.len() == 1);
            robots_in_region.pop().unwrap()
        })
        .collect::<Vec<_>>();
    let shelters = regions
        .iter()
        .map(|region| {
            let mut shelters_in_region = region
                .sparse_iter()
                .filter(|(_, c)| **c == 'S')
                .map(|(p, _)| p)
                .cloned()
                .collect::<Vec<_>>();
            assert!(shelters_in_region.len() == 1);
            shelters_in_region.pop().unwrap()
        })
        .collect::<Vec<_>>();
    debug!(?robots, ?shelters);
    let successors = |r: &Vec<(isize, isize)>| -> Vec<(Vec<(isize, isize)>, usize)> {
        let mut next = Vec::new();
        for (id, (sx, sy)) in r.iter().enumerate() {
            for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                match regions.get(id).unwrap().get(sx + dx, sy + dy).unwrap() {
                    '#' => {}
                    'S' | '.' | '@' => {
                        let all_robots_next = r
                            .iter()
                            .enumerate()
                            .map(|(i, (ox, oy))| {
                                match regions.get(i).unwrap().get(ox + dx, oy + dy).unwrap() {
                                    '#' => (*ox, *oy),
                                    _ => (ox + dx, oy + dy),
                                }
                            })
                            .collect();
                        next.push((all_robots_next, 1));
                    }
                    _ => panic!(),
                }
            }
        }
        next
    };

    let success = |r: &Vec<(isize, isize)>| {
        for (id, (rx, ry)) in r.iter().enumerate() {
            if *regions.get(id).unwrap().get(*rx, *ry).unwrap() != 'S' {
                return false;
            }
        }
        true
    };
    let heuristic = |r: &Vec<(isize, isize)>| {
        let mut costs = Vec::new();
        for (id, (rx, ry)) in r.iter().enumerate() {
            let (sx, sy) = shelters.get(id).unwrap();
            costs.push(((rx - sx).abs() + (ry - sy).abs()) as usize);
        }
        *costs.iter().max().unwrap()
    };
    debug!("start astar");
    let (_moves, cost) = astar(&robots, |r| successors(r), heuristic, success).unwrap();
    debug!(cost);
    cost as ResultType
}

fn min_distance_region(region: &Matrix<char>) -> ResultType {
    // 1. Find all robots
    let robots = region
        .sparse_iter()
        .filter(|(_, c)| **c == '@')
        .map(|(p, _)| p)
        .cloned()
        .collect::<Vec<_>>();
    let shelters = region
        .sparse_iter()
        .filter(|(_, c)| **c == '@')
        .map(|(p, _)| p)
        .cloned()
        .collect::<HashSet<_>>();
    let successors = |r: &Vec<(isize, isize)>| -> Vec<(Vec<(isize, isize)>, usize)> {
        let mut next = Vec::new();
        for (id, (sx, sy)) in r.iter().enumerate() {
            for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                match region.get(sx + dx, sy + dy).unwrap() {
                    '#' => {}
                    'S' | '.' | '@' => {
                        if r.iter().any(|(px, py)| *px == sx + dx && *py == sy + dy) {
                            // Already a robot here
                        } else {
                            let all_robots_next = r
                                .iter()
                                .enumerate()
                                .map(|(i, (ox, oy))| {
                                    if i == id {
                                        (sx + dx, sy + dy)
                                    } else {
                                        (*ox, *oy)
                                    }
                                })
                                .collect();
                            next.push((all_robots_next, 1));
                        }
                    }
                    _ => panic!(),
                }
            }
        }
        next
    };
    let success = |r: &Vec<(isize, isize)>| {
        for (rx, ry) in r {
            if *region.get(*rx, *ry).unwrap() != 'S' {
                return false;
            }
        }
        true
    };
    let heuristic = |r: &Vec<(isize, isize)>| {
        let mut total_cost = 0;
        for (rx, ry) in r {
            total_cost += shelters
                .iter()
                .map(|(sx, sy)| ((rx - sx).abs() + (ry - sy).abs()) as usize)
                .min()
                .unwrap();
        }
        total_cost
    };
    debug!("start astar");
    let (_moves, cost) = astar(&robots, |r| successors(r), heuristic, success).unwrap();
    debug!(cost);
    cost as ResultType
}

fn find_subregions(region: &Matrix<char>) -> Vec<Matrix<char>> {
    let (maxx, maxy) = region.dimensions();
    // All robots
    let robots = region
        .sparse_iter()
        .filter(|(_p, c)| **c == '@')
        .map(|(p, _)| p)
        .cloned()
        .collect::<Vec<_>>();
    let mut subregions = Vec::new();
    for (rx, _ry) in &robots {
        let mut subregion = Matrix::new();
        let sx = rx - 1;
        let sy = 0;
        let (ex, ey) = if let Some((nx, _ny)) = robots.iter().filter(|(px, _py)| *px > *rx).min() {
            (nx - 1, maxy)
        } else {
            (maxx, maxy)
        };
        debug!(sx, sy, ex, ey);
        for y in sy..=ey {
            for x in sx..=ex {
                let c = region.get(x, y).unwrap();
                subregion.set(x - sx, y - sy, *c);
            }
        }
        subregions.push(subregion);
    }
    subregions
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
