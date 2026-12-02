use anyhow::{Result, bail};

use crate::Answers;
use crate::input::PuzzleInput;

fn step(command: u8) -> Result<i64> {
    match command {
        b'(' => Ok(1),
        b')' => Ok(-1),
        _ => bail!("Expected '(' or ')' in the floor instructions."),
    }
}

pub fn original(input: &PuzzleInput) -> Result<Answers> {
    let instructions = input.text()?.trim_end_matches(['\r', '\n']);
    let mut floor = 0;
    for command in instructions.bytes() {
        floor += step(command)?;
    }

    let mut current = 0;
    let mut basement = None;
    for (index, command) in instructions.bytes().enumerate() {
        current += step(command)?;
        if current == -1 {
            basement = Some(index + 1);
            break;
        }
    }

    Ok(Answers::new(
        floor,
        basement.map_or_else(|| "not reached".to_owned(), |position| position.to_string()),
    ))
}

pub fn fastest(input: &PuzzleInput) -> Result<Answers> {
    let instructions = input.text()?.trim_end_matches(['\r', '\n']);
    let mut floor = 0;
    let mut basement = None;
    for (index, command) in instructions.bytes().enumerate() {
        floor += step(command)?;
        if floor == -1 && basement.is_none() {
            basement = Some(index + 1);
        }
    }

    Ok(Answers::new(
        floor,
        basement.map_or_else(|| "not reached".to_owned(), |position| position.to_string()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_report_final_floor_and_first_basement_position() {
        for solve in [original, fastest] {
            for (instructions, floor, basement) in [
                ("()())\r\n", "-1", "5"),
                (")())())", "-3", "1"),
                ("(())\n", "0", "not reached"),
            ] {
                let result = solve(&PuzzleInput::new(instructions)).unwrap();
                assert_eq!(result.part1, floor);
                assert_eq!(result.part2, basement);
            }
            assert!(solve(&PuzzleInput::new("(x)")).is_err());
        }
    }
}
