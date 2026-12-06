use std::{
    collections::{HashMap, HashSet},
    io::{BufRead, BufReader},
};
#[allow(unused_imports)]
use tracing::{debug, event_enabled, info, Level};

pub type ResultType = String;

#[derive(Debug, Default)]
pub struct Solution {
    connections: std::collections::HashMap<String, Vec<String>>,
}
impl Solution {
    fn add_connections(&mut self, source: String, targets: Vec<String>) {
        self.connections.insert(source, targets);
    }
}

#[allow(unused_variables, unused_mut)]
impl<T: std::io::Read> TryFrom<BufReader<T>> for Solution {
    type Error = std::io::Error;

    fn try_from(reader: BufReader<T>) -> Result<Self, Self::Error> {
        let mut solution = Self::default();
        for (id, line) in reader.lines().map_while(Result::ok).enumerate() {
            let (source, targets) = line.split_once('-').unwrap();
            let targets = targets
                .split(',')
                .map(|s| s.to_string())
                .collect::<Vec<_>>();
            solution.add_connections(source.to_string(), targets);
        }
        Ok(solution)
    }
}
impl utils::Solution for Solution {
    type Result = anyhow::Result<ResultType>;
    fn analyse(&mut self, _is_full: bool) {}

    fn answer_part1(&self, _is_full: bool) -> Self::Result {
        let r = find_center_node(&self.connections);
        Ok(r)
    }

    fn answer_part2(&self, is_full: bool) -> Self::Result {
        // 1. Find corner
        let connections = get_total_connections(&self.connections);
        let corner = connections
            .iter()
            .filter(|(_, edges)| edges.len() == 2)
            .map(|(c, _)| c)
            .min()
            .unwrap();
        debug!(?corner);
        let mut coordinates = HashMap::new();
        coordinates.insert(corner.to_string(), (0, 0));

        // First row
        let mut row = Vec::new();
        row.push(corner.clone());
        {
            let mut node = connections
                .get(corner)
                .unwrap()
                .iter()
                .min()
                .cloned()
                .unwrap();
            let mut coord = (1, 0);

            loop {
                coordinates.insert(node.clone(), coord);
                row.push(node.clone());
                if connections.get(&node).unwrap().len() == 2 {
                    break;
                }
                coord.0 += 1;
                node = connections
                    .get(&node)
                    .unwrap()
                    .iter()
                    .filter(|n| !coordinates.contains_key(*n))
                    .min_by_key(|n| connections.get(*n).unwrap().len())
                    .cloned()
                    .unwrap();
            }
        }
        debug!(?coordinates, "row");

        let mut next_coordinates = Vec::new();
        while !row.is_empty() {
            next_coordinates.clear();
            for nc in row.iter().flat_map(|node| {
                connections
                    .get(node)
                    .unwrap()
                    .iter()
                    .filter(|&n| !coordinates.contains_key(n))
                    .map(|n| {
                        let (x, y) = coordinates.get(node).unwrap();
                        let x = *x;
                        let y = y + 1;
                        (n.to_string(), (x, y))
                    })
            }) {
                next_coordinates.push(nc);
            }
            row.clear();
            row.extend(next_coordinates.iter().map(|(n, _)| n.to_string()));
            coordinates.extend(next_coordinates.iter().cloned());
            debug!(?coordinates, "row");
        }

        let (ref_coords, target_node) = if is_full {
            ([(47, 30), (29, 59), (56, 35)], "2026")
        } else {
            ([(11, 20), (10, 22), (12, 20)], "7")
        };

        let c2 = coordinates.get("2").unwrap();
        let c1 = coordinates.get("1").unwrap();
        let current_basis: (i32, i32) = (c2.0 - c1.0, c2.1 - c1.1);
        let target_basis: (i32, i32) = (
            ref_coords[1].0 - ref_coords[0].0,
            ref_coords[1].1 - ref_coords[0].1,
        );

        let delta = {
            let target = coordinates.get(target_node).unwrap();
            let delta = (target.0 - c1.0, target.1 - c1.1);
            // checked delta
            if current_basis.0.abs() == target_basis.0.abs() {
                (
                    delta.0 * current_basis.0 / target_basis.0,
                    delta.1 * current_basis.1 / target_basis.1,
                )
            } else if current_basis.0.abs() == target_basis.1.abs() {
                (
                    delta.1 * current_basis.1 / target_basis.0,
                    delta.0 * current_basis.0 / target_basis.1,
                )
            } else {
                panic!()
            }
        };

        let delta = (delta.0 + ref_coords[0].0, delta.1 + ref_coords[0].1);

        info!(?delta);

        Ok(format!("{},{}", delta.0, delta.1))
    }
}

fn get_total_connections(
    connections: &HashMap<String, Vec<String>>,
) -> HashMap<String, Vec<String>> {
    // Generate total connections
    let mut edges = HashMap::new();
    for (source, targets) in connections {
        for target in targets {
            edges
                .entry(source.clone())
                .or_insert_with(Vec::new)
                .push(target.clone());
            edges
                .entry(target.clone())
                .or_insert_with(Vec::new)
                .push(source.clone());
        }
    }
    edges
}

fn find_center_node(connections: &HashMap<String, Vec<String>>) -> String {
    // Generate total connections
    let edges = get_total_connections(connections);
    let mut nodes = edges.keys().cloned().collect::<HashSet<_>>();
    debug!("Edges: {:?}", edges);
    loop {
        debug!("Nodes: {:?}", nodes);
        let mut next_nodes = nodes.clone();
        for node in &nodes {
            let neighbors = edges
                .get(node)
                .unwrap()
                .iter()
                .filter(|n| nodes.contains(*n))
                .count();
            if neighbors < 3 {
                next_nodes.remove(node);
            }
        }
        nodes = next_nodes;
        if nodes.len() == 1 {
            break;
        }
    }
    nodes.iter().next().unwrap().clone()
}

#[cfg(test)]
mod test {
    use std::io::BufReader;

    use tracing_test::traced_test;
    use utils::Solution;

    #[test]
    #[traced_test]
    fn read() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let r = BufReader::new(input.as_bytes());
        let s = crate::Solution::try_from(r).unwrap();
        assert_eq!("6".to_string(), s.answer_part1(false).unwrap());
    }
}
