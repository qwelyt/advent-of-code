use crate::util::time;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    println!("== Day 11 ==");
    let input = "src/day11/input.txt";
    time(part_a, input, "A");
    time(part_b, input, "B");
}

fn part_a(input: &str) -> isize {
    let machine = Machine::parse(input);
    for i in machine.instructions.iter() {
        println!("{:?}", i);
    }

    machine.location_id(2026)
}

fn part_b(input: &str) -> isize {
    Machine::parse(input).location_ids_for_item(2026, (isize::MIN/2, isize::MAX/2))
}

#[derive(Debug, Eq, PartialEq, Clone, Copy, Hash)]
enum Operation {
    Add(isize),
    Sub(isize),
}
impl Operation {
    fn apply(&self, val: isize, condition: &Option<Condition>) -> isize {
        let do_it = if let Some(cond) = condition {
            cond.check(val)
        } else {
            true
        };

        if do_it {
            self.exec(val)
        } else {
            val
        }
    }
    fn exec(&self, val: isize) -> isize {
        match self {
            Operation::Add(v) => val + v,
            Operation::Sub(v) => v - val,
        }
    }
}
#[derive(Debug, Eq, PartialEq, Clone, Copy, Hash)]
enum Condition {
    GreaterThan(isize),
    LessThan(isize),
}
impl Condition {
    fn check(&self, val: isize) -> bool {
        match self {
            Condition::GreaterThan(v) => val > *v,
            Condition::LessThan(v) => val < *v,
        }
    }
}
struct Machine {
    instructions: Vec<(Operation, Option<Condition>)>,
}
impl Machine {
    fn parse(input: &str) -> Self {
        let instructions: Vec<(Operation, Option<Condition>)> =
            BufReader::new(File::open(input).expect("Could not read file"))
                .lines()
                .flatten()
                .map(|str| {
                    let s = str.split_once(" = ").unwrap().1;
                    if s.contains(" + ") {
                        let (_acc, op) = s.split_once(" + ").unwrap();
                        assert_eq!(_acc, "acc");
                        let (o, c) = if let Some((val, cond)) = op.split_once(" if ") {
                            (Operation::Add(val.parse().unwrap()), Self::parse_op(cond))
                        } else {
                            (Operation::Add(op.parse().unwrap()), None)
                        };
                        (o, c)
                    } else if s.contains(" - ") {
                        let (val, op) = s.split_once(" - ").unwrap();
                        let condition = if let Some((_acc, cond)) = op.split_once(" if ") {
                            assert_eq!(_acc, "acc");
                            Self::parse_op(cond)
                        } else {
                            None
                        };
                        return (Operation::Sub(val.parse().unwrap()), condition);
                    } else {
                        panic!("Unknown operation: {:?}", s)
                    }
                })
                .collect();
        Machine { instructions }
    }

    fn parse_op(cond: &str) -> Option<Condition> {
        let split = cond.split(" ").collect::<Vec<&str>>();
        assert_eq!(split.len(), 3);
        Some(match split[1] {
            "<" => Condition::LessThan(split[2].parse::<isize>().unwrap()),
            ">" => Condition::GreaterThan(split[2].parse::<isize>().unwrap()),
            _ => panic!("Invalid condition: {:?}", split),
        })
    }

    fn location_id(&self, item: isize) -> isize {
        let mut acc = item;
        for (operation, condition) in self.instructions.iter() {
            acc = operation.apply(acc, condition)
        }
        acc
    }

    fn location_ids_for_item(&self, item: isize, range: (isize, isize)) -> isize {
        let mut ranges = Vec::from([(range.0, range.1, 1)]);

        for (operation, condition) in self.instructions.iter() {
            let next = ranges
                .into_iter()
                .flat_map(|(from, to, count)| {
                    let (hit, miss) = match condition {
                        None => (Some((from, to)), None),
                        Some(Condition::LessThan(y)) => self.split(from, to, y - 1),
                        Some(Condition::GreaterThan(y)) => {
                            let (below, above) = self.split(from, to, *y);
                            (above, below)
                        }
                    };
                    let hit = hit.map(|(f, t)| match operation {
                        Operation::Add(x) => (f + x, t + x, count),
                        Operation::Sub(x) => (x - t, x - f, count),
                    });
                    let miss = miss.map(|(f, t)| (f, t, count));
                    hit.into_iter().chain(miss)
                })
                .collect();
            ranges = self.normalize(next);
        }

        ranges
            .iter()
            .filter(|(from, to, _count)| *from <= item && item <= *to)
            .map(|(_from, _to, count)| *count)
            .sum()
    }

    fn split(&self, from: isize, to: isize, at: isize) -> (Option<(isize, isize)>, Option<(isize, isize)>) {
        let low = (from <= at).then(|| (from, to.min(at)));
        let high = (to > at).then(|| (from.max(at + 1), to));
        (low, high)
    }

    fn normalize(&self, ranges: Vec<(isize, isize, isize)>) -> Vec<(isize, isize, isize)> {
        let mut events: Vec<(isize, isize)> = ranges
            .iter()
            .flat_map(|&(from, to, count)| [(from, count), (to + 1, -count)])
            .collect();
        events.sort_unstable();

        let mut out: Vec<(isize, isize, isize)> = Vec::new();
        let mut depth = 0;
        let mut start = isize::MIN;
        for (point, delta) in events {
            if depth != 0 && point > start {
                match out.last_mut() {
                    Some(last) if last.1 + 1 == start && last.2 == depth => last.1 = point - 1,
                    _ => out.push((start, point - 1, depth)),
                }
            }
            depth += delta;
            start = point;
        }
        out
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
        let input = "src/day11/input.txt";
        assert_eq!(5477127, part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day11/input.txt";
        assert_eq!(121508139197538, part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day11/test-input.txt";
        let result = part_a(input);
        assert_eq!(3545, result);
    }

    #[test]
    fn part_b_test_input() {
        let input = "src/day11/test-input.txt";
        let result = part_b(input);
        assert_eq!(40, result);
    }
}
