use std::fmt::Display;

use crate::Solution;
use std::{collections::HashMap};

pub struct Day01;

impl Solution for Day01 {
    fn solve_p1(&self, input: &str) -> impl Display {
        let mut counts  = HashMap::with_capacity(2000);
        for line in input.lines() {
            let i = line.parse::<u64>().unwrap();
            *counts.entry(i).or_insert(0) += 1;
        }

        let mut sorted = counts.iter().collect::<Vec<_>>();
        sorted.sort_by(|a, b| b.1.cmp(a.1));    

        sorted[0].0 * sorted[1].0 * sorted[2].0
    }

    fn solve_p2(&self, input: &str) -> impl Display {
        let mut counts  = HashMap::with_capacity(2000);
        for line in input.lines() {
            let i = line.parse::<u64>().unwrap();
            *counts.entry(i).or_insert(0) += 1;
        }

        let mut sorted = counts.iter().collect::<Vec<_>>();
        sorted.sort_by(|a, b| b.1.cmp(a.1));    

        let len = sorted.len();
        sorted[len - 1].0 * sorted[len - 2].0 * sorted[len - 3].0
    }
}
