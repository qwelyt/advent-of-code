use crate::util::time;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    println!("== Day 11 ==");
    let input = "src/day11/input.txt";
    time(part_a, input, "A");
    time(part_b, input, "B");
}

fn part_a(input: &str) -> usize {
    let graph = graph(input);
    let paths = bfs(&graph, "you", "out");
    paths.len()
}

fn part_b(input: &str) -> usize {
    let graph = number_graph(input);
    let start = as_number("svr");
    let mut visited = vec![false; graph.len() + 1];
    visited[start] = true;

    mutating_dfs_number(
        &graph,
        &vec![as_number("fft"), as_number("dac")],
        start,
        as_number("out"),
        &mut visited,
        &mut HashMap::new(),
    )
}

fn graph(input: &str) -> HashMap<String, Vec<String>> {
    let edges = edges(input);
    let mut graph = HashMap::new();
    for (from, to) in edges {
        if !graph.contains_key(&from) {
            graph.insert(from.clone(), Vec::new());
        }
        graph.get_mut(&from).unwrap().append(to.clone().as_mut());
    }
    graph
}
fn number_graph(input: &str) -> Vec<Vec<usize>> {
    let edges = edges(input);
    let max_len = as_number("zzz");
    let mut graph = vec![Vec::new(); max_len];
    for (from, to) in edges {
        let from = as_number(from.as_str());
        let to = to.iter().map(|s| as_number(s)).collect::<Vec<usize>>();
        graph[from].extend(to);
    }
    graph
}

fn as_number(str: &str) -> usize {
    let bytes = str.as_bytes();
    (bytes[0] - b'a') as usize * 26 * 26
        + (bytes[1] - b'a') as usize * 26
        + (bytes[2] - b'a') as usize
}

fn edges(input: &str) -> Vec<(String, Vec<String>)> {
    let edges = File::open(input)
        .map(BufReader::new)
        .map(|reader| {
            reader
                .lines()
                .flatten()
                .map(|line| {
                    let (from, tos) = line.split_once(":").expect("Line should have a :");
                    let to = tos
                        .split(" ")
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string())
                        .collect::<Vec<String>>();
                    (from.to_string(), to)
                })
                .collect::<Vec<(String, Vec<String>)>>()
        })
        .expect("Should have input");
    edges
}

fn bfs(graph: &HashMap<String, Vec<String>>, start: &str, end: &str) -> Vec<Vec<String>> {
    let mut q: VecDeque<(&str, HashSet<&str>, Vec<String>)> = VecDeque::new();
    let beginning = (start, HashSet::from([start]), vec![start.to_string()]);
    q.push_back(beginning);

    let mut paths = Vec::new();
    while !q.is_empty() {
        let (current, visited, path) = q.pop_front().unwrap();
        if current == end {
            paths.push(path.clone());
            continue;
        }

        // println!("{:?}", current);
        for next in graph.get(current).unwrap() {
            if !visited.contains(next.as_str()) {
                let mut new_visited = visited.clone();
                new_visited.insert(next);

                let mut new_path = path.clone();
                new_path.push(next.clone());
                q.push_back((next.as_str(), new_visited, new_path));
            }
        }
    }
    paths
}

fn _mutating_dfs<'a>(
    graph: &'a HashMap<String, Vec<String>>,
    current: &str,
    end: &str,
    visited: &mut HashSet<&'a str>,
    path: &mut Vec<&'a str>,
    all_paths: &mut Vec<Vec<&'a str>>,
) {
    if current == end {
        all_paths.push(path.clone());
        return;
    }

    if let Some(branches) = graph.get(current) {
        for next in branches {
            if !visited.contains(next.as_str()) {
                visited.insert(next);
                path.push(next);

                _mutating_dfs(graph, next, end, visited, path, all_paths);
                path.pop();
                visited.remove(next.as_str());
            }
        }
    }
}
fn mutating_dfs_number(
    graph: &Vec<Vec<usize>>,
    must_visit: &Vec<usize>,
    current: usize,
    end: usize,
    visited: &mut Vec<bool>,
    memo: &mut HashMap<(usize, usize), usize>,
) -> usize {
    let mask: usize = must_visit
        .iter()
        .enumerate()
        .filter(|(_, &v)| !visited[v])
        .map(|(i, _)| 1 << i)
        .sum();
    let memo_key = (current, mask);
    if let Some(&count) = memo.get(&memo_key) {
        return count;
    }

    if current == end {
        return if mask == 0 { 1 } else { 0 };
    }

    let mut total_paths = 0;
    for &next in graph[current].iter() {
        if !visited[next] {
            visited[next] = true;
            total_paths += mutating_dfs_number(graph, must_visit, next, end, visited, memo);
            visited[next] = false;
        }
    }
    memo.insert(memo_key, total_paths);
    total_paths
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
        let input = "src/day11/input.txt";
        assert_eq!(574, part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day11/input.txt";
        assert_eq!(306594217920240, part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day11/test-input.txt";
        let result = part_a(input);
        assert_eq!(5, result);
    }

    #[test]
    fn part_b_test_input() {
        let input = "src/day11/test-input2.txt";
        let result = part_b(input);
        assert_eq!(2, result);
    }
}
