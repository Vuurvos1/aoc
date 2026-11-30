#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { spawn, spawnSync } from "node:child_process";
import { parseArgs } from "node:util";

const ROOT = path.resolve(import.meta.dirname, "../..");
const USER_AGENT = "github.com/Vuurvos1/adventOfCode";
const REQUEST_DELAY_MS = 1000;
const ALL_DAYS_TIMEOUT_S = 60;
const WATCH_DEBOUNCE_MS = 100;
const TEMPLATES = path.join(import.meta.dirname, "templates");
const DAYS_START = "// aoc:days:start";
const DAYS_END = "// aoc:days:end";

const HELP = `Usage: aoc <command> <year> [day] [options]

Commands:
  fetch <year> [day]   Download inputs to <year>/input/dNN.txt (all days if no day given)
  run <year> [day]     Run solutions, fetching missing inputs first (all days if no day given)
  new <year> <day>     Create a day from a template (a new year becomes a Rust crate) and fetch its input
  bench <year> [day]   Benchmark Rust days (2024 onwards) with criterion

Options:
  --force              fetch: download again even if the input already exists
  --part <1|2>         run, bench: only run one part
  --timeout <seconds>  run: stop a part after this long (default: none, ${ALL_DAYS_TIMEOUT_S}s when running all days)
  --copy               run: let JS solutions copy their answer to the clipboard
  --watch              run: re-run the day whenever its source (or packages/lib) changes
  -h, --help           Show this help

The session cookie is read from SESSION or AOC_SESSION, in the environment or the root .env file.`;

/**
 * @typedef {object} Options
 * @property {boolean} force
 * @property {1 | 2 | undefined} part
 * @property {number | undefined} timeout seconds
 * @property {boolean} copy
 */

/**
 * @typedef {object} PartResult
 * @property {number} day
 * @property {1 | 2} part
 * @property {number} ms
 * @property {"ok" | "error" | "timeout" | "skipped"} status
 * @property {string} [answer]
 * @property {string} [reason] why a part was skipped
 */

class CliError extends Error {}

let lastRequest = 0;

try {
    await main();
} catch (error) {
    if (!(error instanceof CliError)) throw error;
    fail(error.message);
}

async function main() {
    let parsed;
    try {
        parsed = parseArgs({
            allowPositionals: true,
            allowNegative: true,
            options: {
                force: { type: "boolean", default: false },
                part: { type: "string" },
                timeout: { type: "string" },
                copy: { type: "boolean", default: false },
                watch: { type: "boolean", default: false },
                help: { type: "boolean", short: "h" },
            },
        });
    } catch (error) {
        fail(/** @type {Error} */ (error).message);
    }

    const { values, positionals } = parsed;
    const [command, yearArg, dayArg] = positionals;

    if (values.help || !command) {
        console.info(HELP);
        return;
    }

    if (!yearArg) fail(`Missing year, e.g. aoc ${command} 2024 6`);
    const year = parseYear(yearArg);
    const day = dayArg === undefined ? undefined : parseDay(year, dayArg);

    if (values.watch) {
        if (command !== "run") fail("--watch only works with run");
        if (day === undefined) fail(`--watch needs a day, e.g. aoc run ${year} 1 --watch`);
    }

    /** @type {Options} */
    const options = {
        force: values.force,
        part: values.part === undefined ? undefined : parsePart(values.part),
        timeout: values.timeout === undefined ? undefined : parseTimeout(values.timeout),
        copy: values.copy,
    };

    loadEnv();

    switch (command) {
        case "fetch":
            await fetchCommand(year, day, options);
            break;
        case "run":
            if (values.watch && day !== undefined) watchCommand(year, day);
            else await runCommand(year, day, options);
            break;
        case "bench":
            await benchCommand(year, day, options);
            break;
        case "new":
            if (day === undefined) fail(`Missing day, e.g. aoc new ${year} 1`);
            await newCommand(year, day);
            break;
        default:
            fail(`Unknown command "${command}"\n\n${HELP}`);
    }
}

