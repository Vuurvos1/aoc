use crate::Solution;
use std::{collections::HashMap};

pub struct Day01;

impl Solution for Day01 {
    type Part1 = u64;
    type Part2 = u64;

    fn solve_p1(&self, input: &str) -> Self::Part1 {
        let input = input.split("\n").map(|s| s.parse::<u64>().unwrap()).collect::<Vec<u64>>(); 
        
        let mut counts  = HashMap::new();
        for i in input.iter() {
            *counts.entry(*i).or_insert(0) += 1;
        }

        let mut sorted = counts.iter().map(|(k, v)| (k, v)).collect::<Vec<_>>();
        sorted.sort_by(|a, b| b.1.cmp(a.1));    

        sorted[0].0 * sorted[1].0 * sorted[2].0
    }

    fn solve_p2(&self, input: &str) -> Self::Part2 {
        let input = input.split("\n").map(|s| s.parse::<u64>().unwrap()).collect::<Vec<u64>>(); 
        
        let mut counts  = HashMap::new();
        for i in input.iter() {
            *counts.entry(*i).or_insert(0) += 1;
        }

        let mut sorted = counts.iter().map(|(k, v)| (k, v)).collect::<Vec<_>>();
        sorted.sort_by(|a, b| b.1.cmp(a.1));    

        let len = sorted.len();

        sorted[len - 1].0 * sorted[len - 2].0 * sorted[len - 3].0
    }
}
