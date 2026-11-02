# AOC 2024

## Fetching Inputs

Inputs are fetched with the repo's CLI (see the root `package.json`), which saves them to `input/`:

```bash
pnpm aoc fetch 2024 1
```

## Running

```bash
# single day
cargo run --release --bin main 1

# all days
cargo run --release --bin main all
```

## Benchmarking

```bash
# all days
cargo bench

# single days
cargo bench d01

# utility benchmarks
cargo bench utilities
```

> [!NOTE]
> Note that I didn't solve all days using code, so not every day/part has a benchmark.