// --- fetch ---

/**
 * @param {number} year
 * @param {number | undefined} day
 * @param {Options} options
 */
async function fetchCommand(year, day, options) {
    if (day !== undefined) {
        await fetchInput(year, day, options.force);
        return;
    }

    for (let d = 1; d <= dayCount(year); d++) {
        if (!isUnlocked(year, d)) {
            console.info(`Day ${d} of ${year} isn't unlocked yet, stopping`);
            break;
        }
        await fetchInput(year, d, options.force);
    }
}

/**
 * Download the input for a day to <year>/input/dNN.txt
 * @param {number} year
 * @param {number} day
 * @param {boolean} [force]
 * @returns {Promise<string>} path to the input file
 */
async function fetchInput(year, day, force = false) {
    const filepath = inputPath(year, day);
    const display = path.relative(ROOT, filepath);

    if (!force && fs.existsSync(filepath)) {
        console.info(`${display} already exists, skipping`);
        return filepath;
    }

    if (!isUnlocked(year, day)) {
        throw new CliError(`Day ${day} of ${year} isn't unlocked yet`);
    }

    const session = process.env.SESSION || process.env.AOC_SESSION;
    if (!session) {
        throw new CliError("No session cookie found, set SESSION in the root .env file");
    }

    // Space out requests to go easy on the AoC servers
    const wait = lastRequest + REQUEST_DELAY_MS - Date.now();
    if (wait > 0) await new Promise((resolve) => setTimeout(resolve, wait));
    lastRequest = Date.now();

    const res = await fetch(`https://adventofcode.com/${year}/day/${day}/input`, {
        headers: { Cookie: `session=${session}`, "User-Agent": USER_AGENT },
    });

    if (!res.ok) {
        const hint = res.status === 400 ? " (is the session cookie still valid?)" : "";
        throw new CliError(`Fetching ${year} day ${day} failed: HTTP ${res.status}${hint}`);
    }

    fs.mkdirSync(path.dirname(filepath), { recursive: true });
    fs.writeFileSync(filepath, await res.text());
    console.info(`Saved ${display}`);

    return filepath;
}

// --- run ---

/**
 * @param {number} year
 * @param {number | undefined} day
 * @param {Options} options
 */
async function runCommand(year, day, options) {
    const yearDir = path.join(ROOT, String(year));
    if (!fs.existsSync(yearDir)) fail(`No solutions for ${year}`);

    if (fs.existsSync(path.join(yearDir, "Cargo.toml"))) {
        await runCrateYear(year, day, options);
        return;
    }

    const days = solvedDays(year);
    if (days.length === 0) fail(`No solutions found in ${year}/`);
    if (day !== undefined && !days.includes(day)) fail(`No solution for ${year} day ${day}`);

    const runAll = day === undefined;
    const runOptions = {
        ...options,
        timeout: options.timeout ?? (runAll ? ALL_DAYS_TIMEOUT_S : undefined),
    };

    /** @type {PartResult[]} */
    const results = [];
    for (const d of runAll ? days : [day ?? 0]) {
        try {
            await ensureInput(year, d);
        } catch (error) {
            if (!runAll || !(error instanceof CliError)) throw error;
            console.error(`Day ${d}: ${error.message}, skipping`);
            continue;
        }

        if (runAll) console.info(`--- Day ${d} ---`);
        const dayResults = isDayCrateYear(year)
            ? runDayCrate(year, d, runOptions, runAll)
            : runJsDay(year, d, runOptions, runAll);
        results.push(...dayResults);
    }

    if (runAll) printSummary(year, results);
    if (results.some((r) => r.status === "error" || r.status === "timeout")) process.exitCode = 1;
}

/**
 * 2024+ style: one crate per year with a `main` runner that times each day itself
 * @param {number} year
 * @param {number | undefined} day
 * @param {Options} options
 */
