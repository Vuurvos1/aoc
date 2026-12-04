use crate::Solution;
use std::fmt::Display;

pub struct Day04;

impl Solution for Day04 {
    fn solve_p1(&self, input: &str) -> impl Display {
        input
            .lines()
            .map(|line| process_barcode(line.bytes()))
            .sum::<u32>()
    }

    fn solve_p2(&self, input: &str) -> impl Display {
        process_barcode(input.bytes().filter(|&b| b != b'\n'))
    }
}

fn process_barcode(barcode: impl Iterator<Item = u8> + Clone) -> u32 {
    let len = barcode.clone().count();
    'sizes: for size in 1..=len {
        let mut block: Vec<u8> = barcode.clone().take(size).collect();

        // for how many times the block fits in barcode
        for (idx, c) in barcode.clone().enumerate().skip(size) {
            let k = idx % size;

            if c == b'?' {
                continue;
            }
            if block[k] == b'?' {
                block[k] = c; // claim the free slot
            } else if block[k] != c {
                continue 'sizes;
            }
        }

        return size as u32;
    }

    0
}
