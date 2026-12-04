use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;

#[path = "../src/bin/day01.rs"]
mod day01;
#[path = "../src/bin/day02.rs"]
mod day02;
#[path = "../src/bin/day03.rs"]
mod day03;
#[path = "../src/bin/day04.rs"]
mod day04;

fn benchmark_days(c: &mut Criterion) {
    macro_rules! benchmark_day {
        ($day:ident) => {{
            let path = concat!(env!("CARGO_MANIFEST_DIR"), "/inputs/", stringify!($day), ".txt");
            let input = std::fs::read_to_string(path).expect("failed to read puzzle input");
            c.bench_function(concat!(stringify!($day), "_part1"), |b| {
                b.iter(|| black_box($day::part1(black_box(&input)).unwrap()))
            });
            c.bench_function(concat!(stringify!($day), "_part2"), |b| {
                b.iter(|| black_box($day::part2(black_box(&input)).unwrap()))
            });
        }};
    }

    benchmark_day!(day01);
    benchmark_day!(day02);
    benchmark_day!(day03);
    benchmark_day!(day04);
}

criterion_group!(benches, benchmark_days);
criterion_main!(benches);
