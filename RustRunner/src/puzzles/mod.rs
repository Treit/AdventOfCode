pub mod y2015;
pub mod y2026;

use crate::{Puzzle, Variant};

pub static REGISTRY: &[Puzzle] = &[
    Puzzle {
        year: 2015,
        day: 1,
        variant: Variant::Original,
        solve: y2015::day01::original,
    },
    Puzzle {
        year: 2015,
        day: 1,
        variant: Variant::Fastest,
        solve: y2015::day01::fastest,
    },
    Puzzle {
        year: 2026,
        day: 1,
        variant: Variant::Original,
        solve: y2026::day01::original,
    },
];
