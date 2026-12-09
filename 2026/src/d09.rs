use crate::Solution;
use std::fmt;
use std::fmt::Display;

pub struct Day09;

impl Solution for Day09 {
    fn solve_p1(&self, input: &str) -> impl Display {
        let mut state = State::parse(input);

        let work: Vec<usize> = (0..state.possible.len())
            .filter(|&i| state.possible[i] != 0)
            .collect();
        state.propagate(work);

        let grid = state.to_grid();

        let mut sum = 0;
        for (i, row) in grid.iter().enumerate() {
            for (j, c) in row.iter().enumerate() {
                let cost = match c {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => 0,
                };
                sum += cost * (1 + i + j * 1000);
            }
        }

        sum
    }

    fn solve_p2(&self, input: &str) -> impl Display {
        // let grid: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
        let mut state = State::parse(input);

        let work: Vec<usize> = (0..state.possible.len())
            .filter(|&i| state.possible[i] != 0)
            .collect();
        if !state.propagate(work) {
            return 0;
        }
        let state = solve_state(state, 0).unwrap();

        let grid = state.to_grid();

        let mut sum = 0;
        for (i, row) in grid.iter().enumerate() {
            for (j, c) in row.iter().enumerate() {
                let cost = match c {
                    '|' => 2,
                    '-' => 3,
                    'F' => 5,
                    '7' => 7,
                    'L' => 11,
                    'J' => 13,
                    _ => 0,
                };
                sum += cost * (1 + i + j * 1000);
            }
        }

        // println!("{}", state);

        sum
    }
}

// (row, col) steps
const N: (isize, isize) = (-1, 0);
const S: (isize, isize) = (1, 0);
const W: (isize, isize) = (0, -1);
const E: (isize, isize) = (0, 1);

// the two x's around each tile, straight from your traces
fn links(c: char) -> Option<[(isize, isize); 2]> {
    match c {
        '-' => Some([W, E]), // x-x
        '|' => Some([N, S]), // x / | / x
        '7' => Some([W, S]), // x7 / .x
        'F' => Some([E, S]), // Fx / x.
        'L' => Some([N, E]), // x. / Lx
        'J' => Some([N, W]), // .x / xJ
        _ => None,
    }
}

fn opposite((dr, dc): (isize, isize)) -> (isize, isize) {
    (-dr, -dc)
}

fn is_single_loop(grid: &[Vec<char>]) -> bool {
    let total = grid.iter().flatten().filter(|&&t| t != '#').count();

    let start = (0, 0);
    let (mut r, mut c) = start;

    let mut from = None;
    let mut steps = 0;

    loop {
        let ends = links(grid[r][c]).unwrap();
        let step = *ends.iter().find(|&&s| Some(s) != from).unwrap();
        r = (r as isize + step.0) as usize;
        c = (c as isize + step.1) as usize;
        from = Some(opposite(step));
        steps += 1;

        if (r, c) == start {
            return steps == total;
        }
    }
}

fn opp(d: u8) -> u8 {
    d ^ if d < 4 { 3 } else { 12 } // N<->S, W<->E
}

#[derive(Clone)]
struct State {
    w: usize,
    possible: Vec<u8>, // ends this cell could still use
    required: Vec<u8>, // ends it must use
    linked: Vec<u8>,   // ends whose edge is already counted in a fragment
    other: Vec<u32>,   // at a fragment end: the cell at the opposite end
    len: Vec<u32>,     // at a fragment end: number of cells in the fragment
    total: usize,      // number of non-'#' cells
}

impl State {
    fn parse(input: &str) -> State {
        let lines: Vec<&str> = input.lines().collect();
        let w = lines[0].len();

        let mut possible = Vec::with_capacity(lines.len() * w);
        let mut required = Vec::with_capacity(lines.len() * w);

        for line in &lines {
            for ch in line.chars() {
                match ch {
                    '#' => {
                        possible.push(0);
                        required.push(0);
                    }
                    '.' => {
                        possible.push(BN | BS | BW | BE);
                        required.push(0);
                    }
                    t => {
                        possible.push(mask_of(t));
                        required.push(mask_of(t));
                    }
                }
            }
        }

        let n = possible.len();
        let total = possible.iter().filter(|&&p| p != 0).count();

        State {
            w,
            possible,
            required,
            linked: vec![0; n],
            other: (0..n as u32).collect(), // every cell starts as its own fragment
            len: vec![1; n],
            total,
        }
    }

    // join the fragments ending at a and b; false = this closes a loop that
    // doesn't cover every cell
    fn link(&mut self, a: usize, b: usize) -> bool {
        let (ea, eb) = (self.other[a] as usize, self.other[b] as usize);

        if ea == b {
            // a's far end is b: same fragment, so this edge closes a loop
            return self.len[a] as usize == self.total;
        }

        // otherwise merge: the new ends are ea and eb
        let l = self.len[a] + self.len[b];
        self.other[ea] = eb as u32;
        self.other[eb] = ea as u32;
        self.len[ea] = l;
        self.len[eb] = l;
        true
    }

    fn h(&self) -> usize {
        self.possible.len() / self.w
    }

