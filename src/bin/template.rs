use aoc26::aoc::{Day, PuzzleSource};
use std::fmt::Display;

pub struct Day99;

impl Day<99> for Day99 {
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        ""
    }
    fn part2(&self, source: &PuzzleSource) -> impl Display {
        ""
    }

    fn dummy_data(&self) -> &str {
        ""
    }
}

fn main() {
    Day99.evaluate_averaged(false, 2048);
    // Day99.evaluate();
    Day99.evaluate_with_dummy();
}
