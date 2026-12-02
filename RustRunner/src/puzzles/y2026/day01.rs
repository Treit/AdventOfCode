use anyhow::{Result};
use itertools::Itertools;
use std::cmp::Reverse;

use crate::Answers;
use crate::input::PuzzleInput;

pub fn original(_input: &PuzzleInput) -> Result<Answers> {
    
    let part_one = part1(_input);
    let part_two = part2(_input);

    Ok(Answers { part1: part_one, part2: part_two.to_string() })
}

fn part1(_input: &PuzzleInput) -> String {

    _input
        .lines()
        .unwrap()
        .counts()
        .into_iter()
        .k_largest_by_key(3, |x| x.1)
        .take(3)
        .map(|x| x.0.parse::<i32>().unwrap())
        .product::<i32>()
        .to_string()
}

fn part2(_input: &PuzzleInput) -> String {

    _input
        .lines()
        .unwrap()
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |x| x.1)
        .take(3)
        .map(|x| x.0.parse::<i32>().unwrap())
        .product::<i32>()
        .to_string()
}