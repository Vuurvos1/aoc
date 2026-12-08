use std::fmt::Display;

use crate::Solution;

pub struct Day08;

impl Solution for Day08 {
    fn solve_p1(&self, input: &str) -> impl Display {
        let mut lines = input.lines().map(|l| l.split_once(": ").unwrap().1);
        let mut seed: String = lines.next().unwrap().to_string();
        let start: usize = lines.next().unwrap().parse().unwrap();
        let length: usize = lines.next().unwrap().parse().unwrap();

        let mut n = 1;
        while seed.len() < length + start {
            let x = &seed[n - 1..n + n - 1];
            let reversed: String = x.chars().rev().collect();

            seed += reversed.as_str();

            n += 1;
        }

        seed[start - 1..start + length - 1].to_string()
    }

    fn solve_p2(&self, input: &str) -> impl Display {
        let mut lines = input.lines().map(|l| l.split_once(": ").unwrap().1);
        let mut seed: String = lines.next().unwrap().to_string();
        let start: usize = lines.next().unwrap().parse().unwrap();
        let start = start + 100000000000000;
        let length: usize = lines.next().unwrap().parse().unwrap();

        let mut n = 1;
        while seed.len() < length + start {
            let x = &seed[n - 1..n + n - 1];
            let reversed: String = x.chars().rev().collect();

            seed += reversed.as_str();

            n += 1;
        }

        // seed[n-1..2n-1]
        // s + n(n-1)/2
        // sqrt(2p)

        seed[start - 1..start + length - 1].to_string()
    }
}
