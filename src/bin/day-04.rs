use aoc26::aoc::{Day, PuzzleSource};
use itertools::Itertools;

use std::fmt::Display;

pub struct Day04;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn from_char(c: char) -> Option<Self> {
        match c {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            '?' => None,
            _ => panic!("Invalid color character: {}", c),
        }
    }
}

type Code = Vec<Option<Color>>;

fn parse_code(line: impl Iterator<Item = char>) -> Code {
    line.map(|c| Color::from_char(c)).collect()
}

fn minimum_length_to_match(code: &Code) -> usize {
    (1..code.len() + 1)
        .find(|length| {
            (0..*length).all(|start| {
                code.iter()
                    .skip(start)
                    .step_by(*length)
                    .flatten()
                    .unique()
                    .count()
                    <= 1
            })
        })
        .unwrap()
}

impl Day<4> for Day04 {
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        source
            .get_lines()
            .iter()
            .map(|line| parse_code(line.chars()))
            .map(|code| minimum_length_to_match(&code))
            .sum::<usize>()
    }
    fn part2(&self, source: &PuzzleSource) -> impl Display {
        minimum_length_to_match(&parse_code(
            source
                .get_full_string()
                .chars()
                .filter(|c| !c.is_whitespace()),
        ))
    }

    fn dummy_data(&self) -> &str {
        "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???"
    }
}

fn main() {
    Day04.evaluate_averaged(false, 2048);
    // Day04.evaluate();
    // Day04.evaluate_with_dummy();
}
