use crate::util::time;
use std::fmt::{Debug, Display, Formatter};
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    println!("== Day 12 ==");
    let input = "src/day12/input.txt";
    time(part_a, input, "A");
    time(part_b, input, "B");
}

fn part_a(input: &str) -> usize {
    let (shapes, region) = parse(input);
    for shape in shapes.iter() {
        println!("{:?}", shape)
    }
    for l in region.iter() {
        println!("{:?}", l)
    }
    0
}

fn part_b(input: &str) -> usize {
    0
}

fn parse(input: &str) -> (Vec<Shape>, Vec<Region>) {
    let file = File::open(input).expect("File not found");
    let mut shapes = Vec::new();
    let mut regions = Vec::new();
    let mut do_shapes = true;
    let mut buffer = Vec::new();
    for line in BufReader::new(file).lines().flatten() {
        if line.len() > 3 {
            do_shapes = false;
        }
        if do_shapes {
            if line.is_empty() {
                shapes.push(Shape::parse(&buffer));
                buffer.truncate(0);
            } else {
                buffer.push(line);
            }
        } else {
            regions.push(Region::parse(&line));
        }
    }
    (shapes, regions)
}
#[derive(Debug)]
struct Shape {
    id: usize,
    rotations: [[[bool; 3]; 3]; 4],
}
impl Shape {
    fn parse(lines: &Vec<String>) -> Self {
        let id = lines
            .first()
            .map(|s| s.replace(":", ""))
            .map(|s| s.parse::<usize>())
            .expect("Should have a first")
            .expect("Should be able to parse ID");
        let mut shape = [[false; 3]; 3];
        for (i, line) in lines.iter().skip(1).enumerate() {
            assert_eq!(line.len(), 3);
            for (ii, c) in line.chars().enumerate() {
                match c {
                    '#' => {
                        shape[i][ii] = true;
                    }
                    _ => {}
                }
            }
        }
        let mut rotations = [[[false; 3]; 3]; 4];
        rotations[0] = shape;
        rotations[1] = Shape::rotate(&rotations[0]);
        rotations[2] = Shape::rotate(&rotations[1]);
        rotations[3] = Shape::rotate(&rotations[2]);

        Self { id, rotations }
    }

    fn rotate(points: &[[bool; 3]; 3]) -> [[bool; 3]; 3] {
        // ##.   ###  ..#  ...
        // #..   ..#  ..#  #..
        // #..   ...  .##  ###
        let mut rotated = [[false; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                rotated[c][2 - r] = points[r][c];
            }
        }
        rotated
    }
}
impl Display for Shape {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for rotation in self.rotations.iter() {
            for r in 0..3 {
                for c in 0..3 {
                    if rotation[r][c] {
                        write!(f, "#")?;
                    } else {
                        write!(f, ".")?;
                    }
                }
                writeln!(f)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[derive(Debug)]
struct Region {
    area: (usize, usize),
    wanted: Vec<usize>,
    grid: Vec<Option<usize>>,
}
impl Region {
    fn parse(line: &str) -> Self {
        let (a, w) = line
            .split_once(": ")
            .expect(format!("Should be able to split {}", line).as_str());
        let (aa, ab) = a.split_once("x").expect("Should have x delimiter");
        let area = (
            aa.parse::<usize>().expect("Should be an integer"),
            ab.parse::<usize>().expect("Should be an integer"),
        );
        let wanted = w
            .split_whitespace()
            .map(|s| s.parse::<usize>().expect("Should be an integer"))
            .collect();
        Self {
            area,
            wanted,
            grid: vec![None; area.0 * area.1],
        }
    }

    fn index(&self, x: usize, y: usize) -> usize {
        x + y * self.area.1
    }

    fn try_place(&mut self, x: usize, y: usize, shape: &[[bool;3];3], id: usize) -> bool {
        let mut occupied = Vec::new();

        for i in 0..3{
            for ii in 0..3{
                if shape[i][ii]{
                    let ix = x + i;
                    let iiy = y + ii;

                    // Boundscheck
                    if self.area.0 <= ix || self.area.1 <= iiy {
                        return false;
                    }

                    let idx = self.index(ix, iiy);
                    if self.grid[idx].is_some() {
                        return false;
                    }
                    occupied.push(idx);
                }
            }
        }

        for i in occupied.iter(){
            self.grid[*i] = Some(id);
        }
        true
    }
    fn undo(&mut self, x: usize, y: usize, shape: &[[bool;3]; 3]) {
        for x in 0..3{
            for y in 0..3{

                let ix = x + x;
                let iiy = y + y;

                // Boundscheck
                if self.area.0 <= ix || self.area.1 <= iiy {
                    self.grid[ix] = None;
                }
            }
        }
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
        let input = "src/day12/input.txt";
        assert_eq!(0, part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day12/input.txt";
        assert_eq!(0, part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day12/test-input.txt";
        let result = part_a(input);
        assert_eq!(2, result);
    }

    #[test]
    fn part_b_test_input() {
        let input = "src/day12/test-input.txt";
        let result = part_b(input);
        assert_eq!(0, result);
    }

    #[ignore]
    #[test]
    fn shape_rotate() {
        let input = "src/day12/test-input.txt";
        let (mut shapes, _regions) = parse(&input);

        for shape in shapes.iter_mut() {
            for _ in 0..4 {
                println!("{:?}", shape);
                println!("{}", shape);
                println!("{}", shape);
            }
        }
    }

    #[test]
    fn test_rotate() {
        let shape = Shape::parse(
            &vec!["0:",
                  "###",
                  "##.",
                  "##."
            ].iter()
                .map(|s| s.to_string())
                .collect(),
        );
        let expected = [
            [
                [true, true, true],
                [true, true, false],
                [true, true, false],
            ],
            [
                [true, true, true],
                [true, true, true],
                [false, false, true],
            ],
            [
                [false, true, true],
                [false, true, true],
                [true, true, true],
            ],
            [
                [true, false, false],
                [true, true, true],
                [true, true, true],
            ],
        ];

        assert_eq!(expected, shape.rotations);


    }
}
