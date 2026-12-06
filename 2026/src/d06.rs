use crate::Solution;
use std::collections::{HashMap, HashSet};
use std::fmt::Display;

pub struct Day06;

type Graph = HashMap<u32, Vec<u32>>;

impl Solution for Day06 {
    fn solve_p1(&self, input: &str) -> impl Display {
        let nodes = parse(input);

        let corner = *nodes.keys().find(|k| nodes[*k].len() == 2).unwrap();
        let mut row = vec![corner];
        let mut cur = *nodes[&corner].iter().next().unwrap();

        loop {
            row.push(cur);

            // reached the next corner
            if nodes[&cur].len() == 2 {
                break;
            }

            cur = *nodes[&cur]
                .iter()
                .find(|n| nodes[*n].len() <= 3 && !row.contains(n))
                .unwrap();
        }

        // build the remaining rows: the only unvisited neighbour of a cell is the cell below it
        let mut seen: HashSet<u32> = row.iter().copied().collect();
        let mut grid: Vec<Vec<u32>> = vec![row];
        loop {
            let next: Vec<u32> = grid
                .last()
                .unwrap()
                .iter()
                .filter_map(|n| nodes[n].iter().copied().find(|m| !seen.contains(m)))
                .collect();

            if next.is_empty() {
                break;
            }

            seen.extend(&next);
            grid.push(next);
        }

        let (h, w) = (grid.len(), grid[0].len());
        grid[h / 2][w / 2]
    }

    fn solve_p2(&self, input: &str) -> impl Display {
        let nodes = parse(input);

        let corner = *nodes.iter().find(|(_, n)| n.len() == 2).unwrap().0;
        let mut row = vec![corner];
        let mut cur = *nodes[&corner].iter().next().unwrap();

        loop {
            row.push(cur);

            // reached the next corner
            if nodes[&cur].len() == 2 {
                break;
            }

            cur = *nodes[&cur]
                .iter()
                .find(|n| nodes[*n].len() <= 3 && !row.contains(n))
                .unwrap();
        }

        // build the remaining rows: the only unvisited neighbour of a cell is the cell below it
        let mut seen: HashSet<u32> = row.iter().copied().collect();
        let mut grid: Vec<Vec<u32>> = vec![row];
        loop {
            let next: Vec<u32> = grid
                .last()
                .unwrap()
                .iter()
                .filter_map(|n| nodes[n].iter().copied().find(|m| !seen.contains(m)))
                .collect();

            if next.is_empty() {
                break;
            }

            seen.extend(&next);
            grid.push(next);
        }

        // flip and rotate grid so nodes are at coordinates:
        // 1 47,30
        // 2 29,59
        // 3 56,35
        let (p1, p2, p3, p2026) = (
            find(1, &grid),
            find(2, &grid),
            find(3, &grid),
            find(2026, &grid),
        );
        const ORIENTATIONS: [[i32; 4]; 8] = [
            [1, 0, 0, 1],
            [0, -1, 1, 0],
            [-1, 0, 0, -1],
            [0, 1, -1, 0], // rotations
            [-1, 0, 0, 1],
            [0, 1, 1, 0],
            [1, 0, 0, -1],
            [0, -1, -1, 0], // reflections
        ];

        let anchors = [(p1, (47, 30)), (p2, (29, 59)), (p3, (56, 35))];

        let offset_for = |m, (pos, (tx, ty))| {
            let (x, y) = apply(m, pos);
            (tx - x, ty - y)
        };

        let (m, offset) = ORIENTATIONS
            .iter()
            .find_map(|&m| {
                let first = offset_for(m, anchors[0]);
                anchors
                    .iter()
                    .all(|&a| offset_for(m, a) == first)
                    .then_some((m, first))
            })
            .unwrap();

        let (x, y) = apply(m, p2026);
        format!("{},{}", x + offset.0, y + offset.1)
    }
}

fn parse(input: &str) -> Graph {
    let mut nodes: Graph = HashMap::new();
    for line in input.lines() {
        let (node, connections) = line.split_once("-").unwrap();
        let node: u32 = node.parse().unwrap();
        for c in connections.split(",") {
            let c: u32 = c.parse().unwrap();
            nodes.entry(node).or_default().push(c);
            nodes.entry(c).or_default().push(node);
        }
    }
    nodes
}

fn apply([a, b, c, d]: [i32; 4], (r, c0): (i32, i32)) -> (i32, i32) {
    (a * r + b * c0, c * r + d * c0)
}

fn find(id: u32, grid: &[Vec<u32>]) -> (i32, i32) {
    let out = grid
        .iter()
        .enumerate()
        .find_map(|(r, row)| row.iter().position(|&n| n == id).map(|c| (r, c)))
        .unwrap();
    (out.0 as i32, out.1 as i32)
}
