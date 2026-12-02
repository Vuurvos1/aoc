use crate::Solution;

pub struct Day02;

impl Solution for Day02 {
    type Part1 = usize;
    type Part2 = usize;

    fn solve_p1(&self, input: &str) -> Self::Part1 {
        let waypoints = b"roygbv";

        let mut index: usize = 0;
        for instruction in input.bytes() {
            if waypoints[index % waypoints.len()] == instruction {
                index += waypoints.len();
                continue;
            }

            for _ in 0..waypoints.len() {
                if waypoints[index % waypoints.len()] == instruction {
                    break;
                }
                index += 1;
            }
        }

        index
    }

    fn solve_p2(&self, input: &str) -> Self::Part2 {
        let mut counts = [0; 6];

        for instruction in input.bytes() {
            counts[match instruction {
                b'r' => 0,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                _ => panic!("Invalid color"),
            } as usize] += 1;
        }

        let mut pos = 0;
        let mut total = 0;
        for c in [0, 5, 4, 3, 2, 1] {
            if counts[c] == 0 {
                continue;
            }

            total += (c + 5 - pos) % 6 + 1 // distance between colors
                + (counts[c] - 1) * 6; // full laps
            pos = c;
        }

        total
    }
}
