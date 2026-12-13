use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashSet, VecDeque},
    fmt::Display,
};

use crate::Solution;

pub struct Day10;

impl Solution for Day10 {
    fn solve_p1(&self, input: &str) -> impl Display {
        let grids: Vec<Vec<Vec<char>>> = input
            .split("\n\n")
            .map(|grid| grid.lines().map(|l| l.chars().collect()).collect())
            .collect();

        let mut sum = 1;
        for grid in grids {
            let mut count = 0;

            // for every @
            let starts = grid.iter().enumerate().flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter(move |&(_, &c)| c == '@')
                    .map(move |(x, _)| (x, y))
            });

            for start in starts {
                if let Some(len) = shortest_path(&grid, start) {
                    count += len
                }
            }

            sum *= count;
        }

        sum
    }

    fn solve_p2(&self, input: &str) -> impl Display {
        let grids: Vec<Vec<Vec<char>>> = input
            .split("\n\n")
            .map(|grid| grid.lines().map(|l| l.chars().collect()).collect())
            .collect();

        let mut sum = 1;
        for grid in grids {
            let mut count = 0;

            let starts = grid
                .iter()
                .enumerate()
                .flat_map(|(y, row)| {
                    row.iter()
                        .enumerate()
                        .filter(move |&(_, &c)| c == '@')
                        .map(move |(x, _)| (x, y))
                })
                .collect();

            if let Some(len) = shortest_sync(&grid, starts) {
                dbg!(len);
                count += len
            }

            sum *= count;
        }

        sum
    }
}

const DIRS: [(i32, i32); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

fn shortest_path(grid: &[Vec<char>], start: (usize, usize)) -> Option<usize> {
    let (h, w) = (grid.len(), grid[0].len());
    let mut dist = vec![vec![usize::MAX; w]; h];
    let mut queue = VecDeque::new();

    dist[start.1][start.0] = 0;
    queue.push_back(start);

    while let Some((x, y)) = queue.pop_front() {
        if grid[y][x] == 'S' {
            return Some(dist[y][x]);
        }
        for (dx, dy) in [(0i32, 1i32), (0, -1), (1, 0), (-1, 0)] {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if grid[ny][nx] == '#' || dist[ny][nx] != usize::MAX {
                continue;
            }
            dist[ny][nx] = dist[y][x] + 1;
            queue.push_back((nx, ny));
        }
    }
    None
}

fn shortest_sync(grid: &[Vec<char>], starts: Vec<(usize, usize)>) -> Option<usize> {
    let (h, w) = (grid.len(), grid[0].len());

    // dist[y][x]: steps to the nearest S (multi-source BFS)
    let mut dist = vec![vec![u16::MAX; w]; h];
    let mut queue = VecDeque::new();
    for y in 0..h {
        for x in 0..w {
            if grid[y][x] == 'S' {
                dist[y][x] = 0;
                queue.push_back((x, y));
            }
        }
    }
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in DIRS {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                continue;
            }
            let (nx, ny) = (nx as usize, ny as usize);
            if grid[ny][nx] == '#' || dist[ny][nx] != u16::MAX {
                continue;
            }
            dist[ny][nx] = dist[y][x] + 1;
            queue.push_back((nx, ny));
        }
    }

    // lower bound on steps left: the farthest robot from its nearest S
    let heuristic =
        |robots: &[(usize, usize)]| robots.iter().map(|&(x, y)| dist[y][x]).max().unwrap() as usize;

    let mut starts = starts;
    starts.sort_unstable();
    starts.dedup();
    if heuristic(&starts) == u16::MAX as usize {
        return None; // some robot can never reach an S
    }

    let mut heap = BinaryHeap::new();
    let mut seen = HashSet::new();
    heap.push(Reverse((heuristic(&starts), 0, starts.clone())));
    seen.insert(starts);

    while let Some(Reverse((_, steps, robots))) = heap.pop() {
        if heuristic(&robots) == 0 {
            return Some(steps);
        }

        for (dx, dy) in DIRS {
            let mut next: Vec<(usize, usize)> = Vec::with_capacity(robots.len());

            for &(x, y) in &robots {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                let open = nx >= 0
                    && ny >= 0
                    && nx < w as i32
                    && ny < h as i32
                    && grid[ny as usize][nx as usize] != '#';
                let (px, py) = if open {
                    (nx as usize, ny as usize)
                } else {
                    (x, y)
                };

                next.push((px, py));
            }

            next.sort_unstable();
            next.dedup(); // robots on the same cell merge

            if seen.insert(next.clone()) {
                heap.push(Reverse((steps + 1 + heuristic(&next), steps + 1, next)));
            }
        }
    }

    None
}