async function runCrateYear(year, day, options) {
    if (options.part !== undefined) fail(`--part isn't supported for ${year}, its runner always runs both parts`);

    const yearDir = path.join(ROOT, String(year));
    const days = crateDays(yearDir);
    if (day !== undefined && !days.includes(day)) fail(`No solution for ${year} day ${day}`);

    await ensureInputs(year, day === undefined ? days : [day], day !== undefined);

    const args = ["run", "--release", "-q", "-p", crateName(yearDir), "--bin", "main"];
    if (day !== undefined) args.push("--", String(day));

    const { status } = spawnSync("cargo", args, { cwd: ROOT, stdio: "inherit" });
    if (status !== 0) process.exitCode = status ?? 1;
}

// --- bench ---

/**
 * Benchmark a Rust year's days with criterion, through its benches/aoc_bench.rs
 * @param {number} year
 * @param {number | undefined} day
 * @param {Options} options
 */
async function benchCommand(year, day, options) {
    const yearDir = path.join(ROOT, String(year));
    if (!fs.existsSync(path.join(yearDir, "Cargo.toml"))) {
        fail(`aoc bench only supports Rust years (2024 onwards), use aoc run for ${year}'s timings`);
    }
    if (day === undefined && options.part !== undefined) fail("--part needs a day for aoc bench");

    const benchPath = path.join(yearDir, "benches", "aoc_bench.rs");
    const benchDisplay = path.relative(ROOT, benchPath);
    if (!fs.existsSync(benchPath)) fail(`${year} has no ${benchDisplay}`);

    const solved = crateDays(yearDir);
    const benched = benchDays(benchPath, solved);

    if (day !== undefined) {
        if (!solved.includes(day)) fail(`No solution for ${year} day ${day}`);
        if (!benched.includes(day)) fail(`Day ${day} isn't in ${benchDisplay}, add it there to benchmark it`);
    } else {
        const missing = solved.filter((d) => !benched.includes(d));
        if (missing.length > 0) {
            console.info(`Not in ${benchDisplay}, so not benchmarked: day ${missing.join(", ")}\n`);
        }
    }

    // The bench reads every day's input up front, even when filtering to one day
    await ensureInputs(year, benched, day !== undefined);

    const args = ["bench", "-q", "-p", crateName(yearDir), "--bench", "aoc_bench"];
    if (day !== undefined) {
        args.push("--", options.part === undefined ? `d${pad(day)}/` : `d${pad(day)}/Part ${options.part}`);
    }

    const { status } = spawnSync("cargo", args, { cwd: ROOT, stdio: "inherit" });
    if (status !== 0) process.exitCode = status ?? 1;
}

/**
 * Days a bench file benchmarks: every solved day when it uses for_each_day!,
 * otherwise each uncommented `run_bench(c, N, ...)` line
 * @param {string} benchPath
 * @param {number[]} solved
 */
