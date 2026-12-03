use crate::util::time;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    println!("== Day 3 ==");
    let input = "src/day3/input.txt";
    time(part_a, input, "A");
    time(part_b, input, "B");
}

fn part_a(input: &str) -> i32 {
    let map = parse(input);
    count_squares(&as_set(&map)) as i32
}

fn part_b(input: &str) -> i32 {
    let map = parse(input);
    count_rotated_squares(&as_set(&map)) as i32
}

fn parse(input: &str) -> Vec<Vec<char>> {
    BufReader::new(File::open(input).expect("Could not read file"))
        .lines()
        .flatten()
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>()
}

fn as_set(map: &Vec<Vec<char>>) -> HashSet<(usize, usize)> {
    //for l in map.iter() {
    //    println!("{:?}", l);
    //}
    let mut set = HashSet::new();
    for i in 0..map.len() {
        for ii in 0..map[i].len() {
            if map[i][ii] == '#' {
                set.insert((i, ii));
            }
        }
    }
    set
}

fn count_squares(set: &HashSet<(usize, usize)>) -> usize {
    let mut squares: HashSet<[(usize, usize); 4]> = HashSet::new();
    for a in set.iter() {
        for b in set.iter() {
            if a == b {
                continue;
            }
            let delta_d = b.1 as isize - a.1 as isize;
            if delta_d < 0 {
                continue;
            }
            let delta = delta_d as usize;

            let c = (a.0 + delta, a.1);
            let d = (a.0 + delta, b.1);

            if set.contains(&c) && set.contains(&d) {
                let mut square = [*a, *b, c, d];
                if HashSet::from(square).len() == 4 {
                    square.sort();
                    if is_square(&square) {
                        squares.insert(square);
                    }
                }
            }
        }
    }

    // for s in squares.iter() {
    //     println!("{:?}", s);
    // }
    squares.len()
}

fn is_square(square: &[(usize, usize); 4]) -> bool {
    let a = square[0];
    let b = square[1];
    let delta = b.1 as isize - a.1 as isize;

    if a.0 == b.0
        && (a.0 as isize + delta) as usize == square[2].0
        && (b.0 as isize + delta) as usize == square[3].0
        && a.1 == square[2].1
        && b.1 == square[3].1
    {
        return true;
    }

    false
}

fn count_rotated_squares(set: &HashSet<(usize, usize)>) -> usize {
    let mut squares: HashSet<[(usize, usize); 4]> = HashSet::new();
    for a in set.iter() {
        for b in set.iter() {
            if a == b {
                continue;
            }

            let delta_row_n = b.0 as isize - a.0 as isize;
            let delta_col_n = b.1 as isize - a.1 as isize;

            let c_n = (a.0 as isize + delta_col_n, a.1 as isize - delta_row_n);
            let d_n = (b.0 as isize + delta_col_n, b.1 as isize - delta_row_n);

            if c_n.0 < 0 || c_n.1 < 0 || d_n.0 < 0 || d_n.1 < 0 {
                continue;
            }

            let c = (c_n.0 as usize, c_n.1 as usize);
            let d = (d_n.0 as usize, d_n.1 as usize);

            if set.contains(&c) && set.contains(&d) {
                let mut square = [*a, *b, c, d];
                if HashSet::from(square).len() == 4 {
                    square.sort();
                    squares.insert(square);
                }
            }
        }
    }
    squares.len()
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
        let input = "src/day3/input.txt";
        assert_eq!(331, part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day3/input.txt";
        assert_eq!(1369, part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day3/test-input.txt";
        let result = part_a(input);
        assert_eq!(5, result);
    }

    #[test]
    fn part_a_test_multi() {
        let tests = HashMap::from([
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            ("#####\n#####\n#####\n#####\n#####", 30),
        ]);
        for (str, &expected) in tests.iter() {
            let map = str
                .lines()
                .map(|l| l.chars().collect::<Vec<char>>())
                .collect::<Vec<Vec<char>>>();

            let result = count_squares(&as_set(&map));
            assert_eq!(expected, result as i32);
        }
    }

    #[test]
    fn part_b_test_input() {
        let input = "src/day3/test-input.txt";
        let result = part_b(input);
        assert_eq!(0, result);
    }
    #[test]
    fn part_b_test_multi() {
        let tests = HashMap::from([
            ("#...#\n.....\n.....\n.....\n#...#", 1),
            (".#...\n....#\n.....\n#....\n...#.", 1),
            ("..#..\n.....\n#...#\n.....\n..#..", 1),
            (
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
                6,
            ),
            (
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
                6,
            ),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5),
            (
                "#######\n#######\n#######\n#######\n#######\n#######\n#######",
                196,
            ),
        ]);
        for (str, &expected) in tests.iter() {
            let map = str
                .lines()
                .map(|l| l.chars().collect::<Vec<char>>())
                .collect::<Vec<Vec<char>>>();

            let result = count_rotated_squares(&as_set(&map));
            assert_eq!(expected, result as i32);
        }
    }
}
