use crate::Solution;

pub struct Day04;

impl Solution for Day04 {
    type Part1 = u64;
    type Part2 = u64;

    fn solve_p1(&self, input: &str) -> Self::Part1 {
        let barcodes: Vec<String> = input.lines().map(|line| line.to_string()).collect();

        let mut instructions = 0;

        for barcode in barcodes {
            // roygbv
            let mut counts  = [0u32; 6];

            for char in barcode.chars() {
                match char {
                    'r' => counts[0] += 1,
                    'o' => counts[1] += 1,
                    'y' => counts[2] += 1,
                    'g' => counts[3] += 1,
                    'b' => counts[4] += 1,
                    'v' => counts[5] += 1,
                    _ => {}
                }
            }

            let total: u32 = counts.iter().sum();
            if total < 2 {
                instructions += 1;
                continue;
            }

            // for every question mark try every character and look for the one with the least amount of instructions (least characters that can be repeated to create the barcode)
            // you can never go below the amount of different characters in the barcode, and we only need to check the characters that are already in the barcode
            // the solution can loop past the barcode lenght and can get cut off and still be valid

            // let mut min_instructions = u32::MAX;
            
            let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
            let present_colors: Vec<char> = colors.iter().filter(|&&c| counts[colors.iter().position(|&x| x == c).unwrap()] > 0).cloned().collect();

            println!("Barcode: {}, Present colors: {:?}", barcode, present_colors);

            let period = (1..=barcode.len()).find(|&p| {
                let mut block = vec![b'?'; p];
                b.iter().enumerate().all(|(i, &c)| {
                if c == b'?' {
                    return true;
                }
                let slot = &mut block[i % p];
                if *slot == b'?' {
                    *slot = c;
                }
                *slot == c
                })
            });
            

            if let Some(period) = period {
                instructions += period as u32;
            }
        });


        instructions
    }

    fn solve_p2(&self, _input: &str) -> Self::Part2 {
        0
    }
}
