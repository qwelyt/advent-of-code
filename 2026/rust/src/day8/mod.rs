use crate::util::time;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn solve() {
    println!("== Day 8 ==");
    let input = "src/day8/input.txt";
    let run_all = false;
    time(part_a, input, "A");
    if run_all {
        time(part_a_brute_force, input, "A BF");
    }
    time(part_b, input, "B");
}

fn part_a_brute_force(input: &str) -> String {
    let (seed, parsed_start, length) = parse(input);
    let start = parsed_start - 1;
    let v = password_base(&seed, start, length);
    v[start..start + length]
        .iter()
        .map(|c| *c)
        .collect::<String>()
}
fn part_a(input: &str) -> String {
    let (seed, parsed_start, length) = parse(input);
    let start = parsed_start - 1;
    let v = password(&seed, start, length);
    v.iter().map(|c| *c).collect::<String>()
}

fn part_b(input: &str) -> String {
    let (seed, parsed_start, length) = parse(input);
    let start = parsed_start - 1;
    let v = password(&seed, start + 100_000_000_000_000, length);
    v.iter().map(|c| *c).collect::<String>()
}

fn parse(input: &str) -> (Vec<char>, usize, usize) {
    let lines = BufReader::new(File::open(input).expect("Could not read file"))
        .lines()
        .flatten()
        .map(|s| s.split_once(": ").unwrap().1.to_string())
        .collect::<Vec<String>>();
    (
        lines[0].chars().collect(),
        lines[1].parse().unwrap(),
        lines[2].parse().unwrap(),
    )
}

fn password_base(seed: &Vec<char>, start: usize, length: usize) -> Vec<&char> {
    let mut v = Vec::from_iter(seed.iter());
    let needed_size = start + length;

    // println!("len: {:?}, needed_size: {:?}", seed.len(), needed_size);
    let mut n = 0;
    while v.len() < needed_size {
        n += 1;
        let mut t = Vec::new();
        for i in 0..n {
            t.push(v[i + n - 1]);
        }
        t.reverse();
        // println!("{n} :: {:?}", t);
        v.append(&mut t);
        // println!("{:?}", v);
    }
    // println!("N: {:?}", n);
    // println!("{:?}", v);
    v
}

/*
Step 1:
abcde
^    v
abcdea

Step 2:
abcdea
 ^^   vv
abcdeacb

Step 3:
abcdeacb
  ^^^   vvv
abcdeacbedc

Step 4:
abcdeacbedc
   ^^^^    vvvv
abcdeacbedccaed

Step 5:
abcdeacbedccaed
    ^^^^^      vvvvv
abcdeacbedccaedebcae

Step 6:
abcdeacbedccaedebcae
     ^^^^^^         vvvvvv
abcdeacbedccaedebcaecdebca

Step 7:
abcdeacbedccaedebcaecdebca
      ^^^^^^^             vvvvvvv
abcdeacbedccaedebcaecdebcaaccdebc

Step 8:
abcdeacbedccaedebcaecdebcaaccdebc
       ^^^^^^^^                  vvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb

Step 9:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb
        ^^^^^^^^^                        vvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde

Step 10:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde
         ^^^^^^^^^^                               vvvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd

Step 11:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd
          ^^^^^^^^^^^                                       vvvvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
 */

