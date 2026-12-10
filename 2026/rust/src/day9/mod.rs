use crate::util::time;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    println!("== Day 9 ==");
    let input = "src/day9/input.txt";
    time(part_a, input, "A");
    time(part_b, input, "B");
}

fn part_a(input: &str) -> usize {
    print_time(&sweep(&parse(input)).unwrap())
}
fn part_b(input: &str) -> usize {
    let vec = connect(&sweep(&parse(input)).unwrap());
    // println!("Connected: {:?}", vec.len());
    // for l in vec.iter() {
    //     println!("{:?}", l);
    // }
    print_time(&vec)
}

const UP: u8 = 1;
const RIGHT: u8 = 2;
const DOWN: u8 = 4;
const LEFT: u8 = 8;
fn shapes() -> HashMap<char, u8> {
    HashMap::from([
        ('|', UP | DOWN),
        ('-', LEFT | RIGHT),
        ('7', LEFT | DOWN),
        ('F', RIGHT | DOWN),
        ('L', RIGHT | UP),
        ('J', LEFT | UP),
    ])
}

fn parse(input: &str) -> Vec<Vec<char>> {
    let grid: Vec<Vec<char>> = BufReader::new(File::open(input).expect("Could not read file"))
        .lines()
        .flatten()
        .map(|s| s.chars().collect::<Vec<char>>())
        .collect();
    grid
}

fn sweep(orig: &Vec<Vec<char>>) -> Option<Vec<Vec<char>>> {
    let mut grid: Vec<Vec<char>> = orig.clone();
    let shapes = shapes();

    let mut updating = true;
    while updating {
        updating = false;
        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                let current = grid[row][col];
                match current {
                    '#' | '|' | '-' | 'F' | '7' | 'L' | 'J' => continue, // Known, do nothing with it.
                    '.' => match possible(&grid, &shapes, row, col).as_slice() {
                        [] => return None,
                        [ch] => {
                            grid[row][col] = *ch;
                            updating = true;
                        }
                        _ => {}
                    },
                    _ => {
                        panic!("Unknown: {:?}", current)
                    }
                }
            }
        }
        // println!();
        // for l in grid.iter() {
        //     println!("{:?}", l)
        // }
        // println!();
    }
    Some(grid)
}

fn possible(grid: &Vec<Vec<char>>, shapes: &HashMap<char, u8>, row: usize, col: usize) -> Vec<char> {
    let (must, cant) = test_neighbor(&grid, &shapes, row, col);
    shapes
        .iter()
        .filter(|(_, s)| **s & must == must && **s & cant == 0)
        .map(|(c, _)| *c)
        .collect::<Vec<char>>()
}

fn test_neighbor(
    grid: &Vec<Vec<char>>,
    shapes: &HashMap<char, u8>,
    row: usize,
    col: usize,
) -> (u8, u8) {
    let neighbor_test: [(isize, isize, u8, u8); 4] = [
        // (dY, dX, my_side, needed_neighbors_side
        (-1, 0, UP, DOWN),
        (0, 1, RIGHT, LEFT),
        (1, 0, DOWN, UP),
        (0, -1, LEFT, RIGHT),
    ];
    let mut must = 0;
    let mut cant = 0;
    for (dy, dx, mine, theirs) in neighbor_test.iter() {
        match mask_at(
            &grid,
            &shapes,
            row.checked_add_signed(*dy),
            col.checked_add_signed(*dx),
        ) {
            None => {}
            Some(m) if m & theirs != 0 => must = must | mine,
            Some(_) => cant = cant | mine,
        }
    }
    (must, cant)
}

fn mask_at(
    grid: &Vec<Vec<char>>,
    shapes: &HashMap<char, u8>,
    y: Option<usize>,
    x: Option<usize>,
) -> Option<u8> {
    if y.is_none() || x.is_none() {
        return Some(0);
    }
    let y = y.unwrap();
    let x = x.unwrap();
    if y >= grid.len() || x >= grid[y].len() {
        return Some(0);
    }
    if grid[y][x] == '#' {
        return Some(0);
    }
    if grid[y][x] == '.' {
        return None;
    }
    shapes.get(&grid[y][x]).map(|s| *s)
}

