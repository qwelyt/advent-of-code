use crate::util::time;
use std::cmp::PartialEq;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::{Add, Div, Mul, Neg, Sub};

pub fn solve() {
    println!("== Day 7 ==");
    let input = "src/day7/input.txt";
    time(part_a, input, "A");
    time(part_b, input, "B");
}

fn part_a(input: &str) -> String {
    let instructions = BufReader::new(File::open(input).expect("Could not read file"))
        .lines()
        .flatten()
        .map(|s| {
            let (id, instruction) = s.split_once(" is ").unwrap();
            (id.to_string(), Instruction::parse(id, instruction))
        })
        .collect::<HashMap<ID, Instruction>>();
    let coord = find_coord_for(&"SHOVEL".to_string(), &instructions);
    format!("{},{}", coord.0, coord.1)
}

fn part_b(input: &str) -> String {
    find("X", input)
}
fn find(target: &str, input: &str) -> String {
    let instructions = parse(input);
    /*
     m = {
       id1: Fixed(1,2)
       id2: Relative(id1, (2,3))
       id3: Between(id1, id2)
       id4: Between(id3, id5)
       id6: Relative(id1, (4,5))
       id7: Between(id6, id5)
     }

     m_rev = {
     id1:
     id2:
     id3:
     id5:
     id1:
     id6:
     }
    */

    /* Math time
       A is at 0
       D is at 2

       A is between B and C
       D is between B and E
       C is between D and E
       -----------------

       B + C = 2*A
       B + E = 2*D
       D + E = 2*C

       2*A = 2 * 0 = 0 => B+C = 0
       2*D = 2 * 2 = 4 => B+E = 4
       2*C = ?

       How the heck do I rewrite this to an equation?
       I know that I can set B to -6 and that makes C = 6 and E = 10
       That in turn makes 2*C = 12, D+E = 12, and D = 2 and E = 10
       Then we have all the points defined.
       A = 0
       B = -6
       C = 6
       D = 2
       E = 10
       But how can this be written as equations? I just saw that E=10 would work.

       B + C = 0 => C = 0-t
       B + E = 4 => E = 4-t

       D + E = 2*C
       2 + 4-t = 2* 0-t
       (2 + 4 - t)/2 = 0-t
       (2 + 4 - t - t)/2 = 0
       (6-2t)/2 = 0 waitwat ... This must be wrong. /2 and you get 0?

       2*C = D + E
       2 * (0 - t) = 2 + 4 - t
       2 * 0 = 2 + 4 - t -t
       2 * 0 = 6 - t-t
       0 = 6 - t-t
       6 = t-t wat ... that does not seem right. N - N = 0, always...

       2*C = D + E
       2 * (0-t) = 2 + (4-t)
       2 * (0-t) - 2 = 4 - t
       (2 * (0-t)) - 2 + t = 4

       2*C = D + E
       2 * (0-t) = 2 + (4-t)
       (0-t) = (2+4-t)/2
       0-t = 6-t/2
       0 = (6-t)/2 + t

       2*C = D + E
       2 * (0-t) = 2 + (4-t)
       0 - 2t = 2 + 4 - t
       -2t = 6-t
       -t = 6
       t = -6



    */
    let rules_map = rules(&instructions);
    // println!("{:?}", rules_map.len());

    let rules = collect_rules(target.to_string(), &rules_map);
    // println!("{:?} rules for {target}: {:?}", rules.len(), rules);
    // let fixed_points = rules
    //     .iter()
    //     .filter(|rule| matches!(rule, Instruction::Fixed(_, _)))
    //     .count();
    // let relative = rules
    //     .iter()
    //     .filter(|rule| matches!(rule, Instruction::Relative(_, _, _)))
    //     .count();
    // let between = rules
    //     .iter()
    //     .filter(|rule| matches!(rule, Instruction::Between(_, _, _)))
    //     .count();
    // println!(
    //     "Fixed: {}, Relative: {}, Between: {}, Total: {}",
    //     fixed_points,
    //     relative,
    //     between,
    //     rules.len()
    // );

    let mut known: HashMap<ID, T> = HashMap::new();
    for r in rules.iter() {
        match r {
            Instruction::Fixed(id, coord) => {
                known.insert(id.to_string(), T::of(*coord, HashMap::new()));
            }
            _ => {}
        }
    }

    let mut equations = Vec::new();
    let mut t = 0;
    let mut t_n = 0;
    while rules.iter().flat_map(points).any(|p| !known.contains_key(p)) {
        equations.clear();
        t += 1;
        if let Some(p) = rules.iter().flat_map(points).find(|p| !known.contains_key(*p)) {
            t_n += 1;
            known.insert(p.clone(), T::of(Coord(0,0), HashMap::from([(t, 1)])));
        }

        let mut known_len = known.len() - 1;
        while known.len() != known_len {
            known_len = known.len();
            for rule in rules.iter() {
                match rule {
                    Instruction::Fixed(_, _) => {}
                    Instruction::Relative(id, a, offset) => {
                        let o = T::of(*offset, HashMap::new());
                        if let Some(v) = known.get(a).map(|c| c.addition(&o)) {
                            record(&mut known, &mut equations, id, v)
                        }
                        if let Some(v) = known.get(id).map(|c| c.subtraction(&o)) {
                            record(&mut known, &mut equations, a, v)
                        }
                    }
                    Instruction::Between(id, a, b) => {
                        let known_a = known.get(a).cloned();
                        let known_b = known.get(b).cloned();
                        let known_id = known.get(id).cloned();

                        if let (Some(ac), Some(bc)) = (&known_a, &known_b) {
                            if known_id.is_none() {
                                // 2*idc = ac+bc
                                // idc = (ac+bc)/2
                                let idc = ac.addition(&bc);
                                if idc.t_count.is_empty() {
                                    known.insert(id.clone(), idc.divide(2));
                                } else {
                                    t_n += 1;
                                    let s = T::of(Coord(0, 0), HashMap::from([(100_000 + t_n, 1)]));
                                    known.insert(id.clone(), s);
                                }
                            }
                        }
                        if let (Some(idc), Some(ac)) = (&known_id, &known_a) {
                            // 2*idc = ac + bc
                            // 2*idc - ac =  bc
                            record(
                                &mut known,
                                &mut equations,
                                b,
                                idc.multiply(2).subtraction(ac),
                            );
                        }
                        if let (Some(idc), Some(bc)) = (&known_id, &known_b) {
                            // 2*idc = ac + bc
                            // 2*idc - bc = ac
                            record(
                                &mut known,
                                &mut equations,
                                a,
                                idc.multiply(2).subtraction(bc),
                            );
                        }
                    }
                }
            }
        }
    }
    let w = isize::MAX;
    let x_eq = known[target].subtraction(&T::of(Coord(0, 0), HashMap::from([(w, 1)])));
    let mut eqs = equations.clone();
    eqs.push(x_eq);
    let answer = eliminate(eqs, w)
        .iter()
        .find_map(|e| e.solve_1().filter(|(v, _)| *v == w))
        .map(|(_, value)| value);
    // println!("answer: {:?}", answer);
    if let Some(coord) = answer{
        return format!("{},{}", coord.0, coord.1)
    }
    // let coord = find_coord_for(&"X".to_string(), &instructions);
    // let coord = known.get(target).unwrap();
    // println!("{:?}", coord);
    // println!("{:?} :: {:?}", equations.len(), equations);
    //format!("{},{}", coord.0, coord.1)
    "0,0".to_string()
}