/*
   Rules:
   seed.len() = 8
   N = 1
       C = seed[0]
       placed_at = seed.len() (8) (len = 9)
   N = 2
       C1 = seed[1]
       C2 = seed[2]
       c2_placed_at = seed.len() (9) (len = 10)
       c1_placed_at = seed.len() (10) (len = 11)
   N = 3
       C1 = seed[2]
       C2 = seed[3]
       C2 = seed[4]
       c3_placed_at = seed.len()-1 (11) (len = 12)
       c2_placed_at = seed.len()-1 (12) (len = 13)
       c1_placed_at = seed.len()-1 (13) (len = 14)

   The length of the result increases fast.
   N = 1 => Length 9 : 9 -8 = 1
   N = 2 => Length 11 : 11 - 8 = 3
   N = 3 => Length 14 : 14 - 8 = 6
   N = 4 => Length 18 : 18 - 8 = 10
   N = 5 => Length 23 : 23 - 8 = 15
   ===> Length + 1+2+3+4+5 ... + N
   N * (N+1) / 2

   Test:
       seed.len() = 8
       N = 5
        => seed.len () + N * (N+1) / 2
           8 + 5 * (5+1) / 2
           8 + 5 * 6 / 2
           8 + 30 / 2
           8 + 15
           23

       seed.len() = 8
       N = 4
        => seed.len() + N * (N+1) / 2
           8 + 4 * (4+1) / 2
           8 + 4 * 5 / 2
           8 + 20 / 2
           8 + 10
           18

     Chunk start: start = L0 + (N-1) * N/2
     Chunk end: start + N - 1
     copies from: N-1 to 2N-2

     N = 4.
     index: 0  1  2  3  4  5  6  7  8  9  10  11  12  13
                     ^  ^  ^  ^
                    C1 C2 C3 C4 (boom)

     index: 14  15  16  17
            C4  C3  C2  C1
             7   6   5   4 <-- came from index

     len = 18.
     14 + 4 = 18
     15 + 3 = 18
     16 + 2 = 18
     17 + 1 = 18

     P = The index we are looking at

     new_len = current_len + N
     C = (new_len -1 ) + (N - 1)
     lands_at = new_len - 1 // True for iterating P
     came_from = C - P

     Test:
       N = 4, current_len = 14

       new_len = current_len + N
       new_len = 14 + 4
       new_len = 18

       C = (new_len - 1) + (N - 1)
       C = (18 - 1) + (4 - 1)
       C = 17 + 3
       C = 20

       came_from = C - P
       for P in new_len-N..new_len
       for P in 18-4..18
       for P in 14..18
           P = 14
               came_from = C - P
               came_from = 20 - 14
               came_from = 6
           P = 15
               came_from = C - P
               came_from = 20 - 15
               came_from = 5
           P = 16
               came_from = C - P
               came_from = 20 - 16
               came_from = 4
           P = 17
               came_from = C - P
               came_from = 20 - 17
               came_from = 3

     ----

     The Trick
     1) Figure out how big N needs to be for us to be able to find our positions.
     2) When you know N, figure out which indexes in N that our wanted positions are in.
           len - start = start_of_our_indexes
     3) Take each position and recursively solve the came_from equation until came_from < seed.len()
     4) Take the char that came_from as the char for the solved position
     5) Build the string

*/
fn password(seed: &Vec<char>, start: usize, length: usize) -> Vec<char> {
    let mut v = Vec::with_capacity(length);
    for i in 0..length {
        let mut p = start + i;
        while p >= seed.len() {
            let (n, new_len) = find_n(p + 1, seed.len());
            let c = (new_len - 1) + (n - 1);
            let came_from = c - p;
            // println!("p: {:?}, came_from: {:?}, n: {:?}, new_len: {:?} c: {:?}", p, came_from, new_len, new_len,c);
            p = came_from;
        }
        v.push(seed[p]);
    }
    v
}

fn find_n(needed_size: usize, start_len: usize) -> (usize, usize) {
    // let mut n = 0;
    // let mut len = start_len;
    // loop {
    //     n += 1;
    //     len += n;
    //     if len >= needed_size {
    //         return (n, len);
    //     }
    // }

    /*
    let k = start_len + (N * (N+1) / 2)
    k - start_len = (N*(N+1))/2
    (k - start_len)*2 = N*(N+1)
    (k - start_len)*2 = N^2 + N
    0 = N^2 + N - ((k - start_len)*2)

    1+2+3+4 ... +n = n(n+1)/2

    len = start_len + ((n*(n+1))/2)
    d = needed_size - start_len
    goal: (n*(n+1))/2 >= d

    (n*(n+1)) >= 2*d

    n = (-1 + sqrt(1 + (4*2*d))/2
        (-1 + sqrt(1+ (8*d))/2
     */

    let missing = needed_size - start_len;
    let mut n = ((8 * missing + 1).isqrt() - 1) / 2;
    if (n * (n + 1)) / 2 < missing {
        n += 1;
    }
    n = n.max(1);
    let len = start_len + n * (n + 1) / 2;
    (n, len)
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
        let input = "src/day8/input.txt";
        assert_eq!("kqrbhfpvqrpfkqrb", part_a(input));
    }

    #[ignore]
    #[test]
    fn real_b() {
        let input = "src/day8/input.txt";
        assert_eq!("bhffprqvpbhqkfqv", part_b(input));
    }

    #[test]
    fn part_a_test_input() {
        let input = "src/day8/test-input.txt";
        let result = part_a(input);
        assert_eq!("dceacbed", result);
    }
    #[test]
    fn part_a_test_input_solve() {
        let input = "src/day8/test-input.txt";
        let (v, s, l) = parse(input);
        let vec = password(&v, s - 1, l);
        println!("{:?}", vec);
        let result = vec.iter().map(|c| *c).collect::<String>();
        assert_eq!("dceacbed", result);
    }

    #[test]
    fn part_b_test_input() {
        let input = "src/day8/test-input.txt";
        let result = part_b(input);
        assert_eq!("edebcaac", result);
    }
}