fn print_time(grid: &Vec<Vec<char>>) -> usize {
    let shapes = HashMap::from([('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)]);
    let top_diff_add = 1;
    let left_diff_add = 1000;

    let mut time = 0;

    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            let current = grid[row][col];
            if let Some(&s) = shapes.get(&current) {
                let td_cost = top_diff_add * row;
                let ld_cost = left_diff_add * col;
                let cost = s * (1 + td_cost + ld_cost);
                time += cost;
            }
        }
    }
    time
}

fn connect(orig: &Vec<Vec<char>>) -> Vec<Vec<char>> {
    let one_great_loop_len = orig.iter().flat_map(|v| v).filter(|c| **c != '#').count();
    let shapes = shapes();

    let mut stack = vec![orig.clone()];
    while let Some(grid) = stack.pop() {
        let Some(grid) = sweep(&grid) else { continue };
        if short(&grid, &shapes, one_great_loop_len) {
            continue;
        }
        let p = (0..grid.len())
            .flat_map(|r| (0..grid[r].len()).map(move |c| (r,c)))
            .filter(|&(r, c)| grid[r][c] == '.')
            .min_by_key(|&(r, c)| possible(&grid, &shapes, r, c).len());
        let Some((row,col)) = p else { return grid };
        for c in possible(&grid, &shapes, row, col).iter() {
            let mut next = grid.clone();
            next[row][col] = *c;
            stack.push(next);
        }
    }

    vec![]
}

fn short(grid: &Vec<Vec<char>>, shapes: &HashMap<char, u8>, goal_len: usize) -> bool {
    let mut seen = HashSet::new();
    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            if seen.contains(&(row, col)) || !shapes.contains_key(&grid[row][col]) {
                continue;
            }
            match trace(grid, shapes, (row, col)) {
                (false, tiles) if tiles.len() < goal_len => return true,
                (_, tiles) => seen.extend(tiles),
            }
        }
    }
    false
}

fn trace(
    grid: &Vec<Vec<char>>,
    shapes: &HashMap<char, u8>,
    start: (usize, usize),
) -> (bool, HashSet<(usize, usize)>) {
    let mut seen = HashSet::new();
    let step: fn(u8) -> (isize, isize, u8) = |dir| match dir {
        UP => (-1, 0, DOWN),
        RIGHT => (0, 1, LEFT),
        DOWN => (1, 0, UP),
        LEFT => (0, -1, RIGHT),
        _ => panic!("invalid direction"),
    };

    let mut row = start.0;
    let mut col = start.1;
    let mut came_from = 0;
    loop {
        seen.insert((row, col));
        let enter = shapes[&grid[row][col]] & !came_from;
        let exit = enter & enter.wrapping_neg();
        let (dy, dx, go_to) = step(exit);
        let (Some(r), Some(c)) = (row.checked_add_signed(dy), col.checked_add_signed(dx)) else {
            return (true, seen);
        };
        if grid[r][c] == '.' {
            return (true, seen);
        }
        if (r, c) == (start) {
            return (false, seen);
        }
        (row, col, came_from) = (r, c, go_to);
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
        let input = "src/day9/input.txt";
        assert_eq!(7975420938, part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day9/input.txt";
        assert_eq!(8776924393, part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day9/test-input.txt";
        let result = part_a(input);
        assert_eq!(290521, result);
    }

    #[test]
    fn part_a_test_input2() {
        let input = "src/day9/test-input2.txt";
        let result = part_a(input);
        assert_eq!(1853455, result);
    }

    #[test]
    fn test_print_time() {
        let grid: Vec<Vec<char>> = vec![
            vec!['F', '-', '7'],
            vec!['|', '#', '|'],
            vec!['L', '-', 'J'],
        ];
        let result = print_time(&grid);
        assert_eq!(50104, result);
    }

    #[test]
    fn part_b_test_input() {
        let input = "src/day9/test-input.txt";
        let result = part_b(input);
        assert_eq!(662985, result);
    }
    #[test]
    fn part_b_test_input2() {
        let input = "src/day9/test-input2.txt";
        let result = part_b(input);
        assert_eq!(2663193, result);
    }
}