fn points(rule: &Instruction) -> Vec<&ID> {
    match rule {
        Instruction::Fixed(id, _) => vec![id],
        Instruction::Relative(id, a, _) => vec![id, a],
        Instruction::Between(id, a, b) => vec![id, a, b],
    }
}

fn record(known: &mut HashMap<ID, T>, equations: &mut Vec<T>, id: &ID, value: T) {
    match known.get(id) {
        None => {
            known.insert(id.clone(), value);
        }
        Some(old) => {
            let diff = value.subtraction(old);
            if diff.t_count.is_empty() && !diff.is_zero() {
                println!("{id}: old {old:?}, new {value:?}");
            }
            if !diff.is_zero() {
                equations.push(diff);
            }
        }
    }
}

fn eliminate(mut equations: Vec<T>, keep: isize) -> Vec<T> {
    let vars: HashSet<isize> = equations
        .iter()
        .flat_map(|e| e.t_count.keys().copied())
        .filter(|v| *v != keep)
        .collect();
    for v in vars.iter() {
        let Some(p) = equations.iter().position(|e| e.t_count.contains_key(&v)) else {
            continue;
        };
        let pivot = equations.swap_remove(p);
        let c = pivot.t_count[&v];
        equations = equations
            .into_iter()
            .map(|e| match e.t_count.get(&v) {
                Some(&d) => e.multiply(c).subtraction(&pivot.multiply(d)).reduce(),
                None => e,
            })
            .filter(|e| !e.is_zero())
            .collect();
    }

    equations
}

