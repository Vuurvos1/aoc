use crate::Solution;

pub struct Day02;

impl Solution for Day02 {
    type Part1 = u64;
    type Part2 = u64;

    fn solve_p1(&self, input: &str) -> Self::Part1 {
        let waypoints: Vec<char> = "roygbv".chars().collect();

        let mut index: u64 = 0;
        for instruction in input.chars() {
            if waypoints[(index % waypoints.len() as u64) as usize] == instruction {
                index += waypoints.len() as u64;
                continue;
            }

            for _ in 0..waypoints.len() {
                if waypoints[(index % waypoints.len() as u64) as usize] == instruction {
                    break;
                }
                index += 1; 
            }
        }    

        index
    }

    fn solve_p2(&self, input: &str) -> Self::Part2 {
        enum Color {
            R,
            O,
            Y,
            G,
            B,
            V,
        }

        let mut counts  = [0; 6];

        for instruction in input.chars() {
            counts[match instruction {
                'r' => Color::R,
                'o' => Color::O,
                'y' => Color::Y,
                'g' => Color::G,
                'b' => Color::B,
                'v' => Color::V,
                _ => panic!("Invalid color"),
            } as usize] += 1;
        }

        println!("{:?}", counts);

        // r * 6 + v * 6 + 5 ...

        0
    }
}
