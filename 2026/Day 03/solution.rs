use std::fs;
use std::io::Error;
use std::collections::hash_map::{HashMap, Entry};
use std::cmp;

fn read_grid() -> Vec<Vec<char>> {
    let contents = fs::read_to_string("input.txt")
        .expect("Failed to read file");

    let grid: Vec<Vec<char>> = contents
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    // Access a character
    println!("{}", grid[0][0]); // #

    // Print the grid
    for row in &grid {
        println!("{:?}", row);
    }

    grid
}

fn main() -> Result<(), Error> {
    let grid = read_grid();
    let mut square_count = 0;
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] == '.' {
                continue;
            }
            // check if x,y is top left corner of a square
            // with len i
            let max_size = cmp::min(grid[y].len() - x, grid.len() - y);
            for i in 1..max_size {
                if grid[y+i][x  ] == '#'
                && grid[y  ][x+i] == '#'
                && grid[y+i][x+i] == '#' {
                    square_count += 1;
                }
            }
        }
    }

    println!("part 1: {square_count:?}");

    Ok(())
}