use crate::util::time;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    println!("== Day 2 ==");
    let input = "src/day2/input.txt";
    time(part_a, input, "A");
    time(part_b, input, "B");
}
const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
fn part_a(input: &str) -> i32 {
    steps(parse(input), WAYPOINTS)
}

fn part_b(input: &str) -> i32 {
    steps(rearrange(parse(input), WAYPOINTS), WAYPOINTS)
    // let program = parse(input);
    // let program_map = as_map(&program);
    // let order = step_order(&program, WAYPOINTS);
    // quick_steps(program_map, order)
}

fn as_map(v: &Vec<char>) -> HashMap<char, i32> {
    let mut map: HashMap<char, i32> = HashMap::new();
    for e in v.iter() {
        *map.entry(*e).or_insert(0) += 1;
    }
    map
}

fn rearrange(program: Vec<char>, waypoints: [char; 6]) -> Vec<char> {
    let map = as_map(&program);
    //println!("map {:?}", map);
    //println!("waypoints {:?}", waypoints);
    let mut rearrangements: Vec<char> = Vec::new();
    for i in (0..waypoints.len()).rev() {
        let p = (i+1)%waypoints.len();
        let w = &waypoints[p];
        //println!("p {:?}, w {:?}", p, w);
        let option = map.get(&w);
        if option.is_some() {
            for _ in 0..*option.unwrap() {
                rearrangements.push(*w);
            }
        }
    }
    //println!("rearrangements: {:?}", rearrangements);
    rearrangements
}

fn steps(program: Vec<char>, waypoints: [char; 6]) -> i32 {
    let mut steps = 0;
    let mut current_pos = 0;

    for next in program.iter() {
        //println!("At {:?} ({:?}) Next {:?}",current_pos, waypoints[current_pos], next);
        for i in 1..waypoints.len() {
            if *next == waypoints[current_pos] {
                //println!("Next is same as current");
                steps += waypoints.len() as i32;
                break;
            }
            steps = steps + 1;
            let pos = (current_pos + i) % waypoints.len();
            let possible = waypoints[pos];
            //println!("Steps {:?}. Possible {:?}", steps, possible);
            if possible == *next {
                //println!("Waypoint found");
                current_pos = pos;
                break;
            }
        }
    }

    steps
}
fn _quick_steps(program: HashMap<char, i32>, step_order: [char; 6]) -> i32 {
    let mut steps = 0;
    for (i, c) in step_order.iter().enumerate() {
        steps += program.get(c).unwrap() * 6 - i as i32
    }
    steps
}

fn parse(input: &str) -> Vec<char> {
    let open = File::open(input).expect("Could not read file");
    let lines = BufReader::new(open)
        .lines()
        .flatten()
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>();

    if lines.len() > 1 {
        panic!("Expected a single line");
    }
    lines[0].clone()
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
        let input = "src/day2/input.txt";
        assert_eq!(3969, part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day2/input.txt";
        assert_eq!(6463, part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day2/test-input.txt";
        let result = part_a(input);
        assert_eq!(16, result);
    }

    #[test]
    fn part_a_test_multi() {
        let tests = HashMap::from([("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)]);
        for (str, expected) in tests.iter() {
            let input = str.chars().collect::<Vec<char>>();
            let result = steps(input, WAYPOINTS);
            assert_eq!(*expected, result);
        }
    }

    #[test]
    fn part_b_test_input() {
        let input = "src/day2/test-input2.txt";
        let result = part_b(input);
        assert_eq!(32, result);
    }

    #[test]
    fn part_b_test_multi() {
        let tests = HashMap::from([
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ]);
        for (str, expected) in tests.iter() {
            let program = str.chars().collect::<Vec<char>>();
            let input = rearrange(program, WAYPOINTS);
            let result = steps(input, WAYPOINTS);
            assert_eq!(*expected, result);
        }
    }
}
