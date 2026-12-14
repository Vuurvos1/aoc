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

        score(&state)
    }

    fn solve_p2(&self, input: &str) -> impl Display {
        let mut state = State::parse(input);

        let work: Vec<usize> = (0..state.possible.len())
            .filter(|&i| state.possible[i] != 0)
            .collect();
        if !state.propagate(work) {
            return 0;
        }

        let undecided: Vec<usize> = (0..state.possible.len())
            .filter(|&i| state.possible[i].count_ones() > 2)
            .collect();
        let state = solve_state(state, 0, &undecided).unwrap();

        score(&state)
    }
}

fn opp(d: u8) -> u8 {
    d ^ if d < 4 { 3 } else { 12 } // N<->S, W<->E
}

fn cost(mask: u8) -> usize {
    match mask {
        m if m == BN | BS => 2,  // |
        m if m == BW | BE => 3,  // -
        m if m == BE | BS => 5,  // F
        m if m == BW | BS => 7,  // 7
        m if m == BN | BE => 11, // L
        m if m == BN | BW => 13, // J
        _ => 0,                  // '#', or still undecided
    }
}

fn score(state: &State) -> usize {
    state
        .possible
        .iter()
        .enumerate()
        .map(|(idx, &p)| cost(p) * (1 + idx / state.w + (idx % state.w) * 1000))
        .sum()
}

#[derive(Clone)]
struct State {
    w: usize,
    possible: Vec<u8>, // ends this cell could still use
    required: Vec<u8>, // ends it must use
    linked: Vec<u8>,   // ends whose edge is already counted in a fragment
    other: Vec<u16>,   // at a fragment end: the cell at the opposite end
    len: Vec<u16>,     // at a fragment end: number of cells in the fragment
    total: usize,      // number of non '#' cells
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
            other: (0..n as u16).collect(), // every cell starts as its own fragment
            len: vec![1; n],
            total,
        }
    }

    // join line endings at a and b, false closes a loop that doesn't cover every cell
    fn link(&mut self, a: usize, b: usize) -> bool {
        let (ea, eb) = (self.other[a] as usize, self.other[b] as usize);

        if ea == b {
            // a's far end is b: same fragment, so this edge closes a loop
            return self.len[a] as usize == self.total;
        }

        // otherwise merge: the new ends are ea and eb
        let l = self.len[a] + self.len[b];
        self.other[ea] = eb as u16;
        self.other[eb] = ea as u16;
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

            // drop ends toward neighbours that can't face back
            for (bit, step) in DIRS {
                if p & bit != 0 && self.possible_of(i, step) & opp(bit) == 0 {
                    p &= !bit;
                }
            }
            // exactly two ends left: both are required
            if p.count_ones() == 2 {
                r = p;
            }
            // two required: possible is exactly those
            if r.count_ones() == 2 {
                p = r;
            }
            // contradiction
            if r & !p != 0 || r.count_ones() > 2 || p.count_ones() < 2 {
                return false;
            }

            self.possible[i] = p;
            self.required[i] = r;

            // what I require, my neighbour must require back; record each edge once
            for (bit, step) in DIRS {
                if r & bit != 0 && self.linked[i] & bit == 0 {
                    let n = self.neighbour(i, step).unwrap(); // exists: bit survived, maybe prune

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

            if p != old_p {
                for (_, step) in DIRS {
                    if let Some(n) = self.neighbour(i, step) {
                        work.push(n);
                    }
                }
            }
        }
        true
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
    fn pick(&self, near: usize, cells: &[usize]) -> Option<usize> {
        let w = self.w;
        let (nr, nc) = (near / w, near % w);
        cells.iter().copied().min_by_key(|&i| {
            let options = (self.possible[i] & !self.required[i]).count_ones();
            (options, (i / w).abs_diff(nr) + (i % w).abs_diff(nc))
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

const BN: u8 = 0b0001;
const BS: u8 = 0b0010;
const BW: u8 = 0b0100;
const BE: u8 = 0b1000;

const DIRS: [(u8, (isize, isize)); 4] = [(BN, (-1, 0)), (BS, (1, 0)), (BW, (0, -1)), (BE, (0, 1))];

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

fn solve_state(mut state: State, near: usize, undecided: &[usize]) -> Option<State> {
    let undecided: Vec<usize> = undecided
        .iter()
        .copied()
        .filter(|&i| state.possible[i].count_ones() > 2)
        .collect();

    // already been propagated
    let Some(i) = state.pick(near, &undecided) else {
        return Some(state);
    };

    let bits: Vec<u8> = DIRS
        .iter()
        .map(|d| d.0)
        .filter(|&b| state.possible[i] & !state.required[i] & b != 0)
        .collect();

    for (k, &bit) in bits.iter().enumerate() {
        if k + 1 == bits.len() {
            // last candidate: nobody needs `state` afterwards, so reuse it instead of cloning
            return if state.assume(i, bit) {
                solve_state(state, i, &undecided)
            } else {
                None
            };
        }

        let mut next = state.clone();
        if next.assume(i, bit) {
            if let Some(done) = solve_state(next, i, &undecided) {
                return Some(done);
            }
        }
        state.possible[i] &= !bit; // that end is ruled out for the later siblings
    }

    None
}
