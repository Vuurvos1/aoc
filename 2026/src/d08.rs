use std::fmt::Display;

use crate::Solution;

pub struct Day08;

impl Solution for Day08 {
    fn solve_p1(&self, input: &str) -> impl Display {
        let mut lines = input.lines().map(|l| l.split_once(": ").unwrap().1);
        let seed = lines.next().unwrap().as_bytes();
        let start: usize = lines.next().unwrap().parse().unwrap();
        let length: usize = lines.next().unwrap().parse().unwrap();

        (start - 1..start + length - 1)
            .map(|i| char_at(seed, i) as char)
            .collect::<String>()
    }

    fn solve_p2(&self, input: &str) -> impl Display {
        let mut lines = input.lines().map(|l| l.split_once(": ").unwrap().1);
        let seed = lines.next().unwrap().as_bytes();
        let start: usize = lines.next().unwrap().parse().unwrap();
        let start = start + 100_000_000_000_000;
        let length: usize = lines.next().unwrap().parse().unwrap();

        // s = seed len, i = index, p = i - s
        // chunk n = rev(seed[n-1..2n-1])          len n
        // n(n-1)/2 <= p < n(n+1)/2                p in chunk n
        // n^2 - n - 2p <= 0
        // n = floor((1 + sqrt(1 + 8p)) / 2)       ~ sqrt(2p)
        // j = p - n(n-1)/2                        offset in chunk
        // i -> 2n - 2 - j                         reversed, i shrink

        (start - 1..start + length - 1)
            .map(|i| char_at(seed, i) as char)
            .collect::<String>()
    }
}

fn char_at(seed: &[u8], i: usize) -> u8 {
    if i < seed.len() {
        return seed[i];
    }
    let p = (i - seed.len()) as u64;
    let n = (1 + (1 + 8 * p).isqrt()) / 2;
    let j = p - n * (n - 1) / 2;
    char_at(seed, (2 * n - 2 - j) as usize)
}
