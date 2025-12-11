use crate::util::time;
use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    println!("== Day 10 ==");
    let input = "src/day10/input.txt";
    time(part_a, input, "A");
    time(part_b, input, "B");
}

fn part_a(input: &str) -> usize {
    parse(input)
        .iter()
        .map(|machine| fewest_lamp_presses(machine))
        .filter(Option::is_some)
        .map(Option::unwrap)
        .sum()
}

fn part_b(input: &str) -> usize {
    parse(input)
        .iter()
        .map(|machine| fewest_joltage_presses(machine))
        .filter(Option::is_some)
        .map(Option::unwrap)
        .sum()
}

fn fewest_lamp_presses(machine: &Machine) -> Option<usize> {
    let start = vec![false; machine.lamps.len()];

    if start == machine.lamps {
        return Some(0);
    }

    let mut q: VecDeque<(Vec<bool>, usize)> = VecDeque::new();
    let mut visited: HashMap<Vec<bool>, usize> = HashMap::new();
    q.push_back((start.clone(), 0));
    visited.insert(start.clone(), 0);

    // BFS
    while let Some((current_state, presses)) = q.pop_front() {
        for button in machine.buttons.iter() {
            let mut next = current_state.clone();
            for &lamp in button.controls.iter() {
                next[lamp] = !next[lamp];
            }

            if next == machine.lamps {
                return Some(presses + 1);
            }

            if !visited.contains_key(&next) {
                visited.insert(next.clone(), presses + 1);
                q.push_back((next.clone(), presses + 1));
            }
        }
    }
    None
}

fn fewest_joltage_presses(machine: &Machine) -> Option<usize> {
    let start = vec![0; machine.joltages.len()];
    if start == machine.joltages {
        return Some(0);
    }
    let mut q: VecDeque<(Vec<usize>, usize)> = VecDeque::new();
    let mut visited: HashMap<Vec<usize>, usize> = HashMap::new();
    q.push_back((start.clone(), 0));
    visited.insert(start.clone(), 0);
    while let Some((current_state, presses)) = q.pop_front() {
        for button in machine.buttons.iter() {
            let mut next = current_state.clone();
            for &lamp in button.controls.iter() {
                next[lamp] += 1;
            }

            if next == machine.joltages {
                return Some(presses + 1);
            }

            if !visited.contains_key(&next) {
                visited.insert(next.clone(), presses + 1);
                q.push_back((next.clone(), presses + 1));
            }
        }
    }
    None
}

fn parse(input: &str) -> Vec<Machine> {
    File::open(input)
        .map(BufReader::new)
        .map(|reader| {
            reader
                .lines()
                .flatten()
                .map(|line| Machine::parse(line))
                .collect::<Vec<Machine>>()
        })
        .expect("Should have input")
}

fn parse_line(line: String) -> (Vec<bool>, Vec<Vec<usize>>, Vec<usize>) {
    let split = line.split(" ").collect::<Vec<&str>>();
    let lamps = split
        .first()
        .map(|&str| &str[1..str.len() - 1])
        .map(|str| {
            str.chars()
                .map(|c| match c {
                    '.' => false,
                    '#' => true,
                    _ => false,
                })
                .collect::<Vec<bool>>()
        })
        .expect("Should have first");
    let joltages = split
        .last()
        .map(|&str| &str[1..str.len() - 1])
        .map(|str| {
            str.split(",")
                .map(|c| c.parse::<usize>().unwrap())
                .collect::<Vec<usize>>()
        })
        .expect("Should have last");

    let buttons = split
        .iter()
        .skip(1)
        .take(split.len() - 2)
        .map(|&str| &str[1..str.len() - 1])
        .map(|str| {
            str.split(",")
                .map(|c| c.parse::<usize>().unwrap())
                .collect::<Vec<usize>>()
        })
        .collect::<Vec<Vec<usize>>>();

    (lamps, buttons, joltages)
}

#[derive(Debug)]
struct Machine {
    lamps: Vec<bool>,
    buttons: Vec<Button>,
    joltages: Vec<usize>,
}

impl Machine {
    fn parse(line: String) -> Machine {
        let split = line.split(" ").collect::<Vec<&str>>();
        let lamps = split
            .first()
            .map(|&str| &str[1..str.len() - 1])
            .map(|str| {
                str.chars()
                    .map(|c| match c {
                        '.' => false,
                        '#' => true,
                        _ => false,
                    })
                    .collect::<Vec<bool>>()
            })
            .expect("Should have first");
        let joltages = split
            .last()
            .map(|&str| &str[1..str.len() - 1])
            .map(|str| {
                str.split(",")
                    .map(|c| c.parse::<usize>().unwrap())
                    .collect::<Vec<usize>>()
            })
            .expect("Should have last");

        let buttons = split
            .iter()
            .skip(1)
            .take(split.len() - 2)
            .map(|&s| Button::parse(s))
            .collect::<Vec<Button>>();

        Self {
            lamps,
            buttons,
            joltages,
        }
    }
}

#[derive(Debug)]
struct Button {
    controls: Vec<usize>,
}

impl Button {
    fn parse(line: &str) -> Button {
        let x = &line[1..line.len() - 1];
        let controls: Vec<_> = x
            .split(",")
            .filter(|&str| !str.is_empty())
            .map(|c| c.parse::<usize>().unwrap())
            .collect();
        Self { controls }
    }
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
        let input = "src/day10/input.txt";
        assert_eq!(422, part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day10/input.txt";
        assert_eq!(0, part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day10/test-input.txt";
        let result = part_a(input);
        assert_eq!(7, result);
    }

    #[test]
    fn part_b_test_input() {
        let input = "src/day10/test-input.txt";
        let result = part_b(input);
        assert_eq!(33, result);
    }
}
