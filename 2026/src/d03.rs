use crate::Solution;

pub struct Day03;

impl Solution for Day03 {
    type Part1 = u64;
    type Part2 = u64;

    fn solve_p1(&self, input: &str) -> Self::Part1 {
        let grid = input
            .lines()
            .map(|line| line.chars().collect::<Vec<char>>())
            .collect::<Vec<Vec<char>>>();

        let mut count = 0;

        let h = grid.len();
        let w = grid[0].len();
        for row in 0..h - 1 {
            for col in 0..w - 1 {
                for square_size in 1..(h - row).min(w - col) {
                    if grid[row][col] == '#'
                        && grid[row + square_size][col] == '#'
                        && grid[row][col + square_size] == '#'
                        && grid[row + square_size][col + square_size] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }

        count
    }

    fn solve_p2(&self, input: &str) -> Self::Part2 {
        let grid = input
            .lines()
            .map(|line| line.chars().collect::<Vec<char>>())
            .collect::<Vec<Vec<char>>>();

        let mut count = 0;

        let h = grid.len();
        let w = grid[0].len();
        for row in 0..h - 1 {
            for col in 0..w - 1 {
                for square_size in 1..(h - row).min(w - col) {
                    let s = square_size;
                    let edges: [Vec<char>; 4] = [
                        grid[row][col..col + s].to_vec(),
                        (0..s).map(|i| grid[row + i][col + s]).collect(),
                        (0..s).map(|i| grid[row + s][col + s - i]).collect(),
                        (0..s).map(|i| grid[row + s - i][col]).collect(),
                    ];

                    for i in 0..edges[0].len() {
                        if edges[0][i] == '#'
                            && edges[0][i] == edges[1][i]
                            && edges[0][i] == edges[2][i]
                            && edges[0][i] == edges[3][i]
                        {
                            count += 1;
                        }
                    }
                }
            }
        }

        count
    }
}
