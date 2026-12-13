use crate::Solution;
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    fmt::Display,
};

pub struct Day12;

type Table = [[Option<u64>; 4]; 4];
type Grid = Vec<Vec<char>>;
type Rooms = HashMap<char, (Grid, Grid)>;
type Memo = HashMap<(char, usize), Table>;

const DIRS: [(isize, isize); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

const FLOOR: Table = [[Some(0); 4]; 4];

impl Solution for Day12 {
    fn solve_p1(&self, input: &str) -> impl Display {
        let rooms = parse(input);

        let table = table('T', 8 + 1, &rooms, &mut HashMap::new());

        table[3][1].unwrap()
    }

    fn solve_p2(&self, _input: &str) -> impl Display {
        0
    }
}

fn parse(input: &str) -> Rooms {
    let grid = |s: &str| -> Grid { s.lines().map(|l| l.chars().collect()).collect() };

    let mut rooms = Rooms::new();
    for part in input.split("\n\n\n") {
        let mut split = part.split("\n\n");
        // Room "T":
        let name = split.next().unwrap().split('"').nth(1).unwrap();
        let names = grid(split.next().unwrap());
        let floor = grid(split.next().unwrap());
        rooms.insert(name.chars().next().unwrap(), (names, floor));
    }
    rooms
}

fn table(name: char, depth: usize, rooms: &Rooms, memo: &mut Memo) -> Table {
    if let Some(&t) = memo.get(&(name, depth)) {
        return t;
    }

    let (names, floor) = &rooms[&name];
    let t = if depth == 0 {
        door_table(floor, &HashMap::from([('.', FLOOR)]))
    } else {
        // every name is replaced by the room one expansion lower
        let mut children = HashMap::new();
        for &child in names.iter().flatten() {
            let t = table(child, depth - 1, rooms, memo);
            children.insert(child, t);
        }
        door_table(names, &children)
    };

    memo.insert((name, depth), t);
    t
}

fn door_table(grid: &[Vec<char>], tables: &HashMap<char, Table>) -> Table {
    let (h, w) = (grid.len(), grid[0].len());
    let doors = [(0, w / 2), (h / 2, w - 1), (h - 1, w / 2), (h / 2, 0)];
    let cells: Vec<Option<Table>> = grid
        .iter()
        .flatten()
        .map(|c| tables.get(c).copied())
        .collect();
    let idx = |r: usize, c: usize, d: usize| (r * w + c) * 4 + d;

    let mut table = [[None; 4]; 4];
    for (i, &(sr, sc)) in doors.iter().enumerate() {
        if cells[sr * w + sc].is_none() {
            continue;
        }

        // dijkstra over "standing at door d of cell (r, c)"
        let mut dist = vec![u64::MAX; h * w * 4];
        let mut queue = BinaryHeap::from([Reverse((0, sr, sc, i))]);
        dist[idx(sr, sc, i)] = 0;

        while let Some(Reverse((steps, r, c, d))) = queue.pop() {
            if steps > dist[idx(r, c, d)] {
                continue;
            }

            let mut next = vec![];

            // cross the cell to one of its other doors
            for (to, cost) in cells[r * w + c].unwrap()[d].iter().enumerate() {
                if let Some(cost) = cost {
                    next.push((steps + cost, r, c, to));
                }
            }

            // step through the door, arriving at the opposite door of the neighbour
            let (dr, dc) = DIRS[d];
            if let (Some(nr), Some(nc)) = (r.checked_add_signed(dr), c.checked_add_signed(dc)) {
                if nr < h && nc < w && cells[nr * w + nc].is_some() {
                    next.push((steps + 1, nr, nc, (d + 2) % 4));
                }
            }

            for (steps, r, c, d) in next {
                if steps < dist[idx(r, c, d)] {
                    dist[idx(r, c, d)] = steps;
                    queue.push(Reverse((steps, r, c, d)));
                }
            }
        }

        for (j, &(r, c)) in doors.iter().enumerate() {
            let steps = dist[idx(r, c, j)];
            table[i][j] = (steps != u64::MAX).then_some(steps);
        }
    }

    table
}