fn parse(input: &str) -> HashMap<ID, HashSet<Instruction>> {
    let mut instructions: HashMap<ID, HashSet<Instruction>> = HashMap::new();
    for s in BufReader::new(File::open(input).expect("Could not read file"))
        .lines()
        .flatten()
    {
        let (id, inst) = s.split_once(" is ").unwrap();
        let instruction = Instruction::parse(id, inst);

        instructions
            .entry(id.to_string())
            .and_modify(|v| {
                v.insert(instruction.own());
            })
            .or_insert(HashSet::from([instruction.own()]));
    }
    instructions
}

fn find_coord_for(goal: &ID, instructions: &HashMap<ID, Instruction>) -> Coord {
    let mut seen: HashMap<ID, Instruction> = HashMap::new();
    seen.insert(goal.clone(), instructions.get(goal).unwrap().own());

    let mut heap = BinaryHeap::new();
    heap.push(&goal);
    while !matches!(seen.get(goal), Some(Instruction::Fixed(_, _))) {
        while let Some(node) = heap.pop() {
            let this = instructions.get(*node).unwrap();
            let t = match this {
                Instruction::Fixed(_, c) => *c,
                Instruction::Relative(_, a, c) => {
                    let ac = find_coord_for(a, instructions);
                    ac + *c
                    // (ac.0 + c.0, ac.1 + c.1)
                }
                Instruction::Between(_, a, b) => {
                    let ac = find_coord_for(a, instructions);
                    let bc = find_coord_for(b, instructions);
                    let dx = ac.0 - bc.0;
                    let dy = ac.1 - bc.1;
                    let c = (ac.0 - dx / 2, ac.1 - dy / 2);
                    Coord(c.0, c.1)
                }
            };
            return t;
        }
    }

    let end = seen.get(goal).unwrap();
    match end {
        Instruction::Fixed(_, coord) => *coord,
        _ => panic!("That's not right; {:?}", end),
    }
}

// fn lol(to: &ID, from: &ID){
//
//     let instructions: &HashMap<ID, Instruction> ...
//     let known :HashMap<ID, Coord> = ...
//     let heap ...
//     while let Some(id) = heap.pop(){
//         if let Some(coord) = known.get(id) {
//             return coord;
//         }
//         let instruction = instructions.get(from).unwrap();
//         if let Some(coord) = known.get(from) {
//             match instruction {
//                 Instruction::Fixed(c) => {
//                     panic!("I don't think this can happen... {:?}->{:?} :: {:?} :: {:?}", to, from, instruction, coord)
//                 },
//                 Instruction::Relative(a, c) => {
//
//                 }
//                 Instruction::Between(a,b) => {}
//             }
//         }
//     }
// }

fn rules(instructions: &HashMap<ID, HashSet<Instruction>>) -> HashMap<ID, HashSet<Instruction>> {
    let mut rules: HashMap<ID, HashSet<Instruction>> = HashMap::new();
    for (node, local_instructions) in instructions.iter() {
        for instruction in local_instructions {
            rules
                .entry(node.clone())
                .and_modify(|v| {
                    v.insert(instruction.own());
                })
                .or_insert(HashSet::from([instruction.own()]));
            match instruction {
                Instruction::Fixed(_, _) => {}
                Instruction::Relative(id, a, _c) => {
                    rules
                        .entry(id.clone())
                        .and_modify(|v| {
                            v.insert(instruction.own());
                        })
                        .or_insert(HashSet::from([instruction.own()]));
                    rules
                        .entry(a.clone())
                        .and_modify(|v| {
                            v.insert(instruction.own());
                        })
                        .or_insert(HashSet::from([instruction.own()]));
                }
                Instruction::Between(id, a, b) => {
                    rules
                        .entry(id.clone())
                        .and_modify(|v| {
                            v.insert(instruction.own());
                        })
                        .or_insert(HashSet::from([instruction.own()]));
                    rules
                        .entry(a.clone())
                        .and_modify(|v| {
                            v.insert(instruction.own());
                        })
                        .or_insert(HashSet::from([instruction.own()]));
                    rules
                        .entry(b.clone())
                        .and_modify(|v| {
                            v.insert(instruction.own());
                        })
                        .or_insert(HashSet::from([instruction.own()]));
                }
            }
        }
    }
    rules
}

