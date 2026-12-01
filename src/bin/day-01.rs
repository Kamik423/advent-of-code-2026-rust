use std::{cmp::Reverse, fmt::Display};

use aoc26::aoc::{Day, PuzzleSource};
use itertools::Itertools;
use std::collections::HashMap;

pub struct Day01;

type N = usize;

impl Day01 {
    /// Returns a vector of `(value, count)` tuples sorted by count in descending order.
    pub fn sorted_by_count_desc(source: &PuzzleSource) -> impl DoubleEndedIterator<Item = N> {
        source
            .get_lines()
            .iter()
            .map(|line| line.parse::<N>().unwrap())
            // Count the occurrences of each value by placing them in a map
            .fold(HashMap::<N, N>::new(), |mut acc, value| {
                *acc.entry(value).or_insert(0) += 1;
                acc
            })
            .iter()
            // Sort by occurrence count
            .sorted_by_key(|&(value, count)| (Reverse(count), value))
            .map(|(key, _)| *key)
            .collect::<Vec<_>>()
            .into_iter()
    }
}

impl Day<1> for Day01 {
    /// Returns the product of the three most frequent values.
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        Day01::sorted_by_count_desc(source).take(3).product::<N>()
    }

    /// Returns the product of the three least frequent values.
    fn part2(&self, source: &PuzzleSource) -> impl Display {
        Day01::sorted_by_count_desc(source)
            .rev()
            .take(3)
            .product::<N>()
    }

    fn dummy_data(&self) -> &str {
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76"
    }
}

fn main() {
    // Day01.evaluate();
    Day01.evaluate_averaged(false, 2048);
}
