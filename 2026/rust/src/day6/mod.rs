use crate::util::time;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    println!("== Day 6 ==");
    let input = "src/day6/input.txt";
    time(part_a, input, "A");
    time(part_b, input, "B");
}

fn part_a(input: &str) -> usize {
    center(&graph(input))
}
fn part_b(input: &str) -> String {
    let graph = graph(input);
    let position = find_coordinate_for(
        2026,
        &graph,
        vec![(1, (47, 30)), (2, (29, 59)), (3, (56, 35))],
    );
    format!("{},{}",position.0, position.1)
}

type Coord = (i32, i32);
fn apply(m: &[i32; 4], coord: Coord) -> Coord {
    let (u, v) = coord;
    (m[0] * u + m[1] * v, m[2] * u + m[3] * v)
}
fn find_coordinate_for(
    node: usize,
    graph: &HashMap<usize, HashSet<usize>>,
    must_match: Vec<(usize, Coord)>,
) -> Coord {
    let grid = relative_grid(graph);
    let results: HashSet<Coord> = [
        [1, 0, 0, 1],
        [-1, 0, 0, 1],
        [1, 0, 0, -1],
        [-1, 0, 0, -1],
        [0, 1, 1, 0],
        [0, -1, 1, 0],
        [0, 1, -1, 0],
        [0, -1, -1, 0],
    ]
    .iter()
    .filter_map(|m| {
        let (id, coord) = must_match[0];
        let p = apply(m, grid[&id]);
        let shift = (coord.0 - p.0, coord.1 - p.1);
        let at = |id: usize| {
            let p = apply(m, grid[&id]);
            (p.0 + shift.0, p.1 + shift.1)
        };
        must_match
            .iter()
            .all(|&(id_1, coord)| at(id_1) == coord)
            .then(|| at(node))
    })
    .collect();
    results.into_iter().next().unwrap()
}

fn relative_grid(graph: &HashMap<usize, HashSet<usize>>) -> HashMap<usize, Coord> {
    let grid_size = graph.len().isqrt() as i32;
    if (grid_size * grid_size) as usize != graph.len() {
        panic!("Not a square grid")
    }

    let corners: Vec<usize> = graph
        .iter()
        .filter(|(_, n)| n.len() == 2)
        .map(|(id, _)| *id)
        .collect();
    let a = corners[0];
    let from_a = distances(a, graph);
    let b = corners
        .iter()
        .find(|&&c| from_a[&c] == grid_size - 1)
        .unwrap();
    let from_b = distances(*b, graph);

    graph
        .keys()
        .map(|&node| {
            let (da, db) = (from_a[&node], from_b[&node]);
            (
                node,
                (
                    (da - db + grid_size - 1) / 2,
                    (da + db - (grid_size - 1)) / 2,
                ),
            )
        })
        .collect()
}

fn distances(node: usize, graph: &HashMap<usize, HashSet<usize>>) -> HashMap<usize, i32> {
    let mut distance: HashMap<usize, i32> = HashMap::from([(node, 0)]);
    let mut queue = VecDeque::from([(node, 0)]);
    while let Some((node, dist)) = queue.pop_front() {
        for neighbour in graph.get(&node).unwrap().iter() {
            if distance.contains_key(neighbour) {
                continue;
            }
            distance.insert(*neighbour, dist + 1);
            queue.push_back((*neighbour, dist + 1));
        }
    }
    distance
}

fn center(graph: &HashMap<usize, HashSet<usize>>) -> usize {
    let mut graph = graph.clone();
    while graph.len() > 1 {
        graph = remove_outer_layer(&graph);
    }
    graph.keys().sum()
}

fn graph(input: &str) -> HashMap<usize, HashSet<usize>> {
    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in BufReader::new(File::open(input).expect("Could not read file"))
        .lines()
        .flatten()
    {
        let (node, connections) = line.split_once("-").unwrap();
        let connections = connections
            .split(',')
            .map(|str| str.parse::<usize>().unwrap())
            .collect::<Vec<usize>>();
        let node = node.parse::<usize>().unwrap();
        if !graph.contains_key(&node) {
            graph.insert(node, HashSet::new());
        }
        graph.get_mut(&node).unwrap().extend(connections.iter());
        for connection in connections.iter() {
            if !graph.contains_key(&connection) {
                graph.insert(*connection, HashSet::new());
            }
            graph.get_mut(&connection).unwrap().insert(node);
        }
    }
    graph
}

fn remove_outer_layer(graph: &HashMap<usize, HashSet<usize>>) -> HashMap<usize, HashSet<usize>> {
    let mut result = graph.clone();
    let outer = graph
        .iter()
        .filter(|(_, c)| c.len() < 4)
        .map(|(n, _)| n)
        .collect::<HashSet<&usize>>();

    for (node, connections) in graph.iter() {
        if outer.contains(node) {
            result.remove(node);
            continue;
        }
        for connection in connections.iter() {
            if outer.contains(connection) {
                result.get_mut(node).unwrap().remove(connection);
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[ignore]
    #[test]
    fn run_day() {
        solve();
    }

    #[ignore]
    #[test]
    fn real_a() {
        let input = "src/day6/input.txt";
        assert_eq!(1079, part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day6/input.txt";
        assert_eq!("31,40", part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day6/test-input.txt";
        let result = part_a(input);
        assert_eq!(6, result);
    }

    #[ignore]
    #[test]
    fn part_b_test_input() {
        let input = "src/day6/test-input.txt";
        let result = part_b(input);
        assert_eq!("", result);
    }
}
