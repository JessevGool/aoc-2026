use std::{collections::{HashMap, HashSet}, fmt::DebugList};

use anyhow::Result;
use aoc_2026::{input_path, lines, read_to_string};

/**
 * # is a tree, . is ground
 * Count the number of squares formed by trees
 */

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Tree,
    Ground,
}

struct Square {
    top_left: (usize, usize),
    top_right: (usize, usize),
    bottom_left: (usize, usize),
    bottom_right: (usize, usize),
}

fn parse_grid(input: &str) -> Vec<Vec<Tile>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Tile::Tree,
                    '.' => Tile::Ground,
                    _ => panic!("Unexpected character"),
                })
                .collect()
        })
        .collect()
}
fn main() -> Result<()> {
    let input = read_to_string(input_path(3))?;

    println!("Part 1: {}", part1(&input)?);
    println!("Part 2: {}", part2(&input)?);
    Ok(())
}

fn part1(input: &str) -> Result<i32> {
    let mut squares: Vec<Square> = Vec::new();
    let grid = parse_grid(input);
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] == Tile::Tree {
                for size in 1.. {
                    if i + size < grid.len() && j + size < grid[i].len() {
                        if grid[i][j + size] == Tile::Tree
                            && grid[i + size][j] == Tile::Tree
                            && grid[i + size][j + size] == Tile::Tree
                        {
                            squares.push(Square {
                                top_left: (i, j),
                                top_right: (i, j + size),
                                bottom_left: (i + size, j),
                                bottom_right: (i + size, j + size),
                            });
                        }
                    } else {
                        break;
                    }
                }
            }
        }
    }
    Ok(squares.len() as i32)
}

fn part2(input: &str) -> Result<i32> {
    let grid = parse_grid(input);
    let mut trees = Vec::new();

    for (y, row) in grid.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            if *tile == Tile::Tree {
                trees.push((x as isize, y as isize));
            }
        }
    }

    let tree_set: HashSet<_> = trees.iter().copied().collect();
    let mut squares = HashSet::new();

    for &(x, y) in &trees {
        for &(other_x, other_y) in &trees {
            if (x, y) == (other_x, other_y) {
                continue;
            }

            let dx = other_x - x;
            let dy = other_y - y;

            let third = (x - dy, y + dx);
            let fourth = (other_x - dy, other_y + dx);

            if tree_set.contains(&third) && tree_set.contains(&fourth) {
                let mut corners = [(x, y), (other_x, other_y), third, fourth];
                corners.sort_unstable();
                squares.insert(corners);
            }
        }
    }

    Ok(squares.len() as i32)
}
