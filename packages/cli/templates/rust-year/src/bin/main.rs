use aoc{{year}}::{read_input, run_day};
use std::env;
use std::time::Duration;

fn main() {
    match env::args().nth(1).as_deref() {
        None | Some("all") => run_all_days(),
        Some(day) => run_single_day(day.parse().expect("Please provide a valid day number")),
    }
}

fn run_all_days() {
    println!("=== Running All Days ===");

    let mut total_time = Duration::ZERO;
    for day in 1..=25 {
        let Some(result) = read_input(day).and_then(|input| run_day(day, &input)) else {
            continue;
        };

        let day_time = result.p1_time + result.p2_time;
        println!(
            "Day {}: Total={:.2?} | P1={:.2?} | P2={:.2?}",
            day, day_time, result.p1_time, result.p2_time
        );
        total_time += day_time;
    }

    println!("=== Total time: {:.2?} ===", total_time);
}

fn run_single_day(day: u32) {
    let input = read_input(day).unwrap_or_else(|| panic!("Input file not found for day {}", day));

    println!("--- Day {} ---", day);

    let result = run_day(day, &input).expect("Day not implemented");
    println!("Part 1: {:.2?}", result.p1_time);
    println!("{}", result.p1);
    println!("Part 2: {:.2?}", result.p2_time);
    println!("{}", result.p2);
}
