use std::collections::BTreeSet;
use std::io::{self, IsTerminal};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};
use clap::{ArgGroup, Parser};
use dialoguer::{Confirm, MultiSelect, Select};

use aoc_runner::input::InputProvider;
use aoc_runner::puzzles::REGISTRY;
use aoc_runner::{Selection, Variant, benchmark};

mod output;

#[cfg(feature = "heap-profile")]
#[global_allocator]
static ALLOCATOR: dhat::Alloc = dhat::Alloc;

#[derive(Parser)]
#[command(
    about = "Multi-year Advent of Code runner",
    group(ArgGroup::new("variant").args(["original", "fastest", "cleaned_up"]))
)]
struct Cli {
    #[arg(short = 'y', long, value_parser = clap::value_parser!(u16).range(2015..=9999))]
    year: Option<u16>,

    #[arg(short = 'd', long = "day", value_delimiter = ',', value_parser = clap::value_parser!(u8).range(1..=25))]
    days: Vec<u8>,

    #[arg(long, help = "Run every matching year and day")]
    all: bool,

    #[arg(short, long, help = "Select Original implementations")]
    original: bool,

    #[arg(short, long, help = "Select Fastest implementations")]
    fastest: bool,

    #[arg(long, help = "Select CleanedUp implementations")]
    cleaned_up: bool,

    #[arg(
        short,
        long,
        conflicts_with = "list",
        help = "Run Criterion benchmarks"
    )]
    benchmark: bool,

    #[arg(
        long,
        requires = "benchmark",
        help = "Use short benchmark measurements for a smoke check"
    )]
    quick: bool,

    #[arg(short, long, conflicts_with_all = ["benchmark", "list"], help = "Suppress successful run output")]
    silent: bool,

    #[arg(long, help = "List registered implementations without loading inputs")]
    list: bool,

    #[arg(
        long,
        env = "AOC_INPUT_DIR",
        help = "Override the shared MultiYearRunner/Inputs directory"
    )]
    input_dir: Option<PathBuf>,

    #[arg(long, help = "Use cached inputs only")]
    offline: bool,

    #[cfg(feature = "heap-profile")]
    #[arg(long, conflicts_with_all = ["benchmark", "list", "silent"], help = "Profile allocations for one implementation")]
    profile_heap: bool,
}

fn main() -> std::process::ExitCode {
    match run(Cli::parse()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error:#}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run(mut cli: Cli) -> Result<()> {
    let mut selection = Selection {
        year: cli.year,
        days: std::mem::take(&mut cli.days),
        variant: if cli.original {
            Some(Variant::Original)
        } else if cli.fastest {
            Some(Variant::Fastest)
        } else if cli.cleaned_up {
            Some(Variant::CleanedUp)
        } else {
            None
        },
    };

    if !cli.list && !cli.all && selection.year.is_none() && selection.days.is_empty() {
        ensure!(
            io::stdin().is_terminal() && io::stdout().is_terminal(),
            "Specify --year and --day (or --all). Interactive selection requires a terminal."
        );
        choose(&mut selection)?;
        if !cli.benchmark && !cli.silent && !cfg!(feature = "heap-profile") {
            cli.benchmark = Confirm::new()
                .with_prompt("Benchmark with Criterion?")
                .default(false)
                .interact()?;
        }
    }

    ensure!(
        selection.days.is_empty() || selection.year.is_some() || cli.all,
        "Specify --year with --day, or use --all to select across years."
    );
    let puzzles = selection.select(REGISTRY)?;
    if cli.list {
        for puzzle in puzzles {
            println!("{puzzle}");
        }
        return Ok(());
    }

    let provider = InputProvider::new(
        cli.input_dir
            .unwrap_or_else(InputProvider::default_directory),
        cli.offline,
    );
    if cli.benchmark {
        ensure!(
            !cfg!(feature = "heap-profile"),
            "Benchmark without --features heap-profile to avoid allocation instrumentation."
        );
        return benchmark::run(&puzzles, &provider, cli.quick);
    }

    #[cfg(feature = "heap-profile")]
    if cli.profile_heap {
        ensure!(
            puzzles.len() == 1,
            "Heap profiling requires exactly one implementation. Select a year, day, and variant."
        );
        let puzzle = puzzles[0];
        let input = provider.get(puzzle.year, puzzle.day)?;
        let output = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("dhat-heap.json");
        std::fs::create_dir_all(output.parent().context("Invalid heap profile path.")?)?;
        let profiler = dhat::Profiler::builder().file_name(&output).build();
        let start = Instant::now();
        let answers = (puzzle.solve)(&input).with_context(|| format!("{puzzle} failed."))?;
        let elapsed = start.elapsed();
        drop(answers);
        drop(profiler);
        println!(
            "{puzzle}: {:.3} us; heap profile: {}",
            elapsed.as_secs_f64() * 1e6,
            output.display()
        );
        return Ok(());
    }

    let mut results = Vec::new();
    for puzzle in puzzles {
        let input = provider.get(puzzle.year, puzzle.day)?;
        let start = Instant::now();
        let mut answers = (puzzle.solve)(&input).with_context(|| format!("{puzzle} failed."))?;
        let mut elapsed = start.elapsed();
        if elapsed < Duration::from_millis(500) {
            let start = Instant::now();
            answers = (puzzle.solve)(&input).with_context(|| format!("{puzzle} failed."))?;
            elapsed = start.elapsed();
        }
        results.push((puzzle, answers, elapsed));
    }

    if !cli.silent {
        output::print_results(&results);
    }
    Ok(())
}

fn choose(selection: &mut Selection) -> Result<()> {
    let matching = Selection {
        variant: selection.variant,
        ..Selection::default()
    }
    .select(REGISTRY)?;
    let years: Vec<_> = matching
        .iter()
        .map(|puzzle| puzzle.year)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .rev()
        .collect();
    let year = Select::new()
        .with_prompt("Year")
        .items(&years)
        .default(0)
        .interact()?;
    selection.year = Some(years[year]);
    let days: Vec<_> = matching
        .iter()
        .filter(|puzzle| Some(puzzle.year) == selection.year)
        .map(|puzzle| puzzle.day)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let chosen = MultiSelect::new()
        .with_prompt("Days (Space selects, Enter runs)")
        .items(&days)
        .defaults(&vec![true; days.len()])
        .interact()?;
    ensure!(!chosen.is_empty(), "No days selected.");
    selection.days = chosen.iter().map(|index| days[*index]).collect();
    Ok(())
}
