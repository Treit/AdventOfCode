pub mod benchmark;
pub mod input;
pub mod puzzles;

use std::fmt;

use anyhow::{Result, ensure};

use input::PuzzleInput;

pub struct Answers {
    pub part1: String,
    pub part2: String,
}

impl Answers {
    pub fn new(part1: impl ToString, part2: impl ToString) -> Self {
        Self {
            part1: part1.to_string(),
            part2: part2.to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Variant {
    Original,
    Fastest,
    CleanedUp,
}

impl fmt::Display for Variant {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Original => "Original",
            Self::Fastest => "Fastest",
            Self::CleanedUp => "CleanedUp",
        })
    }
}

pub struct Puzzle {
    pub year: u16,
    pub day: u8,
    pub variant: Variant,
    pub solve: fn(&PuzzleInput) -> Result<Answers>,
}

impl fmt::Display for Puzzle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} day {:02} {}",
            self.year, self.day, self.variant
        )
    }
}

#[derive(Default)]
pub struct Selection {
    pub year: Option<u16>,
    pub days: Vec<u8>,
    pub variant: Option<Variant>,
}

impl Selection {
    pub fn select<'a>(&self, registry: &'a [Puzzle]) -> Result<Vec<&'a Puzzle>> {
        let mut selected: Vec<_> = registry
            .iter()
            .filter(|puzzle| {
                self.year.is_none_or(|year| year == puzzle.year)
                    && (self.days.is_empty() || self.days.contains(&puzzle.day))
                    && self.variant.is_none_or(|variant| variant == puzzle.variant)
            })
            .collect();
        selected.sort_by_key(|puzzle| (puzzle.year, puzzle.day, puzzle.variant));
        ensure!(!selected.is_empty(), "No matching puzzles. Use --list.");

        if !self.days.is_empty() {
            for day in &self.days {
                ensure!(
                    selected.iter().any(|puzzle| puzzle.day == *day),
                    "No matching implementation for day {day:02}. Use --list."
                );
            }
        }

        Ok(selected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_filters_variants_and_rejects_missing_requested_days() {
        let selection = Selection {
            year: Some(2015),
            days: vec![1],
            variant: Some(Variant::Fastest),
        };
        let selected = selection.select(puzzles::REGISTRY).unwrap();
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].variant, Variant::Fastest);

        let missing = Selection {
            days: vec![1, 2],
            ..selection
        };
        assert!(missing.select(puzzles::REGISTRY).is_err());

        let missing_variant = Selection {
            year: Some(2026),
            days: vec![1],
            variant: Some(Variant::Fastest),
        };
        assert!(missing_variant.select(puzzles::REGISTRY).is_err());
    }
}