    // index of the neighbour in direction `step`, or None if off the grid
    fn neighbour(&self, i: usize, (dr, dc): (isize, isize)) -> Option<usize> {
        let (r, c) = (i / self.w, i % self.w);
        let nr = r.checked_add_signed(dr).filter(|&r| r < self.h())?;
        let nc = c.checked_add_signed(dc).filter(|&c| c < self.w)?;
        Some(nr * self.w + nc)
    }

    fn possible_of(&self, i: usize, step: (isize, isize)) -> u8 {
        self.neighbour(i, step).map_or(0, |n| self.possible[n]) // 0 for off-grid and '#'
    }

    fn propagate(&mut self, mut work: Vec<usize>) -> bool {
        while let Some(i) = work.pop() {
            if self.possible[i] == 0 {
                continue; // '#'
            }

            let (old_p, old_r) = (self.possible[i], self.required[i]);
            let (mut p, mut r) = (old_p, old_r);

            // 1. drop ends toward neighbours that can't face back
            for (bit, step) in DIRS {
                if p & bit != 0 && self.possible_of(i, step) & opp(bit) == 0 {
                    p &= !bit;
                }
            }
            // 2. exactly two ends left: both are required
            if p.count_ones() == 2 {
                r = p;
            }
            // 3. two required: possible is exactly those
            if r.count_ones() == 2 {
                p = r;
            }
            // 5. contradiction
            if r & !p != 0 || r.count_ones() > 2 || p.count_ones() < 2 {
                return false;
            }

            self.possible[i] = p;
            self.required[i] = r;

            // 4. what I require, my neighbour must require back; record each edge once
            for (bit, step) in DIRS {
                if r & bit != 0 && self.linked[i] & bit == 0 {
                    let n = self.neighbour(i, step).unwrap(); // exists: bit survived rule 1

                    self.linked[i] |= bit;
                    self.linked[n] |= opp(bit);
                    if self.linked[n].count_ones() > 2 {
                        return false;
                    }

                    if self.required[n] & opp(bit) == 0 {
                        self.required[n] |= opp(bit);
                        work.push(n);
                    }

                    if !self.link(i, n) {
                        return false;
                    }
                }
            }

            // my masks changed, so the neighbours may be able to prune now
            if (p, r) != (old_p, old_r) {
                for (_, step) in DIRS {
                    if let Some(n) = self.neighbour(i, step) {
                        work.push(n);
                    }
                }
            }
        }
        true
    }

    fn to_grid(&self) -> Vec<Vec<char>> {
        self.possible
            .chunks(self.w)
            .map(|row| {
                row.iter()
                    .map(|&p| match p.count_ones() {
                        2 => tile_of(p),
                        0 => '#',
                        _ => '.', // still undecided
                    })
                    .collect()
            })
            .collect()
    }

    // force an end at cell i, then re-check it and its neighbours; false = contradiction
    fn assume(&mut self, i: usize, bit: u8) -> bool {
        self.required[i] |= bit;
        let mut work = vec![i];
        for (_, step) in DIRS {
            if let Some(n) = self.neighbour(i, step) {
                work.push(n);
            }
        }
        self.propagate(work)
    }

    // undecided cell with the fewest options, ties broken by closeness to `near`
    fn pick(&self, near: usize) -> Option<usize> {
        (0..self.possible.len())
            .filter(|&i| self.possible[i].count_ones() > 2)
            .min_by_key(|&i| {
                let options = (self.possible[i] & !self.required[i]).count_ones();
                let dist =
                    (i / self.w).abs_diff(near / self.w) + (i % self.w).abs_diff(near % self.w);
                (options, dist)
            })
    }
}

impl Display for State {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in self.possible.chunks(self.w) {
            for &p in row {
                let ch = match p.count_ones() {
                    0 => '█', // '#'
                    2 => match tile_of(p) {
                        '-' => '─',
                        '|' => '│',
                        'F' => '┌',
                        '7' => '┐',
                        'L' => '└',
                        'J' => '┘',
                        c => c,
                    },
                    _ => '.', // still undecided
                };
                write!(f, "{ch}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

const BN: u8 = 1;
const BS: u8 = 2;
const BW: u8 = 4;
const BE: u8 = 8;

const DIRS: [(u8, (isize, isize)); 4] = [(BN, N), (BS, S), (BW, W), (BE, E)];

fn mask_of(c: char) -> u8 {
    match c {
        '-' => BW | BE,
        '|' => BN | BS,
        '7' => BW | BS,
        'F' => BE | BS,
        'L' => BN | BE,
        'J' => BN | BW,
        _ => 0,
    }
}

fn tile_of(mask: u8) -> char {
    "-|7FLJ".chars().find(|&c| mask_of(c) == mask).unwrap()
}

fn solve_state(mut state: State, near: usize) -> Option<State> {
    // `state` has already been propagated
    let Some(i) = state.pick(near) else {
        return is_single_loop(&state.to_grid()).then_some(state); // all decided
    };

    for (bit, _) in DIRS {
        if state.possible[i] & !state.required[i] & bit != 0 {
            let mut next = state.clone();
            if next.assume(i, bit) {
                if let Some(done) = solve_state(next, i) {
                    return Some(done);
                }
            }
            state.possible[i] &= !bit; // that end is ruled out for the later siblings
        }
    }
    None
}
