use std::fmt::Display;

use aoc26::aoc::{Day, PuzzleSource};
use itertools::Itertools;

pub struct Day02;

type N = i32;

const WORLD: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
fn char_to_index(c: char) -> N {
    WORLD.iter().position(|&x| x == c).unwrap() as N
}

fn loop_forward_to(val: N) -> N {
    if val < 1 {
        val + (WORLD.len() as N)
    } else {
        val
    }
}

fn length_for_program(program: &[N]) -> N {
    program
        .iter()
        .tuple_windows()
        .map(|(a, b)| b - a)
        .map(loop_forward_to)
        .sum::<N>()
        + loop_forward_to(program[0])
}

impl Day02 {}

impl Day<2> for Day02 {
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        let program: Vec<N> = source
            .get_full_string()
            .trim()
            .chars()
            .map(char_to_index)
            .collect();
        length_for_program(&program)
    }

    /*
    // naive approach as described in the problem statement
    fn part2(&self, source: &PuzzleSource) -> impl Display {
        let optimal_program = source
            .get_full_string()
            .trim()
            .chars()
            .map(char_to_index)
            .sorted_by_key(|x| {
                -(match x {
                    0 => WORLD.len() as N,
                    _ => *x,
                })
            })
            .collect::<Vec<N>>();
        length_for_program(&optimal_program)
    }
    */

    fn part2(&self, source: &PuzzleSource) -> impl Display {
        let input: Vec<N> = source
            .get_full_string()
            .trim()
            .chars()
            .map(char_to_index)
            .collect();
        let (min, max) = input
            .iter()
            .copied()
            .filter(|&index| index != 0)
            .chain(std::iter::once(WORLD.len() as N))
            .minmax()
            .into_option()
            .unwrap();
        (input.len() as N) * (WORLD.len() as N) - (max - min)
    }

    fn dummy_data(&self) -> &str {
        "vvvvvv"
    }
}

fn main() {
    Day02.evaluate_averaged(false, 2_usize.pow(16));
    // Day02.evaluate_with_dummy();
}
