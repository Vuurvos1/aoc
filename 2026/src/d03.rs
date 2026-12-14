use crate::Solution;
use rayon::prelude::*;
use std::fmt::Display;

pub struct Day03;

impl Solution for Day03 {
    fn solve_p1(&self, input: &str) -> impl Display {
        let grid: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();

        let mut count = 0;

        let h = grid.len();
        let w = grid[0].len();
        for row in 0..h - 1 {
            for col in 0..w - 1 {
                for square_size in 1..(h - row).min(w - col) {
                    if grid[row][col] == b'#'
                        && grid[row + square_size][col] == b'#'
                        && grid[row][col + square_size] == b'#'
                        && grid[row + square_size][col + square_size] == b'#'
                    {
                        count += 1;
                    }
                }
            }
        }

        count
    }

    fn solve_p2(&self, input: &str) -> impl Display {
        let grid: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();

        let h = grid.len();
        let w = grid[0].len();
        (0..h - 1)
            .into_par_iter()
            .map(|row| {
                let mut count = 0;
                for col in 0..w - 1 {
                    for square_size in 1..(h - row).min(w - col) {
                        let s = square_size;
                        for i in 0..s {
                            if grid[row][col + i] == b'#'
                                && grid[row + i][col + s] == b'#'
                                && grid[row + s][col + s - i] == b'#'
                                && grid[row + s - i][col] == b'#'
                            {
                                count += 1;
                            }
                        }
                    }
                }
                count
            })
            .sum::<usize>()
    }
}
