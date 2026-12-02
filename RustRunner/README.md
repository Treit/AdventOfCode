# Rust Advent of Code runner

This runner sits beside `MultiYearRunner`. It shares the C# input format and supports multiple years, implementation variants, interactive selection, timings, Criterion benchmarks, and optional DHAT allocation profiles. It does not change the C# runner.

Rust 1.93 or later and the platform's native build tools are required. On Windows, install the Visual Studio C++ build tools if the Rust toolchain does not already have a linker. Cargo uses your existing registry configuration. `Cargo.lock` pins the resolved dependencies.

## Run a puzzle

Run these commands from this directory:

```powershell
cargo run --release
cargo run --release -- --list
cargo run --release -- --year 2026 --day 1 --original
cargo run --release -- -y 2015 -d 1 -f
```

With no selectors, a terminal prompts for a year and one or more days. A default build also asks whether to benchmark. Press Space to select days and Enter to continue. Without a terminal, pass explicit selectors.

`--year 2015` selects every registered implementation for that year. `--day 1,2` selects multiple days. `--all` selects all matching years and days. Missing requested days and variants produce an error instead of silently running a partial selection.

Use `--original` (`-o`), `--fastest` (`-f`), or `--cleaned-up` to select one variant. Without a variant flag, the runner executes every matching implementation. Variant names are labels, not a guarantee of relative speed. `--silent` (`-s`) suppresses the successful result table, but still reports errors. Solvers must not print if they need to support silent execution.

The included 2015 day 1 implementations demonstrate the complete workflow. The 2026 day 1 module is a starting point for your solution.

Ordinary runs time the complete solver, including parsing and answer creation, but exclude input loading. Solves under 500 ms run a second time and report the second timing, as the C# runner does. Use `--release` for useful measurements.

Results use a terminal-width table with horizontal rules, red answers, blue solve times, and a total row. Times use rounded microseconds with thousands separators. Long answers wrap to fit. Redirected output contains no color codes. Set `NO_COLOR` to disable colors in a terminal.

## Inputs and authentication

The default cache is `..\MultiYearRunner\Inputs`, resolved from this project's location rather than the shell's working directory. Files use the C# naming convention:

```text
MultiYearRunner
  Inputs
    2026
      day01.input.txt
```

Existing cached files require no cookie or network access. Missing files download automatically after the puzzle releases at 05:00 UTC in December. Successful downloads are written atomically. HTTP failures, login pages, and empty responses are not cached. Input bytes and line endings are preserved.

Copy the **value** of the `session` cookie from `adventofcode.com`, then set the environment variable in your PowerShell session:

```powershell
$env:sessionId = Get-Clipboard
cargo run --release -- -y 2026 -d 1 -o
Remove-Item Env:\sessionId
```

Keep the cookie private. Do not put it in source, arguments, or a committed configuration file. This runner reads `sessionId` from the environment, not the C# `appsettings.json`.

The C# runner uses a cache relative to its working directory. Run C# from `MultiYearRunner` to share this default cache. If Visual Studio uses `MultiYearRunner\AdventOfCode.Runner\Inputs`, point Rust there instead. The Rust runner does not move or merge existing input directories.

```powershell
cargo run --release -- -y 2015 -d 1 --input-dir 'C:\path\to\Inputs'
$env:AOC_INPUT_DIR = 'C:\path\to\Inputs'
cargo run --release -- -y 2015 -d 1 --offline
```

`--input-dir` overrides `AOC_INPUT_DIR`. `--offline` rejects missing inputs without making a request. The input directory must contain year subdirectories.

## Add a day or variant

From this directory, create and register the next day for the current year:

```powershell
.\new-day.ps1
```

The script selects the day after the highest existing `dayNN.rs` file, or day 1 for a new year. You can also choose the day and year explicitly:

```powershell
.\new-day.ps1 -Year 2026 -Day 2
cargo run --release -- -y 2026 -d 2 -o
```

The script creates `src\puzzles\y2026\day02.rs`, declares the day in `y2026\mod.rs`, and registers its Original implementation in `src\puzzles\mod.rs`. For a new year, it also creates the year directory and declares the year module. Existing puzzle files are never overwritten. Use `-WhatIf` to preview without writing. The script works independently of the shell's working directory.

The starter has an `original` function that calls private `part1` and `part2` functions. Each part returns `String` and starts with a `todo!()` placeholder that panics until you implement it. Input downloads remain part of the runner, so scaffolding does not need a cookie and can run before a puzzle releases.

Rust does not discover source files by filename alone. `pub mod day02;` includes that day's file in its year module. `pub mod y2026;` includes the year module in the puzzle library. The registry associates a solver function with its year, day, and variant for listing, execution, interactive selection, and benchmarking. The script updates all three connections.

Solvers borrow the input and return both answers:

```rust
use anyhow::Result;

use crate::Answers;
use crate::input::PuzzleInput;

pub fn original(input: &PuzzleInput) -> Result<Answers> {
    let part_one = part1(input);
    let part_two = part2(input);

    Ok(Answers::new(part_one, part_two))
}

fn part1(_input: &PuzzleInput) -> String {
    todo!("Implement part 1")
}

fn part2(_input: &PuzzleInput) -> String {
    todo!("Implement part 2")
}
```

This example shows the interface, not a puzzle solution. `input.text()?`, `input.bytes()`, and `input.lines()?` borrow the same input buffer. Text and line access require UTF-8. Input is not trimmed automatically.

For another implementation of an existing day, add a function to the day's file and register it in `src\puzzles\mod.rs` with another variant:

```rust
Puzzle {
    year: 2026,
    day: 2,
    variant: Variant::Fastest,
    solve: y2026::day02::fastest,
},
```

Keep each year/day/variant combination unique. Available variants are `Original`, `Fastest`, and `CleanedUp`.

There is no daily configuration to advance. Run the bootstrap command, implement the generated solver, then select the new day with `--day` or the interactive menu.

## Benchmarks

```powershell
cargo run --release -- -y 2015 -d 1 --benchmark
cargo run --release -- -y 2015 -d 1 -f --benchmark --quick --offline
```

Criterion repeatedly measures the complete solver with input loading outside the measurement. Results and previous-run comparisons are stored in `target\criterion` under this project. Use the same selectors and inputs for comparisons. `--quick` is a short smoke check, not a reliable performance conclusion. Benchmark output is incompatible with `--silent`.

## Allocation profiles

```powershell
cargo run --release --features heap-profile -- -y 2015 -d 1 -f --profile-heap
```

Select exactly one implementation. DHAT records allocations during one solve, excluding input loading and result rendering. The summary appears in the terminal, and the profile is written to this project's `target\dhat-heap.json`. Open it in the [DHAT viewer](https://nnethercote.github.io/dh_view/dh_view.html).

Profiling changes timing. Use the default build without `heap-profile` for benchmarks. Heap profiles report allocations, not stack memory or total process memory. The runner does not support benchmarks in a build compiled with `heap-profile`.

## Checks

```powershell
cargo fmt --check
cargo test
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
```

Tests use temporary cached inputs and a local HTTP server. They do not download your personal inputs or require your session cookie.
