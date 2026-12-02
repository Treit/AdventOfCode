use std::hint::black_box;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use criterion::Criterion;

use crate::Puzzle;
use crate::input::InputProvider;

pub fn run(puzzles: &[&Puzzle], provider: &InputProvider, quick: bool) -> Result<()> {
    let inputs = puzzles
        .iter()
        .map(|puzzle| provider.get(puzzle.year, puzzle.day))
        .collect::<Result<Vec<_>>>()?;

    for (puzzle, input) in puzzles.iter().zip(&inputs) {
        (puzzle.solve)(input).with_context(|| format!("{puzzle} failed before benchmarking."))?;
    }

    let mut criterion = Criterion::default().without_plots().output_directory(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("criterion"),
    );
    if quick {
        criterion = criterion
            .warm_up_time(Duration::from_millis(100))
            .measurement_time(Duration::from_millis(200))
            .sample_size(10)
            .nresamples(10_000);
    }

    for (puzzle, input) in puzzles.iter().zip(&inputs) {
        criterion.bench_function(&puzzle.to_string(), |bencher| {
            bencher.iter(|| {
                black_box(
                    (puzzle.solve)(black_box(input)).expect("Puzzle failed during benchmarking."),
                )
            });
        });
    }

    criterion.final_summary();
    Ok(())
}