fn collect_rules(start: ID, rules: &HashMap<ID, HashSet<Instruction>>) -> HashSet<Instruction> {
    let mut collected: HashSet<Instruction> = HashSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(&start);
    while let Some(node) = queue.pop_front() {
        let rules = rules.get(node).unwrap();
        for rule in rules.iter() {
            if collected.contains(rule) {
                continue;
            }
            collected.insert(rule.own());
            match rule {
                Instruction::Fixed(id, _) => queue.push_back(id),
                Instruction::Relative(id, a, _) => {
                    queue.push_back(id);
                    queue.push_back(a);
                }
                Instruction::Between(id, a, b) => {
                    queue.push_back(id);
                    queue.push_back(a);
                    queue.push_back(b);
                }
            }
        }
    }
    collected
}

type ID = String;
//type Coord = (isize, isize);
#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct Coord(isize, isize);
impl Add for Coord {
    type Output = Coord;
    fn add(self, o: Coord) -> Self::Output {
        Self(self.0 + o.0, self.1 + o.1)
    }
}
impl Sub for Coord {
    type Output = Coord;
    fn sub(self, o: Coord) -> Self::Output {
        Self(self.0 - o.0, self.1 - o.1)
    }
}
impl Mul<isize> for Coord {
    type Output = Coord;
    fn mul(self, k: isize) -> Self::Output {
        Self(self.0 * k, self.1 * k)
    }
}
impl Div<isize> for Coord {
    type Output = Coord;
    fn div(self, k: isize) -> Self::Output {
        Self(self.0 / k, self.1 / k)
    }
}
impl Neg for Coord {
    type Output = Coord;
    fn neg(self) -> Self::Output {
        Self(-self.0, -self.1)
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum Instruction {
    Fixed(ID, Coord),
    Relative(ID, ID, Coord),
    Between(ID, ID, ID),
}

impl Instruction {
    fn parse(id: &str, s: &str) -> Self {
        if s.contains("at") {
            // Fixed
            let x = s.split_once("at ").unwrap();
            let coords = x.1.split_once(",").unwrap();
            return Self::Fixed(
                id.to_string(),
                Coord(coords.0.parse().unwrap(), coords.1.parse().unwrap()),
            );
        } else if s.contains("from") {
            // Relative
            let (relatives, point) = s.split_once(" from ").unwrap();
            let coords = relatives.split_once(",").unwrap();
            return Self::Relative(
                id.to_string(),
                point.to_string(),
                Coord(coords.0.parse().unwrap(), coords.1.parse().unwrap()),
            );
        } else if s.contains("between") {
            let points = s
                .split_once("between ")
                .unwrap()
                .1
                .split_once(" and ")
                .unwrap();
            return Self::Between(id.to_string(), points.0.to_string(), points.1.to_string());
        }
        panic!("Unknown instruction: {:?}", s);
    }
    fn own(&self) -> Self {
        match self {
            Instruction::Fixed(id, v) => Instruction::Fixed(id.to_string(), *v),
            Instruction::Relative(id, a, b) => {
                Instruction::Relative(id.to_string(), a.to_string(), *b)
            }
            Instruction::Between(id, a, b) => {
                Instruction::Between(id.to_string(), a.to_string(), b.to_string())
            }
        }
    }
}

#[derive(Debug, Eq, PartialEq, Clone)]
struct T {
    constant: Coord,
    t_count: HashMap<isize, isize>,
}

impl T {
    pub(crate) fn of(constant: Coord, t_count: HashMap<isize, isize>) -> Self {
        Self { constant, t_count }
    }
    fn addition(&self, other: &T) -> Self {
        let mut tc: HashMap<isize, isize> = self.t_count.clone();
        for (e, val) in other.t_count.iter() {
            tc.entry(*e).and_modify(|v| *v += val).or_insert(*val);
        }
        Self {
            constant: self.constant + other.constant,
            t_count: Self::clean(tc),
        }
    }
    fn subtraction(&self, other: &T) -> Self {
        let mut tc: HashMap<isize, isize> = self.t_count.clone();
        for (e, val) in other.t_count.iter() {
            tc.entry(*e).and_modify(|v| *v -= val).or_insert(-*val);
        }
        Self {
            constant: self.constant - other.constant,
            t_count: Self::clean(tc),
        }
    }

    fn multiply(&self, val: isize) -> Self {
        Self {
            constant: self.constant * val,
            t_count: Self::clean(self.t_count.iter().map(|(e, v)| (*e, *v * val)).collect()),
        }
    }
    fn divide(&self, val: isize) -> Self {
        if !self.t_count.is_empty() {
            panic!("Can't divide when there are Ts")
        }
        Self {
            constant: self.constant / val,
            t_count: self.t_count.clone(),
        }
    }

    fn clean(m: HashMap<isize, isize>) -> HashMap<isize, isize> {
        m.iter()
            .filter(|(_, v)| **v != 0)
            .map(|(k, v)| (*k, *v))
            .collect::<HashMap<isize, isize>>()
    }

    fn solve_1(&self) -> Option<(isize, Coord)> {
        let mut vars = self.t_count.iter();
        let (var, count) = vars.next()?;
        if vars.next().is_some() {
            return None;
        }
        Some((*var, -self.constant / *count))
    }
    fn is_zero(&self) -> bool {
        self.constant == Coord(0, 0) && self.t_count.is_empty()
    }

    fn reduce(self) -> Self {
        let g = self.t_count.values().fold(
            greatest_common_divisor(self.constant.0, self.constant.1),
            |g, &v| greatest_common_divisor(g, v),
        );
        if g <= 1 {
            return self;
        }
        Self {
            constant: self.constant / g,
            t_count: self.t_count.into_iter().map(|(k, v)| (k, v / g)).collect(),
        }
    }
}

fn greatest_common_divisor(a: isize, b: isize) -> isize {
    if b == 0 {
        a.abs()
    } else {
        greatest_common_divisor(b, a % b)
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
        let input = "src/day7/input.txt";
        assert_eq!("14381,17240", part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day7/input.txt";
        assert_eq!("13215,14202", part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day7/test-input.txt";
        let result = part_a(input);
        assert_eq!("10185,13797", result);
    }

    #[ignore]
    #[test]
    fn part_b_test_input() {
        let input = "src/day7/test-input2.txt";
        let result = part_b(input);
        assert_eq!("0,0", result);
    }
    #[test]
    fn find_test_input() {
        let input = "src/day7/test-input2.txt";
        let result = find("E", input);
        assert_eq!("10,0", result);
    }

    #[test]
    fn testing_t() {
        let dt = 1;
        let bt = 2;
        let at = 3;

        let e_t = T::of(Coord(0, 0), HashMap::from([(dt, 2), (bt, 1)]));
        let c_t = T::of(Coord(0, 0), HashMap::from([(at, 2), (bt, 1)]));

        assert_eq!(
            T::of(Coord(0, 0), HashMap::from([(bt, 2), (dt, 2), (at, 2)])),
            e_t.addition(&c_t)
        );
        assert_eq!(
            T::of(Coord(0, 0), HashMap::from([(dt, 2), (at, -2)])),
            e_t.subtraction(&c_t)
        );
        assert_eq!(
            T::of(Coord(0, 0), HashMap::from([(dt, 6), (bt, 3)])),
            e_t.multiply(3)
        );

        let a = T::of(Coord(0, 0), HashMap::new());
        let d = T::of(Coord(2, 0), HashMap::new());
        let b = T::of(Coord(0, 0), HashMap::from([(bt, 1)]));

        let e = d.multiply(2).subtraction(&b);
        assert_eq!(e, T::of(Coord(4, 0), HashMap::from([(bt, -1)])));

        let c = a.multiply(2).subtraction(&b);
        assert_eq!(c, T::of(Coord(0, 0), HashMap::from([(bt, -1)])));

        assert_eq!(d.addition(&e), T::of(Coord(6, 0), HashMap::from([(bt, -1)])));
        assert_eq!(c.multiply(2), T::of(Coord(0, 0), HashMap::from([(bt, -2)])));
        assert_eq!(
            d.addition(&e).subtraction(&c.multiply(2)),
            T::of(Coord(6, 0), HashMap::from([(bt, 1)]))
        );
    }

    #[test]
    fn test_solve_1() {
        let t1 = 1;
        let t2 = 2;
        assert_eq!(
            Some((t1, Coord(-6, 0))),
            T::of(Coord(6, 0), HashMap::from([(t1, 1)])).solve_1()
        );
        assert_eq!(
            Some((t1, Coord(2, 0))),
            T::of(Coord(-4, 0), HashMap::from([(t1, 2)])).solve_1()
        );
        assert_eq!(
            None,
            T::of(Coord(4, 0), HashMap::from([(t1, 2), (t2, 1)])).solve_1()
        );
    }
}
