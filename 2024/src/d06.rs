use std::collections::HashSet;

use crate::Solution;

pub struct Day06;

const DIRS: [(i32, i32); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

impl Solution for Day06 {
    type Part1 = usize;
    type Part2 = usize;

    fn solve_p1(&self, input: &str) -> Self::Part1 {
        // y, x grid
        let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

        let mut pos = find_start_pos(&grid);

        let mut direction: (i32, i32) = (-1, 0); // up
        let mut visited: HashSet<(i32, i32)> = HashSet::new();

        loop {
            if pos.0 < 0
                || pos.0 >= grid.len() as i32 - 1
                || pos.1 < 0
                || pos.1 >= grid[0].len() as i32 - 1
            {
                break;
            }

            pos = (pos.0 + direction.0, pos.1 + direction.1);

            // turn right if # else to forward
            if grid[pos.0 as usize][pos.1 as usize] == '#' {
                pos = (pos.0 - direction.0, pos.1 - direction.1);
                direction = (direction.1, -direction.0);
            }

            visited.insert(pos);
        }

        visited.len()
    }

    fn solve_p2(&self, input: &str) -> Self::Part2 {
        // y, x grid
        let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
        let width = grid[0].len();

        let start_pos = find_start_pos(&grid);
        let mut pos = start_pos.clone();

        let mut blockades = 0;

        let mut dir = 0b0000; // up
        let mut visited= vec![false; grid.len() * width];
        visited[start_pos.0 as usize * width + start_pos.1 as usize] = true; // can't put obstacle on start
        
        let mut base_path: Vec<((i32, i32), (i32, i32), u8)> = Vec::new();
        loop {
            let next_pos = (pos.0 + DIRS[dir as usize].0, pos.1 + DIRS[dir as usize].1);

            if next_pos.0 < 0
                || next_pos.0 >= grid.len() as i32
                || next_pos.1 < 0
                || next_pos.1 >= grid[0].len() as i32
            {
                break;
            }

            if grid[next_pos.0 as usize][next_pos.1 as usize] == '#' {
                dir = (dir + 1) & 3;
                continue; // turn without moving
            }

            let i = next_pos.0 as usize * width + next_pos.1 as usize;
            if !visited[i] {
                visited[i] = true;
                base_path.push((next_pos, pos, dir));
            }

            pos = next_pos;
        }
        
        let mut seen = vec![0u8; grid.len() * grid[0].len()];
        for (obstacle, pos, dir) in base_path {
            if has_loop(&grid, pos, dir, obstacle, &mut seen) {
                blockades += 1;
            }
        }

        blockades
    }
}

fn has_loop(grid: &[Vec<char>], start_pos: (i32, i32), startdir: u8, obstacle: (i32, i32), seen: &mut [u8]) -> bool {
    let mut pos = start_pos;
    let mut dir = startdir;
    seen.fill(0);

    loop {
        let next_pos = (pos.0 + DIRS[dir as usize].0, pos.1 + DIRS[dir as usize].1);

        // out of bounds
        if next_pos.0 < 0
            || next_pos.0 >= grid.len() as i32
            || next_pos.1 < 0
            || next_pos.1 >= grid[0].len() as i32
        {
            return false;
        }

        if grid[next_pos.0 as usize][next_pos.1 as usize] == '#' || next_pos == obstacle {
            let i = pos.0 as usize * grid[0].len() + pos.1 as usize;
            let bit = 1 << dir;
            if seen[i] & bit != 0 {
                return true;
            }
            seen[i] |= bit;

            dir = (dir + 1) & 3;
        } else {
            pos = next_pos;
        }
    }
}

fn find_start_pos(grid: &Vec<Vec<char>>) -> (i32, i32) {
    for y in 0..grid.len() {
        for x in 0..grid[y].len() {
            if grid[y][x] == '^' {
                return (y as i32, x as i32);
            }
        }
    }

    panic!("Start position not found");
}
