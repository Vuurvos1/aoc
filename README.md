# Advent Of Code

A place to store my [Advent of Code](https://adventofcode.com) solutions.

| Years | Language | Layout |
| --- | --- | --- |
| 2015, 2021–2023 | JavaScript | `<year>/DD/a.js` and `b.js` |
| 2016, 2017 | Rust | a crate per day in `<year>/dDD/`, with `p1` and `p2` binaries |
| 2024, 2025 | Rust | a crate per year, with a runner in `src/bin/main.rs` |

Shared JavaScript helpers live in `packages/lib` (imported as `lib`), and the CLI below lives in `packages/cli`.

## Setup

```bash
nvm use         # Node 26, from .nvmrc
pnpm install
```

Puzzle inputs are tied to your account, so the CLI downloads them with your session cookie. Copy `.env.example` to `.env` and set `SESSION` to the `session` cookie from adventofcode.com (browser dev tools → Application → Cookies).

## CLI

```bash
pnpm aoc new <year> <day>      # create a day from a template and fetch its input
pnpm aoc fetch <year> [day]    # download inputs (all unlocked days if no day is given)
pnpm aoc run <year> [day]      # run solutions (all days if no day is given)
pnpm aoc bench <year> [day]    # benchmark Rust days (2024 onwards)
```

`new` creates `a.js` and `b.js` in JavaScript years. A year that doesn't exist yet becomes a Rust crate like 2024/2025, and is added to the Cargo workspace. Each Rust day is a `src/dNN.rs` implementing `Solution`; `new` also registers it in the generated block at the bottom of `src/lib.rs`, which the runner and benchmarks read, so nothing needs editing by hand. 2024 and 2025 predate this, so days there are added by hand.

Inputs are saved to `<year>/input/dNN.txt`, which is gitignored. `run` fetches missing inputs first, and links them to wherever older solutions expect their `input.txt`.

```bash
pnpm aoc run 2023 5                # both parts of one day, with timings
pnpm aoc run 2023 5 --part 2       # one part
pnpm aoc run 2023 5 --watch        # re-run on every save
pnpm aoc run 2023                  # every day, with a summary of the slowest and failed parts
```

| Option | Applies to | Description |
| --- | --- | --- |
| `--force` | `fetch` | Download again even if the input already exists |
| `--part <1\|2>` | `run`, `bench` | Only run one part (`run` can't do this from 2024 onwards, whose runner always runs both) |
| `--timeout <seconds>` | `run` | Stop a part after this long (defaults to 60s when running all days) |
| `--copy` | `run` | Let JS solutions copy their answer to the clipboard (off by default) |
| `--watch` | `run` | Re-run the day whenever its source or `packages/lib` changes |

JavaScript timings include roughly 70ms of Node startup. The 2024 and 2025 runners time each part themselves.

## Benchmarks

Rust years from 2024 onwards have [criterion](https://github.com/bheisler/criterion.rs) benchmarks in `benches/aoc_bench.rs`, which `aoc bench` runs after fetching any missing inputs:

```bash
pnpm aoc bench 2024                # every day in the bench file
pnpm aoc bench 2024 6              # one day
pnpm aoc bench 2024 6 --part 2     # one part
```

Criterion compares each run with the previous one, so running the same day before and after a change shows the speedup. Years created by `aoc new` benchmark every day automatically. In 2024 and 2025, days are listed in the bench file by hand; 2025 only lists days 1–3, and `aoc bench` says when a day is missing.
