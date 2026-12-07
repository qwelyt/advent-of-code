use std::fmt::Display;
use std::time::{Duration, Instant};

pub fn time<T: Display>(f: fn(&str) -> T, input: &str, part: &str) {
    let start = Instant::now();
    let result = f(input);
    let end = Instant::now();
    println!(
        "Part {}: {}, took {}ns",
        part,
        result,
        end.duration_since(start).as_nanos()
    )
}

pub fn time_all(f: fn()) {
    let start = Instant::now();
    f();
    let end = Instant::now();
    println!(
        "#### Total: {}ns ####",
        end.duration_since(start).as_nanos()
    )
}

#[allow(dead_code)]
pub fn timed<T>(label:&str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = f();
    println!("{label}: {:?}", start.elapsed().as_nanos());
    result
}

#[allow(dead_code)]
pub fn bench<T>(iters: u32, mut f: impl FnMut() -> T) -> Duration {
    // warm up
    for _ in 0..10 {
        std::hint::black_box(f());
    }
    let start = Instant::now();
    for _ in 0..iters {
        std::hint::black_box(f());
    }
    start.elapsed() / iters
}