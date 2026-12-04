use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

pub fn timed_part<T: std::fmt::Display>(
    label: &str,
    mut solve: impl FnMut() -> anyhow::Result<T>,
) -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let runs: u32 = match args.as_slice() {
        [] => 1,
        [flag, count] if flag == "--runs" => count.parse()?,
        _ => anyhow::bail!("Usage: --runs <positive number>"),
    };
    anyhow::ensure!(runs > 0, "The number of runs must be greater than zero");

    let mut total = Duration::ZERO;
    let mut fastest = Duration::MAX;
    let mut slowest = Duration::ZERO;
    let mut result = None;
    for _ in 0..runs {
        let start = Instant::now();
        let value = std::hint::black_box(solve()?);
        let elapsed = start.elapsed();
        total += elapsed;
        fastest = fastest.min(elapsed);
        slowest = slowest.max(elapsed);
        result = Some(value);
    }
    println!("{label}: {}", result.expect("runs is positive"));
    println!("  {runs} runs | average: {:?} | fastest: {fastest:?} | slowest: {slowest:?}", total / runs);
    Ok(())
}
#[macro_export]
macro_rules! read_input {
    () => {
        {
            let name = std::path::Path::new(file!())
                .file_stem()
                .expect("source file has a name");
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("inputs")
                .join(name)
                .with_extension("txt");
            std::fs::read_to_string(path)
        }
    };
}

pub fn read_to_string<P: AsRef<Path>>(path: P) -> std::io::Result<String> {
    fs::read_to_string(path)
}

pub fn input_path(day: u8) -> String {
    format!("inputs/day{:02}.txt", day)
}

pub fn input_path_test(day: u8) -> String {
    format!("inputs/day{:02}test.txt", day)
}


pub fn lines(input: &str) -> impl Iterator<Item = &str> {
    input.lines().filter(|l| !l.is_empty())
}
