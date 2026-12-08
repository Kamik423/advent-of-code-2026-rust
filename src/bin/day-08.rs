use aoc26::aoc::{Day, PuzzleSource};
use std::fmt::Display;

pub struct Day08;

pub fn seed_start_length(input: String) -> (String, usize, usize) {
    let mut lines = input.lines();
    (
        lines
            .next()
            .unwrap()
            .strip_prefix("Seed: ")
            .unwrap()
            .to_string(),
        lines
            .next()
            .unwrap()
            .strip_prefix("Password start: ")
            .unwrap()
            .parse()
            .unwrap(),
        lines
            .next()
            .unwrap()
            .strip_prefix("Password length: ")
            .unwrap()
            .parse()
            .unwrap(),
    )
}

fn char_at(seed: &String, index: usize) -> char {
    let nchars = seed.chars().count();
    if index < nchars {
        seed.chars().nth(index).unwrap()
    } else {
        let block =
            (0.5f32 * f32::sqrt(8f32 * ((index - nchars) as f32) + 9f32) - 1.5f32).ceil() as usize;
        let block_start = (block + 1) * block / 2;
        let index_within_block = index - block_start - nchars;
        let base_index = 2 * block - index_within_block;
        char_at(seed, base_index)
    }
}

fn password_range(seed: String, start: usize, length: usize) -> String {
    ((start - 1)..(start - 1 + length))
        .map(|index| char_at(&seed, index))
        .collect()
}

impl Day<8> for Day08 {
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        let (seed, start, length) = seed_start_length(source.get_full_string());
        password_range(seed, start, length)
    }
    fn part2(&self, source: &PuzzleSource) -> impl Display {
        let (seed, start, length) = seed_start_length(source.get_full_string());
        let offset = 100_000_000_000_000;
        password_range(seed, start + offset, length)
    }

    fn dummy_data(&self) -> &str {
        "Seed: abcde\nPassword start: 60\nPassword length: 8"
    }
}

fn main() {
    Day08.evaluate_averaged(false, 2048);
    // Day08.evaluate();
    // Day08.evaluate_with_dummy();
}
