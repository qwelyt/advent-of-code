use std::cmp::Reverse;
use crate::util::time;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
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
        .map(|region| moves_needed_for_region(region))
        .product()
}

fn part_b(input: &str) -> usize {
    parse(input)
        .iter()
        .map(|region| moves_needed_for_region_sync(region))
        .product()
}

const DIRS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];
fn parse(input: &str) -> Vec<Vec<Vec<char>>> {
    let mut regions = Vec::new();
    let mut region = Vec::new();

    for line in BufReader::new(File::open(input).expect("Could not read file"))
        .lines()
        .flatten()
    {
        if line.is_empty() {
            regions.push(region.clone());
            region = Vec::new();
            continue;
        }
        region.push(line.chars().collect());
    }
    regions.push(region.clone());
    regions
}

fn moves_needed_for_region(region: &Vec<Vec<char>>) -> usize {
    let moves = sections(region)
        .iter()
        .map(|section| moves_needed_for_section(section))
        .sum();
    // println!("Moves for region: {}", moves);
    moves
}
fn moves_needed_for_region_sync(region: &Vec<Vec<char>>) -> usize {
    let option = bfs_multi(region,'@', 'S');
    option.unwrap_or_else(|| panic!("Can't reach the goal!"))
}

fn sections(region: &Vec<Vec<char>>) -> Vec<Vec<Vec<char>>> {
    let mut sections = Vec::new();
    // println!("=== Region ===");
    // for v in region {
    //     println!("{:?}", v);
    // }
    // println!();
    let mut section_start = 0;
    for col in 1..region[0].len() {
        let mut end = true;
        for row in region.iter() {
            if row[col] != '#' {
                end = false;
                break;
            }
        }
        if end {
            let mut section = Vec::new();
            for row in region.iter() {
                section.push(
                    row[section_start..=col]
                        .iter()
                        .map(|c| *c)
                        .collect::<Vec<char>>(),
                );
            }
            sections.push(section.clone());
            section_start = col;
        }
    }
    sections
}
fn moves_needed_for_section(section: &Vec<Vec<char>>) -> usize {
    // @ == start, S == end
    // println!("=== Section ===");
    // for v in section {
    //     for c in v.iter() {
    //         print!("{:?}", c);
    //     }
    //     // println!("{:?}", v);
    //     println!();
    // }
    // println!();
    let option = bfs(section, '@', 'S');
    // println!("{:?}", option);
    option.unwrap_or_else(|| panic!("Can't reach the goal!"))
}

fn bfs(grid: &Vec<Vec<char>>, start: char, end: char) -> Option<usize> {
    let start_pos = grid
        .iter()
        .enumerate()
        .find_map(|(r, row)| row.iter().position(|col| *col == start).map(|c| (r, c)))?;
    let end_pos = grid
        .iter()
        .enumerate()
        .find_map(|(r, row)| row.iter().position(|col| *col == end).map(|c| (r, c)))?;

    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back((start_pos, 0));

    while let Some((pos, steps)) = queue.pop_front() {
        if pos == end_pos {
            return Some(steps);
        }
        for neighbor in neighbors(grid, pos).iter() {
            if visited.contains(neighbor) {
                continue;
            }
            queue.push_back((*neighbor, steps + 1));
        }

        visited.insert(pos);
    }
    None
}
fn neighbors(grid: &Vec<Vec<char>>, pos: (usize, usize)) -> Vec<(usize, usize)> {
    let mut neighbors = Vec::new();
    for n in [(-1, 0), (0, 1), (1, 0), (0, -1)].iter() {
        if let (Some(n0), Some(n1)) = (pos.0.checked_add_signed(n.0), pos.1.checked_add_signed(n.1))
        {
            if n0 >= grid.len() || n1 >= grid[0].len() {
                continue;
            }
            if grid[n0][n1] == '#' {
                continue;
            }
            neighbors.push((n0, n1));
        }
    }
    neighbors
}
fn bfs_multi(grid: &Vec<Vec<char>>, start: char, end: char) -> Option<usize> {
    let start_pos = find_all(grid, &start);
    let end_pos = find_all(grid, &end);
    let distances = distances(grid, &end_pos);

    let mut best = HashMap::<Vec<(usize,usize)>, usize>::from([(start_pos.clone(), 0)]);
    let heuristic = |state: &Vec<(usize,usize)>| -> Option<usize> {
        state.iter().try_fold(0, |worst, &(r, c)| Some(worst.max(distances[r][c]?)))
    };
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((heuristic(&start_pos)?, 0, start_pos.clone())));

    while let Some(Reverse((estimated_total, steps, pos))) = heap.pop() {
        if heap.len() > 100_000 {
            println!("Too big with {:?} robots", &start_pos.len());
            return None
        }
        if steps > best[&pos] {
            continue;
        }
        if estimated_total == steps {
            return Some(steps);
        }
        for dir in DIRS {
            let next: Vec<(usize,usize)> = pos.iter().map(|&p| step(grid, &p, &dir)).collect();
            let Some(h) = heuristic(&next) else { continue };
            let cost = steps + 1;
            if best.get(&next).is_some_and(|&old| old <= cost) {
                continue;
            }
            best.insert(next.clone(), cost);
            heap.push(Reverse((cost + h, cost, next.clone())));
        }
    }

    None
}

fn distances(grid: &Vec<Vec<char>>, goals: &Vec<(usize, usize)>) -> Vec<Vec<Option<usize>>>  {
    let mut dist: Vec<Vec<Option<usize>>> = grid.iter().map(|row| vec![None; row.len()]).collect();
    let mut queue = VecDeque::new();
    for &g in goals.iter() {
        dist[g.0][g.1] = Some(0);
        queue.push_back(g);
    }
    while let Some(p) = queue.pop_front() {
        let d = dist[p.0][p.1].unwrap();
        for dir in DIRS {
            let n = step(grid, &p, &dir);
            if dist[n.0][n.1].is_none() {
                dist[n.0][n.1] = Some(d + 1);
                queue.push_back(n);
            }
        }
    }
    dist
}

fn step(grid: &Vec<Vec<char>>, pos: &(usize, usize), dir: &(isize, isize)) ->  (usize, usize) {
    match pos.0.checked_add_signed(dir.0).zip(pos.1.checked_add_signed(dir.1)) {
        Some((r, c)) if r < grid.len() && c < grid[r].len() && grid[r][c] != '#' => (r, c),
        _ => *pos,
    }
}

fn find_all(grid: &Vec<Vec<char>>, target: &char) -> Vec<(usize, usize)> {
    grid.iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter_map(move |(c, ch)| (ch == target).then_some((r, c)))
        })
        .collect()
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
        assert_eq!(41523609600, part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day10/input.txt";
        assert_eq!(861772800, part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day10/test-input.txt";
        let result = part_a(input);
        assert_eq!(48384, result);
    }

    #[test]
    fn part_b_test_input() {
        let input = "src/day10/test-input.txt";
        let result = part_b(input);
        assert_eq!(11424, result);
    }

    #[test]
    fn part_b_test_input_per_region() {
        let input = "src/day10/test-input.txt";
        let regions = parse(input);
        for t in [(&regions[0], 21), (&regions[1], 16), (&regions[2], 34)] {
            let result = moves_needed_for_region_sync(t.0);
            assert_eq!(t.1, result);
        }
    }
}
