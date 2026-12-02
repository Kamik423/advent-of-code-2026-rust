use std::{fmt::Display, ops::Index};

use aoc26::aoc::{Day, PuzzleSource};
use itertools::Itertools;

pub struct Day02;

const WORLD: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
fn char_to_index(c: char) -> i128 {
    WORLD.iter().position(|&x| x == c).unwrap() as i128
}

fn at_least_loop(val: i128) -> i128 {
    if val < 1 {
        val + (WORLD.len() as i128)
    } else {
        val
    }
}

fn length_for_program(line: &str) -> i128 {
    line.chars()
        .map(char_to_index)
        .tuple_windows()
        .map(|(a, b)| b - a)
        .map(at_least_loop)
        .sum::<i128>()
        + at_least_loop(char_to_index(line.chars().next().unwrap()))
}

impl Day02 {}

impl Day<2> for Day02 {
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        length_for_program(source.get_full_string().trim())
    }

    fn part2(&self, source: &PuzzleSource) -> impl Display {
        let symbol_counts = source.get_full_string().trim().chars().counts();
        let optimal_program = WORLD
            .iter()
            .dropping(1)
            .chain(WORLD.iter().next().into_iter())
            .rev()
            .map(|x| {
                x.to_string().repeat(if symbol_counts.contains_key(x) {
                    symbol_counts[x]
                } else {
                    0
                })
            })
            .join("");
        length_for_program(&optimal_program)
    }

    fn dummy_data(&self) -> &str {
        "vvvvvv"
    }
}

fn main() {
    Day02.evaluate();
    // Day02.evaluate_with_dummy();
}
