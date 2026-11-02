use aoc{{year}}::{read_input, Solution};
use criterion::{criterion_group, criterion_main, Criterion};
use std::time::Duration;

fn run_bench<S: Solution>(c: &mut Criterion, day: u32, solution: S) {
    let Some(input) = read_input(day) else {
        return;
    };

    let mut group = c.benchmark_group(format!("d{:02}", day));
    group
        .warm_up_time(Duration::from_secs(3))
        .measurement_time(Duration::from_secs(10))
        .sample_size(10);
    group.bench_function("Part 1", |b| b.iter(|| solution.solve_p1(&input)));
    group.bench_function("Part 2", |b| b.iter(|| solution.solve_p2(&input)));
    group.finish();
}

fn all_benchmarks(c: &mut Criterion) {
    macro_rules! bench {
        ($day:literal, $solution:expr) => {
            run_bench(c, $day, $solution);
        };
    }
    aoc{{year}}::for_each_day!(bench);
}

criterion_group!(benches, all_benchmarks);
criterion_main!(benches);
