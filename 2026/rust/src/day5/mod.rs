use crate::util::{bench, time, timed};
use std::collections::{BinaryHeap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    let run_slow = false;
    println!("== Day 5 ==");
    let input = "src/day5/input.txt";
    if run_slow {
        time(part_a, input, "A recursive ");
        time(part_a2, input, "A vec heap  ");
        time(part_a4, input, "A vec no set");
    }
    time(part_a3, input, "A");
    if run_slow {
        time(part_b, input, "B");
        time(part_b2, input, "B");
    }
    time(part_b3, input, "B");

    // println!("vecdeque: {:?}", bench(100_000, || part_a3(input)));
    // println!("vec no set: {:?}", bench(100_000, || part_a4(input)));
}

#[derive(Debug, Ord, Eq, PartialEq, PartialOrd)]
enum Button {
    Value(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl Button {
    fn parse(s: &str) -> Self {
        match s {
            "bksp" => Button::Bksp,
            "oct" => Button::Oct,
            _ => {
                if s.len() == 1 {
                    Button::Value(s.parse::<usize>().unwrap())
                } else if s.starts_with("/") {
                    Button::Divide(s[1..].parse::<usize>().unwrap())
                } else if s.starts_with("*") {
                    Button::Multiply(s[1..].parse::<usize>().unwrap())
                } else if s.contains("->") {
                    let (from, to) = s.split_once("->").unwrap();
                    Button::Replace(from.parse::<usize>().unwrap(), to.parse::<usize>().unwrap())
                } else {
                    panic!("Bad input: {}", s);
                }
            }
        }
    }

    fn apply(&self, val: usize) -> usize {
        match self {
            Button::Value(v) => val * 10 + v,
            Button::Multiply(v) => val * v,
            Button::Divide(v) => val / v,
            Button::Replace(from, to) => val
                .to_string()
                .replace(from.to_string().as_str(), to.to_string().as_str())
                .parse::<usize>()
                .unwrap(),
            Button::Oct => {
                let (mut n, mut place, mut out) = (val, 1, 0);
                while n > 0 {
                    out += (n & 7) * place;
                    place *= 10;
                    n >>= 3;
                }
                out
                // format!("{val:o}").parse::<usize>().unwrap() // simple but slow
            }
            Button::Bksp => val / 10,
        }
    }
}
fn part_a(input: &str) -> usize {
    find_numbers(0, 3, &parse(input)).iter().sum()
}
fn part_a2(input: &str) -> usize {
    find_3button_numbers(0, &parse(input)).iter().sum()
}
fn part_a3(input: &str) -> usize {
    find_3button_numbers2(0, &parse(input)).iter().sum()
}

fn part_a4(input: &str) -> usize {
    find_3button_numbers3(0, &parse(input))
}

fn part_b(input: &str) -> usize {
    find_4digit_numbers(0, &parse(input)).iter().sum()
}
fn part_b2(input: &str) -> usize {
    find_4digit_numbers2(0, &parse(input)).iter().sum()
}
fn part_b3(input: &str) -> usize {
    find_4digit_numbers3(0, &parse(input))
}

fn parse(input: &str) -> Vec<Button> {
    BufReader::new(File::open(input).expect("Could not read file"))
        .lines()
        .flatten()
        .map(|s| s.replace("[", "").replace("]", ""))
        .map(|l| {
            l.split(' ')
                .map(|s| Button::parse(s))
                .collect::<Vec<Button>>()
        })
        .flat_map(|l| l)
        .collect::<Vec<Button>>()
}

// Recursive and blows the stack if you increase the number of presses
fn find_numbers(start: usize, presses: usize, buttons: &Vec<Button>) -> HashSet<usize> {
    let mut numbers = HashSet::new();
    numbers.insert(start);
    if presses == 0 {
        return numbers;
    }

    let mut heap = BinaryHeap::from_iter(buttons.iter());
    while let Some(b) = heap.pop() {
        let v = b.apply(start);
        let found = find_numbers(v, presses - 1, buttons);
        numbers.extend(found);
    }

    numbers
}
fn find_3button_numbers(start: usize, buttons: &Vec<Button>) -> HashSet<usize> {
    let mut numbers = HashSet::new();
    numbers.insert(start);

    let mut heap = vec![(start, 3)];
    while let Some((value, presses)) = heap.pop() {
        if presses == 0 {
            continue;
        }
        for button in buttons.iter() {
            let v = button.apply(value);
            numbers.insert(v);
            heap.push((v, presses - 1));
        }
    }
    numbers
}
fn find_3button_numbers2(start: usize, buttons: &Vec<Button>) -> HashSet<usize> {
    let mut numbers = HashSet::from([start]);
    let mut q = VecDeque::from([(start, 3)]);

    while let Some((value, presses)) = q.pop_front() {
        numbers.insert(value);
        if presses == 0 {
            continue;
        }
        for button in buttons.iter() {
            let v = button.apply(value);
            if numbers.insert(v) {
                q.push_back((v, presses - 1));
            }
        }
    }
    numbers
}
fn find_3button_numbers3(start: usize, buttons: &Vec<Button>) -> usize {
    let bl = buttons.len();
    let mut numbers = Vec::with_capacity(1 + bl + bl * bl + bl * bl * bl);
    numbers.push(start);

    let mut start = start;
    for _ in 0..3 {
        let end = numbers.len();
        for i in start..end {
            let v = numbers[i];
            for b in buttons {
                numbers.push(b.apply(v));
            }
        }
        start = end;
    }

    numbers.sort_unstable();
    numbers.dedup();
    numbers.iter().sum()
}

fn find_4digit_numbers(start: usize, buttons: &Vec<Button>) -> HashSet<usize> {
    let mut numbers = HashSet::from([start]);
    let mut heap = vec![start];

    while let Some(value) = heap.pop() {
        for button in buttons.iter() {
            let v = button.apply(value);
            if numbers.contains(&v) || v > 9999 {
                continue;
            }
            numbers.insert(v);
            heap.push(v);
        }
    }
    numbers
}
fn find_4digit_numbers2(start: usize, buttons: &Vec<Button>) -> HashSet<usize> {
    let mut numbers = HashSet::from([start]);
    let mut q = VecDeque::from([start]);

    while let Some(value) = q.pop_front() {
        for button in buttons.iter() {
            let v = button.apply(value);
            if v > 9999 {
                continue;
            }
            if numbers.insert(v) {
                q.push_back(v);
            }
        }
    }
    numbers
}

fn find_4digit_numbers3(start: usize, buttons: &Vec<Button>) -> usize {
    let mut sum = start;
    let mut seen = vec![false; 9999 + 1];
    seen[start] = true;
    let mut stack = vec![start];
    while let Some(value) = stack.pop() {
        for button in buttons {
            let v = button.apply(value);
            if v > 9999 || seen[v] {
                continue;
            }
            seen[v] = true;
            stack.push(v);
            sum += v;
        }
    }
    sum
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
        let input = "src/day5/input.txt";
        assert_eq!(24710, part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day5/input.txt";
        assert_eq!(41211994, part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day5/test-input.txt";
        let result = part_a(input);
        assert_eq!(4268, result);
    }

    #[test]
    fn part_b_test_input() {
        let input = "src/day5/test-input.txt";
        let result = part_b(input);
        assert_eq!(35332647, result);
    }

    #[test]
    fn button_test() {
        for test in vec![
            (0, Button::Value(3), 3),
            (2, Button::Value(0), 20),
            (20, Button::Value(8), 208),
            (2, Button::Multiply(6), 12),
            (0, Button::Multiply(6), 0),
            (1, Button::Multiply(2), 2),
            (118, Button::Divide(7), 16),
            (16, Button::Divide(7), 2),
            (1, Button::Divide(2), 0),
            (8, Button::Divide(2), 4),
            (81, Button::Divide(2), 40),
            (2, Button::Replace(0, 1), 2),
            (2, Button::Replace(2, 1), 1),
            (42, Button::Oct, 52),
            (123, Button::Oct, 173),
            (173, Button::Oct, 255),
            (42, Button::Bksp, 4),
            (2, Button::Bksp, 0),
        ]
        .iter()
        {
            let result = test.1.apply(test.0);
            if test.2 != result {
                println!("{:?}", test);
            }
            assert_eq!(test.2, result);
        }
    }
}