function benchDays(benchPath, solved) {
    const source = fs.readFileSync(benchPath, "utf8");
    if (source.includes("for_each_day!")) return solved;

    return [...source.matchAll(/^\s*run_bench\(\s*c\s*,\s*(\d+)\s*,/gm)].map((match) => Number(match[1]));
}

/**
 * 2015-2023 style: <year>/DD/a.js and b.js
 * @param {number} year
 * @param {number} day
 * @param {Options} options
 * @param {boolean} quiet capture output and only keep the last line as the answer
 * @returns {PartResult[]}
 */
function runJsDay(year, day, options, quiet) {
    if (!fs.existsSync(path.join(ROOT, "node_modules", "lib"))) {
        fail("JS dependencies aren't installed, run `pnpm install` first");
    }

    const dayDir = path.join(ROOT, String(year), pad(day));
    /** @type {PartResult[]} */
    const results = [];

    for (const part of selectedParts(options)) {
        const file = path.join(dayDir, part === 1 ? "a.js" : "b.js");
        if (!fs.existsSync(file)) continue;

        const reason = unrunnableReason(file);
        if (reason) {
            console.info(`${quiet ? "  " : ""}Part ${part}: skipped (${reason})`);
            results.push({ day, part, ms: 0, status: "skipped", reason });
            continue;
        }

        // Scripts either read `./<year>/...` from the repo root or `input.txt` from their own folder
        const refs = fileRefs(file);
        const cwd = refs.some((ref) => ref.path.replace(/^\.\//, "").startsWith(`${year}/`)) ? ROOT : dayDir;
        for (const ref of refs.filter(isInputRef)) linkInput(path.resolve(cwd, ref.path), inputPath(year, day));

        const nodeArgs = options.copy ? [] : ["--import", path.join(import.meta.dirname, "no-clipboard.js")];
        results.push(runPart(day, part, "node", [...nodeArgs, file], cwd, options, quiet));
    }

    return results;
}

/**
 * 2016/2017 style: <year>/dDD is a crate with p1 and p2 binaries
 * @param {number} year
 * @param {number} day
 * @param {Options} options
 * @param {boolean} quiet
 * @returns {PartResult[]}
 */
function runDayCrate(year, day, options, quiet) {
    const crateDir = path.join(ROOT, String(year), `d${pad(day)}`);
    const binDir = path.join(crateDir, "src", "bin");
    const parts = selectedParts(options).filter((part) => fs.existsSync(path.join(binDir, `p${part}.rs`)));

    // include_str! paths are relative to the source file, read_to_string paths to the crate folder we run from
    for (const part of parts) {
        const file = path.join(binDir, `p${part}.rs`);
        for (const ref of fileRefs(file).filter(isInputRef)) {
            const base = ref.kind === "include_str!" ? binDir : crateDir;
            linkInput(path.resolve(base, ref.path), inputPath(year, day));
        }
    }

    // Build first so compile time isn't counted. Both binaries are called p1/p2 in every crate,
    // so target/release/pN belongs to whichever crate was built last, which is this one.
    const build = spawnSync("cargo", ["build", "--release", "-q", "-p", crateName(crateDir)], {
        cwd: ROOT,
        stdio: ["ignore", "inherit", "inherit"],
    });
    if (build.status !== 0) {
        return parts.map((part) => ({ day, part, ms: 0, status: /** @type {const} */ ("error") }));
    }

    return parts.map((part) =>
        runPart(day, part, path.join(ROOT, "target", "release", `p${part}`), [], crateDir, options, quiet)
    );
}

/**
 * Run one part and time it
 * @param {number} day
 * @param {1 | 2} part
 * @param {string} command
 * @param {string[]} args
 * @param {string} cwd
 * @param {Options} options
 * @param {boolean} quiet
 * @returns {PartResult}
 */
function runPart(day, part, command, args, cwd, options, quiet) {
    const start = performance.now();
    const result = spawnSync(command, args, {
        cwd,
        stdio: quiet ? ["ignore", "pipe", "pipe"] : "inherit",
        encoding: "utf8",
        maxBuffer: Infinity,
        timeout: options.timeout === undefined ? undefined : options.timeout * 1000,
    });
    const ms = performance.now() - start;

    /** @type {PartResult["status"]} */
    let status = "ok";
    if (result.error && /** @type {NodeJS.ErrnoException} */ (result.error).code === "ETIMEDOUT") {
        status = "timeout";
    } else if (result.status !== 0) {
        status = "error";
    }

    if (quiet) {
        const answer = lastLine(result.stdout);
        const error = status === "error" ? errorLine(result.stderr) : undefined;
        console.info(`  Part ${part}: ${formatStatus(status, ms)}${answer ? `  ${answer}` : ""}`);
        if (error) console.info(`    ${error}`);
        return { day, part, ms, status, answer };
    }

    console.info(`Part ${part}: ${formatStatus(status, ms)}`);
    return { day, part, ms, status };
}

/**
 * @param {number} year
 * @param {PartResult[]} results
 */
function printSummary(year, results) {
    const ok = results.filter((r) => r.status === "ok");
    const total = ok.reduce((sum, r) => sum + r.ms, 0);
    const slowest = [...ok].sort((a, b) => b.ms - a.ms).slice(0, 3);
    const failed = results.filter((r) => r.status === "error" || r.status === "timeout");
    const skipped = results.filter((r) => r.status === "skipped");

    console.info(`\n=== ${year}: ${ok.length} parts in ${formatMs(total)} ===`);
    if (slowest.length > 0) {
        console.info(`Slowest: ${slowest.map((r) => `day ${r.day} part ${r.part} (${formatMs(r.ms)})`).join(", ")}`);
    }
    if (failed.length > 0) {
        console.info(`Failed: ${failed.map((r) => `day ${r.day} part ${r.part} (${r.status})`).join(", ")}`);
    }
    if (skipped.length > 0) {
        console.info(`Skipped: ${skipped.map((r) => `day ${r.day} part ${r.part} (${r.reason})`).join(", ")}`);
    }
}

// --- new ---

/**
 * Create a day from a template: JS years get a.js/b.js, Rust years (and new years) get src/dNN.rs
 * @param {number} year
 * @param {number} day
 */
async function newCommand(year, day) {
    const yearDir = path.join(ROOT, String(year));
    const vars = { year: String(year), day: String(day), dd: pad(day) };
    /** @type {string[]} */
    const created = [];

    if (!fs.existsSync(yearDir)) {
        created.push(...createRustYear(year, vars));
    }

    if (fs.existsSync(path.join(yearDir, "Cargo.toml"))) {
        created.push(createRustDay(year, day, vars));
    } else if (isDayCrateYear(year)) {
        fail(`aoc new doesn't support ${year}'s one-crate-per-day layout`);
    } else {
        for (const file of ["a.js", "b.js"]) {
            const target = path.join(yearDir, pad(day), file);
            if (fs.existsSync(target)) {
                console.info(`${path.relative(ROOT, target)} already exists, skipping`);
                continue;
            }
            writeTemplate("js/part.js", target, vars);
            created.push(target);
        }
    }

    for (const file of created) console.info(`Created ${path.relative(ROOT, file)}`);

    try {
        await fetchInput(year, day);
    } catch (error) {
        if (!(error instanceof CliError)) throw error;
        console.info(`Input not fetched: ${error.message}. \`aoc run\` fetches it later.`);
    }

    console.info(`\nNext: pnpm aoc run ${year} ${day} --watch`);
}

/**
 * Set up a new year as a Rust crate and add it to the Cargo workspace
 * @param {number} year
 * @param {Record<string, string>} vars
 * @returns {string[]} created files
 */
function createRustYear(year, vars) {
    const yearDir = path.join(ROOT, String(year));
    const files = ["Cargo.toml", "src/lib.rs", "src/utils.rs", "src/bin/main.rs", "benches/aoc_bench.rs"];
    for (const file of files) writeTemplate(`rust-year/${file}`, path.join(yearDir, file), vars);

    const manifestPath = path.join(ROOT, "Cargo.toml");
    const manifest = fs.readFileSync(manifestPath, "utf8");
    const members = manifest.match(/members\s*=\s*\[([\s\S]*?)\]/);
    if (!members) fail("Couldn't find the members list in the root Cargo.toml");

    const entries = members[1].trimEnd();
    const updated = `${entries}${entries.endsWith(",") ? "" : ","}\n  "${year}"\n`;
    fs.writeFileSync(manifestPath, manifest.replace(members[1], updated));
    console.info(`Added ${year} to the Cargo workspace`);

    return files.map((file) => path.join(yearDir, file));
}

/**
 * Add src/dNN.rs to a Rust year and regenerate the list of days in lib.rs
 * @param {number} year
 * @param {number} day
 * @param {Record<string, string>} vars
 * @returns {string} created file
 */
function createRustDay(year, day, vars) {
    const srcDir = path.join(ROOT, String(year), "src");
    const libPath = path.join(srcDir, "lib.rs");
    const lib = fs.readFileSync(libPath, "utf8");

    if (!lib.includes(DAYS_START) || !lib.includes(DAYS_END)) {
        fail(`${year} was set up before aoc new, add days to it by hand`);
    }

    const target = path.join(srcDir, `d${pad(day)}.rs`);
    if (fs.existsSync(target)) fail(`${path.relative(ROOT, target)} already exists`);
    writeTemplate("rust-year/src/day.rs", target, vars);

    const days = fs
        .readdirSync(srcDir)
        .map((file) => file.match(/^d(\d{2})\.rs$/)?.[1])
        .filter((d) => d !== undefined)
        .sort();

    const generated = [
        DAYS_START,
        ...days.map((dd) => `pub mod d${dd};`),
        "",
        "/// Calls `$m!(day, solution)` for every solved day",
        "#[macro_export]",
        "macro_rules! for_each_day {",
        "    ($m:ident) => {",
        ...days.map((dd) => `        $m!(${Number(dd)}, $crate::d${dd}::Day${dd});`),
        "    };",
        "}",
        DAYS_END,
    ].join("\n");

    const start = lib.indexOf(DAYS_START);
    const end = lib.indexOf(DAYS_END) + DAYS_END.length;
    fs.writeFileSync(libPath, lib.slice(0, start) + generated + lib.slice(end));

    return target;
}

/**
 * Copy a template, filling in {{year}}, {{day}} and {{dd}}
 * @param {string} template path inside templates/
 * @param {string} target
 * @param {Record<string, string>} vars
 */
function writeTemplate(template, target, vars) {
    const content = fs
        .readFileSync(path.join(TEMPLATES, template), "utf8")
        .replace(/\{\{(\w+)\}\}/g, (match, name) => vars[name] ?? match);

    fs.mkdirSync(path.dirname(target), { recursive: true });
    fs.writeFileSync(target, content);
}

// --- watch ---

/**
 * Re-run a day in a child process whenever its source changes, killing a run that's still going
 * @param {number} year
 * @param {number} day
 */
function watchCommand(year, day) {
    const dirs = watchDirs(year, day).filter((dir) => fs.existsSync(dir));
    if (dirs.length === 0) fail(`Nothing to watch for ${year} day ${day}`);

    const args = [import.meta.filename, ...process.argv.slice(2).filter((arg) => arg !== "--watch")];
    const watching = dirs.map((dir) => path.relative(ROOT, dir)).join(", ");

    /** @type {import("node:child_process").ChildProcess | undefined} */
    let child;
    /** @type {NodeJS.Timeout | undefined} */
    let timer;

    // The child runs in its own process group, so killing the group also stops the solution it spawned
    const stop = () => {
        if (child?.pid === undefined || child.exitCode !== null || child.signalCode !== null) return;
        try {
            process.kill(-child.pid, "SIGTERM");
        } catch {
            // already gone
        }
    };

    const start = () => {
        stop();
        console.clear();
        console.info(`Watching ${watching} (ctrl+c to stop)\n`);

        const current = spawn(process.execPath, args, { cwd: ROOT, stdio: "inherit", detached: true });
        current.on("exit", (_code, signal) => {
            if (signal === null) console.info("\nWaiting for changes...");
        });
        child = current;
    };

    for (const dir of dirs) {
        fs.watch(dir, { recursive: true }, (_event, filename) => {
            if (filename && isIgnoredChange(filename)) return;
            clearTimeout(timer);
            timer = setTimeout(start, WATCH_DEBOUNCE_MS);
        });
    }

    process.on("SIGINT", () => {
        stop();
        process.exit(130);
    });

    start();
}

/**
 * Folders whose changes should re-run a day
 * @param {number} year
 * @param {number} day
 */
function watchDirs(year, day) {
    const yearDir = path.join(ROOT, String(year));
    if (fs.existsSync(path.join(yearDir, "Cargo.toml"))) return [path.join(yearDir, "src")];
    if (isDayCrateYear(year)) return [path.join(yearDir, `d${pad(day)}`, "src")];
    return [path.join(yearDir, pad(day)), path.join(ROOT, "packages", "lib")];
}

/**
 * Input links and editor temp files shouldn't trigger a re-run
 * @param {string} filename
 */
function isIgnoredChange(filename) {
    const name = path.basename(filename);
    return name === "input.txt" || name.startsWith(".") || name.endsWith("~") || name === "4913";
}

// --- inputs ---

/**
 * Make sure the input for a day exists, fetching it if needed
 * @param {number} year
 * @param {number} day
 */
async function ensureInput(year, day) {
    const filepath = inputPath(year, day);
    if (fs.existsSync(filepath)) return filepath;
    return fetchInput(year, day);
}

/**
 * Make sure inputs exist for several days. Unless strict, days that can't be fetched are skipped with a warning.
 * @param {number} year
 * @param {number[]} days
 * @param {boolean} strict
 */
async function ensureInputs(year, days, strict) {
    for (const day of days) {
        try {
            await ensureInput(year, day);
        } catch (error) {
            if (strict || !(error instanceof CliError)) throw error;
            console.error(`Day ${day}: ${error.message}, skipping`);
        }
    }
}

/**
 * Find the file paths a solution reads, skipping commented out lines
 * @param {string} file
 * @returns {{ kind: string, path: string }[]}
 */
function fileRefs(file) {
    const source = fs
        .readFileSync(file, "utf8")
        .split("\n")
        .filter((line) => !line.trim().startsWith("//"))
        .join("\n");

    const refs = [];
    for (const match of source.matchAll(/(readFileSync|include_str!|read_to_string)\(\s*["'`]([^"'`]+)["'`]/g)) {
        refs.push({ kind: match[1], path: match[2] });
    }
    return refs;
}

/**
 * Old solutions read an input.txt that needs a link to the stored input
 * @param {{ path: string }} ref
 */
function isInputRef(ref) {
    return path.basename(ref.path) === "input.txt";
}

/**
 * Some old solutions can't run in Node: empty placeholders and snippets for the browser console
 * @param {string} file
 * @returns {string | undefined}
 */
function unrunnableReason(file) {
    const source = fs.readFileSync(file, "utf8");
    if (source.trim() === "") return "empty file";
    if (/\bdocument\s*\./.test(source)) return "browser console snippet";
    return undefined;
}

/**
 * Symlink the stored input to where a solution expects it, leaving existing files alone
 * @param {string} target
 * @param {string} source
 */
function linkInput(target, source) {
    try {
        fs.lstatSync(target);
        return;
    } catch {
        // doesn't exist yet
    }

    fs.mkdirSync(path.dirname(target), { recursive: true });
    fs.symlinkSync(path.relative(path.dirname(target), source), target);
}

// --- helpers ---

/**
 * Days with a JS solution (<year>/DD/) or a Rust crate (<year>/dDD/)
 * @param {number} year
 */
function solvedDays(year) {
    const pattern = isDayCrateYear(year) ? /^d(\d{2})$/ : /^(\d{2})$/;
    return fs
        .readdirSync(path.join(ROOT, String(year)))
        .map((entry) => entry.match(pattern)?.[1])
        .filter((d) => d !== undefined)
        .map(Number)
        .sort((a, b) => a - b);
}

/** @param {number} year */
function isDayCrateYear(year) {
    return fs
        .readdirSync(path.join(ROOT, String(year)))
        .some((entry) => /^d\d{2}$/.test(entry) && fs.existsSync(path.join(ROOT, String(year), entry, "Cargo.toml")));
}

/**
 * Days with a src/dNN.rs in a Rust year crate
 * @param {string} yearDir
 */
function crateDays(yearDir) {
    return fs
        .readdirSync(path.join(yearDir, "src"))
        .map((file) => file.match(/^d(\d{2})\.rs$/)?.[1])
        .filter((d) => d !== undefined)
        .map(Number)
        .filter((d) => d >= 1)
        .sort((a, b) => a - b);
}

/** @param {string} crateDir */
function crateName(crateDir) {
    const manifest = fs.readFileSync(path.join(crateDir, "Cargo.toml"), "utf8");
    const name = manifest.match(/^name\s*=\s*"([^"]+)"/m)?.[1];
    if (!name) fail(`No package name in ${path.relative(ROOT, crateDir)}/Cargo.toml`);
    return name;
}

/** @param {Options} options */
function selectedParts(options) {
    return options.part === undefined ? /** @type {const} */ ([1, 2]) : [options.part];
}

/**
 * @param {number} year
 * @param {number} day
 */
function inputPath(year, day) {
    return path.join(ROOT, String(year), "input", `d${pad(day)}.txt`);
}

/**
 * Puzzles unlock at midnight US Eastern (UTC-5)
 * @param {number} year
 * @param {number} day
 */
function isUnlocked(year, day) {
    return Date.now() >= Date.UTC(year, 11, day, 5);
}

/** @param {number} year */
function dayCount(year) {
    return year >= 2025 ? 12 : 25;
}

/** @param {string} value */
function parseYear(value) {
    const year = Number(value);
    const latest = new Date().getUTCFullYear();
    if (!Number.isInteger(year) || year < 2015 || year > latest) fail(`Invalid year "${value}"`);
    return year;
}

/**
 * @param {number} year
 * @param {string} value
 */
function parseDay(year, value) {
    const day = Number(value);
    if (!Number.isInteger(day) || day < 1 || day > dayCount(year)) {
        fail(`Invalid day "${value}", ${year} has days 1-${dayCount(year)}`);
    }
    return day;
}

/**
 * @param {string} value
 * @returns {1 | 2}
 */
function parsePart(value) {
    if (value !== "1" && value !== "2") fail(`Invalid part "${value}", use 1 or 2`);
    return value === "1" ? 1 : 2;
}

/** @param {string} value */
function parseTimeout(value) {
    const seconds = Number(value);
    if (!(seconds > 0)) fail(`Invalid timeout "${value}"`);
    return seconds;
}

function loadEnv() {
    try {
        process.loadEnvFile(path.join(ROOT, ".env"));
    } catch {
        // no .env file, rely on the environment
    }
}

/** @param {number} n */
function pad(n) {
    return String(n).padStart(2, "0");
}

/** @param {number} ms */
function formatMs(ms) {
    return ms < 1000 ? `${ms.toFixed(0)}ms` : `${(ms / 1000).toFixed(2)}s`;
}

/**
 * @param {PartResult["status"]} status
 * @param {number} ms
 */
function formatStatus(status, ms) {
    if (status === "timeout") return `timed out after ${formatMs(ms)}`;
    if (status === "error") return `failed after ${formatMs(ms)}`;
    return formatMs(ms);
}

/**
 * The most useful line of a crash: the error message rather than Node's version trailer
 * @param {string | undefined} text
 */
function errorLine(text) {
    const lines = (text ?? "").split("\n").map((line) => line.trim());
    return lines.find((line) => /^[\w.]*Error\b/.test(line)) ?? lastLine(text);
}

/** @param {string | undefined} text */
function lastLine(text) {
    return text?.trim().split("\n").at(-1)?.trim() || undefined;
}

/**
 * @param {string} message
 * @returns {never}
 */
function fail(message) {
    console.error(message);
    process.exit(1);
}
