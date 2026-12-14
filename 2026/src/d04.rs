use crate::Solution;
use std::fmt::Display;

pub struct Day04;

impl Solution for Day04 {
    fn solve_p1(&self, input: &str) -> impl Display {
        input
            .lines()
            .map(|line| process_barcode(line.as_bytes()))
            .sum::<u32>()
    }

    fn solve_p2(&self, input: &str) -> impl Display {
        let barcode: Vec<u8> = input.bytes().filter(|&b| b != b'\n').collect();
        process_barcode(&barcode)
    }
}

fn process_barcode(barcode: &[u8]) -> u32 {
    let mut block = Vec::with_capacity(barcode.len());
    'sizes: for size in 1..=barcode.len() {
        block.clear();
        block.extend_from_slice(&barcode[..size]);

        for (&c, k) in barcode[size..].iter().zip((0..size).cycle()) {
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
