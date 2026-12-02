use std::{collections::HashMap, fmt::DebugList};

use anyhow::Result;
use aoc_2026::{input_path, lines, read_to_string};

fn main() -> Result<()> {
    let input = read_to_string(input_path(1))?;

    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<i32> {
    let sequence = lines(input);
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for step in sequence {
        *counts.entry(step).or_insert(0) += 1;
    }
    let mut ranked: Vec<_> = counts.iter().collect();
    ranked.sort_unstable_by(|a, b| b.1.cmp(a.1));

    let product: i32 = ranked
        .iter()
        .take(3)
        .map(|(step, _)| step.parse::<i32>())
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .product();

    Ok(product as i32)
}
fn part2(input: &str) -> Result<i32> {
        let sequence = lines(input);
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for step in sequence {
        *counts.entry(step).or_insert(0) += 1;
    }
    let mut ranked: Vec<_> = counts.iter().collect();
    ranked.sort_unstable_by(|a, b| a.1.cmp(b.1));

    let product: i32 = ranked
        .iter()
        .take(3)
        .map(|(step, _)| step.parse::<i32>())
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .product();

    Ok(product as i32)
}
