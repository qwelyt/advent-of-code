use crate::util::time;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    println!("== Day 1 ==");
    let input = "src/day1/input.txt";
    time(part_a, input, "A");
    time(part_b, input, "B");
}

fn part_a(input: &str) -> i32 {
    let mut v = parse_input(input);
    v.sort_by(|a, b| b.1.cmp(&a.1));
    let sum = v.iter().take(3).map(|e| e.0).product();

    //println!("{:?}", id_count);
    //println!("{:?}", v);
    sum
}

fn part_b(input: &str) -> i32 {
    let mut v = parse_input(input);
    v.sort_by(|a, b| a.1.cmp(&b.1));
    let sum = v.iter().take(3).map(|e| e.0).product();

    sum
}

fn parse_input(input: &str) -> Vec<(i32, u8)> {
    let mut id_count: HashMap<i32, u8> = HashMap::new();
    let open = File::open(input).expect("Could not read file");
    for line in BufReader::new(open).lines().flatten() {
        let id = line.parse::<i32>().unwrap();
        *id_count.entry(id).or_insert(0) += 1;
    }

    id_count
        .iter()
        .map(|e| (*e.0, *e.1))
        .collect::<Vec<(i32, u8)>>()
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
        let input = "src/day1/input.txt";
        assert_eq!(33712536, part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day1/input.txt";
        assert_eq!(39373224, part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day1/test-input.txt";
        let result = part_a(input);
        assert_eq!(186276, result);
    }

    #[test]
    fn part_b_test_input() {
        let input = "src/day1/test-input.txt";
        let result = part_b(input);
        assert_eq!(193050, result);
    }
}
