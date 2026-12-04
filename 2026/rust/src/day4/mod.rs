use crate::util::time;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    let run_all = false;
    println!("== Day 4 ==");
    let input = "src/day4/input.txt";
    if run_all {
        time(part_a, input, "A");
    }
    time(part_a_2, input, "A");
    if run_all {
        time(part_b, input, "B");
    }
    time(part_b_2, input, "B");
}

fn part_a(input: &str) -> i32 {
    BufReader::new(File::open(input).expect("Could not read file"))
        .lines()
        .flatten()
        .map(|l| l.chars().collect::<Vec<char>>())
        .map(|v| instructions(&v))
        .map(|t| t.0)
        .sum()
}
fn part_a_2(input: &str) -> i32 {
    BufReader::new(File::open(input).expect("Could not read file"))
        .lines()
        .flatten()
        .map(|l| l.chars().collect::<Vec<char>>())
        .map(|v| chunk(&v))
        .map(|t| t as i32)
        .sum()
}

fn part_b(input: &str) -> i32 {
    reduce(&parse(input)).len() as i32
}

fn part_b_2(input: &str) -> i32 {
    chunk(&parse(input)) as i32
}
fn parse(input: &str) -> Vec<char> {
    BufReader::new(File::open(input).expect("Could not read file"))
        .lines()
        .flatten()
        .map(|l| l.chars().collect::<Vec<char>>())
        .flat_map(|l| l)
        .collect::<Vec<char>>()
}

fn instructions(barcode: &Vec<char>) -> (i32, Vec<char>) {
    if !barcode.contains(&'?') {
        // Simple case, no unknowns
        for i in 1..=barcode.len() {
            let slice = &barcode[0..i];
            let repeats = barcode.len().div_ceil(slice.len());
            let mut rep = slice.repeat(repeats);
            rep.truncate(barcode.len());
            if rep.eq(barcode) {
                return (i as i32, barcode.clone());
            }
        }
    } else {
        let mut needed = i32::MAX;
        let mut new_code = barcode.clone();
        let known: HashSet<&char> = HashSet::from_iter(barcode.iter().filter(|c| *c != &'?'));
        if known.len() < 2 {
            // We either have ???? or we have ??b???. And then we know that we only need 1 instruction repeated.
            return (1, new_code);
        }

        // Bastard Dijkstra
        let mut seen = HashSet::new();
        let mut heap: BinaryHeap<Vec<char>> = BinaryHeap::new();
        heap.push(barcode.clone());
        while let Some(current) = heap.pop() {
            if !current.contains(&'?') {
                if seen.contains(&current) {
                    continue;
                }
                seen.insert(current.clone());
                let (cost, _) = instructions(&current);
                if cost < needed {
                    needed = cost;
                    new_code = current;
                }
                continue;
            }

            for c in known.iter() {
                let mut sub = current
                    .iter()
                    .take_while(|c| c != &&'?')
                    .map(|c| *c)
                    .collect::<Vec<char>>();
                sub.push(**c);
                let mut rest: Vec<char> = current[sub.len()..current.len()]
                    .iter()
                    .map(|c| *c)
                    .collect::<Vec<char>>();
                sub.append(&mut rest);
                heap.push(sub);
            }
        }

        //println!("{:?}", seen.len());
        //println!("{:?} _ {:?}", needed, new_code);
        return (needed, new_code);
    }

    (i32::MAX, barcode.clone())
}

fn reduce(barcode: &Vec<char>) -> Vec<char> {
    //let string = barcode.iter().collect::<String>();
    //println!("{:?}", string);
    let mut start = 0;
    for (i, c) in barcode.iter().enumerate() {
        if c != &'?' {
            start = i + 1;
            break;
        }
    }
    for i in start..=barcode.len() {
        let slice = &barcode[0..i];
        let repeats = barcode.len().div_ceil(slice.len());
        let mut rep = slice.repeat(repeats);
        rep.truncate(barcode.len());
        if possible_equal(&barcode, &rep) {
            return slice.to_vec();
        }
    }
    panic!()
}

fn possible_equal(barcode: &&Vec<char>, candidate: &Vec<char>) -> bool {
    for i in 0..barcode.len() {
        let b = barcode[i];
        let c = candidate[i];
        if c == '?' || b == '?' {
            continue;
        }
        if c != b {
            return false;
        }
    }
    true
}
fn chunk(barcode: &Vec<char>) -> usize {
    for chunk_size in 1..(barcode.len() + 1) {
        if valid_chunk_size(barcode, chunk_size) {
            return chunk_size;
        }
    }
    usize::MAX
}

fn valid_chunk_size(barcode: &Vec<char>, chunk_size: usize) -> bool {
    for offset in 0..chunk_size {
        if !consistent_char(barcode, offset, chunk_size) {
            return false;
        }
    }
    true
}

fn consistent_char(barcode: &Vec<char>, offset: usize, chunk_size: usize) -> bool {
    let mut chars = HashSet::new();
    for i in (offset..barcode.len()).step_by(chunk_size) {
        let c = barcode[i];
        if c != '?' {
            chars.insert(c);
            if chars.len() > 1 {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[ignore]
    #[test]
    fn run_day() {
        solve();
    }

    #[ignore]
    #[test]
    fn real_a() {
        let input = "src/day4/input.txt";
        assert_eq!(7936, part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day4/input.txt";
        assert_eq!(1532, part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day4/test-input.txt";
        let result = part_a(input);
        assert_eq!(16, result);
    }

    #[test]
    fn part_a_test_multi() {
        let tests = HashMap::from([
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
            ("r??b?", 2),
            ("???r?b", 3),
        ]);
        for (str, &expected) in tests.iter() {
            let c = str.chars().collect::<Vec<char>>();
            let (result, _) = instructions(&c);
            assert_eq!(expected, result);
        }
    }

    #[test]
    fn part_b_test_input() {
        let input = "src/day4/test-input2.txt";
        let result = part_b(input);
        assert_eq!(16, result);
    }
}
