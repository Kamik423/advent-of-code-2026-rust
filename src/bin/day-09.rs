use aoc26::aoc::{Day, PuzzleSource};
use itertools::{FoldWhile, Itertools};
use std::fmt::Display;
use std::iter::{self, zip};

use crate::Trace::Damaged;

pub struct Day09;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}

impl Trace {
    fn from_char(c: char) -> Self {
        match c {
            '#' => Trace::Obstruction,
            '.' => Trace::Damaged,
            '|' => Trace::Vertical,
            '-' => Trace::Horizontal,
            'F' => Trace::BelowRight,
            '7' => Trace::BelowLeft,
            'L' => Trace::AboveRight,
            'J' => Trace::AboveLeft,
            _ => panic!("Invalid character for Trace"),
        }
    }

    fn for_connections(above: bool, right: bool, below: bool, left: bool) -> Option<Self> {
        match (above, right, below, left) {
            (true, true, false, false) => Some(Trace::AboveRight),
            (false, true, true, false) => Some(Trace::BelowRight),
            (false, false, true, true) => Some(Trace::BelowLeft),
            (true, false, false, true) => Some(Trace::AboveLeft),
            (true, false, true, false) => Some(Trace::Vertical),
            (false, true, false, true) => Some(Trace::Horizontal),
            _ => None,
        }
    }

    fn that_fits_between(above: Trace, right: Trace, below: Trace, left: Trace) -> Option<Self> {
        Self::for_connections(
            matches!(
                above,
                Trace::Vertical | Trace::BelowRight | Trace::BelowLeft
            ),
            matches!(
                right,
                Trace::Horizontal | Trace::AboveLeft | Trace::BelowLeft
            ),
            matches!(
                below,
                Trace::Vertical | Trace::AboveRight | Trace::AboveLeft
            ),
            matches!(
                left,
                Trace::Horizontal | Trace::AboveRight | Trace::BelowRight
            ),
        )
        .or_else(|| {
            Self::for_connections(
                matches!(
                    above,
                    Trace::Vertical | Trace::BelowRight | Trace::BelowLeft | Trace::Damaged
                ),
                matches!(
                    right,
                    Trace::Horizontal | Trace::AboveLeft | Trace::BelowLeft | Trace::Damaged
                ),
                matches!(
                    below,
                    Trace::Vertical | Trace::AboveRight | Trace::AboveLeft | Trace::Damaged
                ),
                matches!(
                    left,
                    Trace::Horizontal | Trace::AboveRight | Trace::BelowRight | Trace::Damaged
                ),
            )
        })
    }

    fn base_print_time(&self) -> usize {
        match self {
            Trace::Obstruction => 0,
            Trace::Damaged => 0,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::BelowRight => 5,
            Trace::BelowLeft => 7,
            Trace::AboveRight => 11,
            Trace::AboveLeft => 13,
        }
    }

    fn simple_char(&self) -> char {
        match self {
            Trace::Obstruction => '#',
            Trace::Damaged => 'X',
            Trace::Vertical => '|',
            Trace::Horizontal => '-',
            Trace::BelowRight => 'F',
            Trace::BelowLeft => '7',
            Trace::AboveRight => 'L',
            Trace::AboveLeft => 'J',
        }
    }

    fn nice_char(&self) -> char {
        match self {
            Trace::Obstruction => '#',
            Trace::Damaged => '.',
            Trace::Vertical => '|',
            Trace::Horizontal => '-',
            Trace::BelowRight => '┌',
            Trace::BelowLeft => '┐',
            Trace::AboveRight => '└',
            Trace::AboveLeft => '┘',
        }
    }
}

type WORLD = Vec<Vec<Trace>>;

fn world_from_source(source: &PuzzleSource) -> WORLD {
    source
        .get_lines()
        .iter()
        .map(|line| line.chars().map(Trace::from_char).collect())
        .collect()
}

fn print_time_for_world(world: &WORLD) -> usize {
    world
        .iter()
        .enumerate()
        .map(|(y, row)| {
            row.iter()
                .enumerate()
                .map(|(x, trace)| trace.base_print_time() * (1 + y + 1000 * x))
                .sum::<usize>()
        })
        .sum()
}

fn walled(world: &WORLD) -> WORLD {
    let width = world[0].len();
    iter::once(vec![Trace::Obstruction; width])
        .chain(world.iter().cloned())
        .chain(iter::once(vec![Trace::Obstruction; width]))
        .map(|row| {
            iter::once(Trace::Obstruction)
                .chain(row.into_iter())
                .chain(iter::once(Trace::Obstruction))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[allow(unused)]
fn format_world(world: &WORLD, nice: bool) -> String {
    world
        .iter()
        .map(|row| {
            row.iter()
                .map(|trace| {
                    if nice {
                        trace.nice_char()
                    } else {
                        trace.simple_char()
                    }
                })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

impl Day<9> for Day09 {
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        let world = (0..)
            .fold_while(world_from_source(source), |world, _| {
                let new_world = walled(&world)
                    .iter()
                    .tuple_windows::<(_, _, _)>()
                    .map(|(row_above, row, row_below)| {
                        zip(
                            row_above.iter().tuple_windows::<(_, _, _)>(),
                            zip(
                                row.iter().tuple_windows::<(_, _, _)>(),
                                row_below.iter().tuple_windows::<(_, _, _)>(),
                            ),
                        )
                        .map(|((_, above, _), ((left, current, right), (_, below, _)))| {
                            match current {
                                Damaged => Trace::that_fits_between(*above, *right, *below, *left)
                                    .unwrap_or(*current),
                                _ => *current,
                            }
                        })
                        .collect::<Vec<_>>()
                    })
                    .collect::<WORLD>();
                if new_world == world {
                    FoldWhile::Done(world)
                } else {
                    FoldWhile::Continue(new_world)
                }
            })
            .into_inner();
        println!(
            "{:?}",
            world
                .iter()
                .flatten()
                .filter(|x| matches!(x, Damaged))
                .count()
        );
        // println!("{}", format_world(&world, true));
        print_time_for_world(&world)
    }

    fn part2(&self, source: &PuzzleSource) -> impl Display {
        ""
    }

    fn dummy_data(&self) -> &str {
        "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n.........."
    }
}

fn main() {
    // Day09.evaluate_averaged(false, 2048);
    Day09.evaluate();
    // Day09.evaluate_with_dummy();
}
