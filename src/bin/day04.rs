use anyhow::Result;
use aoc_2026::{read_input, timed_part};
use std::{collections::HashMap, fmt::DebugList};

fn main() -> Result<()> {
    let input = read_input!()?;

    timed_part("Part 1", || part1(&input))?;
    timed_part("Part 2", || part2(&input))?;
    Ok(())
}

pub fn part1(input: &str) -> Result<i32> {
    let mut total_instructions = 0;

    for line in input.lines().filter(|line| !line.is_empty()) {
        total_instructions += minimum_instructions(line);
    }

    Ok(total_instructions)
}

fn minimum_instructions(line: &str) -> i32 {
    let barcode = line.as_bytes();

    for pattern_length in 1..=barcode.len() {
        let mut pattern = vec![None; pattern_length];
        let mut matches = true;

        for (index, &color) in barcode.iter().enumerate() {
            if color == b'?' {
                continue;
            }

            let slot = index % pattern_length;

            match pattern[slot] {
                Some(existing) if existing != color => {
                    matches = false;
                    break;
                }
                _ => pattern[slot] = Some(color),
            }
        }

        if matches {
            return pattern_length as i32;
        }
    }

    0
}

pub fn part2(input: &str) -> Result<i32> {
    let barcode: String = input.lines().collect();

    Ok(minimum_instructions(&barcode))
}
