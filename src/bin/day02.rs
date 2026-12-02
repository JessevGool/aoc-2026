use anyhow::Result;
use aoc_2026::{input_path, read_to_string};
use std::{collections::HashMap, fmt::DebugList};

fn main() -> Result<()> {
    let input = read_to_string(input_path(2))?;

    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

/**
 *
 * A robot with program roygbv would travel a total distance of 11.
 * A robot with program vbgyor would travel a total distance of 30.
 * A robot with program vvvvvv would travel a total distance of 35.
 */
fn part1(input: &str) -> Result<i32> {
    let pattern = "roygbv";
    let mut current = 0;
    let mut distance = 0;

    for c in input.chars() {
        if let Some(next) = pattern.find(c) {
            let steps = (next + pattern.len() - current) % pattern.len();

            distance += if steps == 0 { pattern.len() } else { steps };
            current = next;
        }
    }

    Ok(distance as i32)
}
fn part2(input: &str) -> Result<i32> {
    let pattern = "roygbv";
    let sort_order = "rvbgyo";

    let mut chars: Vec<char> = input.chars().filter(|c| pattern.contains(*c)).collect();

    chars.sort_unstable_by_key(|c| sort_order.find(*c).unwrap());

    let mut current = 0;
    let mut distance = 0;

    for c in chars {
        let next = pattern.find(c).unwrap();
        let steps = (next + pattern.len() - current) % pattern.len();

        distance += if steps == 0 { pattern.len() } else { steps };
        current = next;
    }

    Ok(distance as i32)
}
