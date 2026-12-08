use aoc26::aoc::{Day, PuzzleSource};
use itertools::Itertools;
use std::{collections::HashMap, fmt::Display, iter::once};

pub struct Day07;

type N = i32;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LocationInstruction {
    At { x: N, y: N },
    Offset { dx: N, dy: N, anchor: String },
    Between { first: String, second: String },
}

impl LocationInstruction {
    pub fn from_line(s: String) -> (String, Self) {
        if let Some((name, coordinates)) = s.split_once(" is at ") {
            let (x, y) = coordinates.split_once(',').unwrap();
            (
                name.to_string(),
                Self::At {
                    x: x.parse().unwrap(),
                    y: y.parse().unwrap(),
                },
            )
        } else if let Some((instruction, anchor)) = s.split_once(" from ") {
            let (name, offset) = instruction.split_once(" is ").unwrap();
            let (dx, dy) = offset.split_once(',').unwrap();
            (
                name.to_string(),
                Self::Offset {
                    dx: dx.parse().unwrap(),
                    dy: dy.parse().unwrap(),
                    anchor: anchor.to_string(),
                },
            )
        } else if let Some((name, anchors)) = s.split_once(" is between ") {
            let (a, b) = anchors.split_once(" and ").unwrap();
            (
                name.to_string(),
                Self::Between {
                    first: a.to_string(),
                    second: b.to_string(),
                },
            )
        } else {
            panic!("Invalid line: {}", s);
        }
    }
}

fn solve(instructions: Vec<(String, LocationInstruction)>) -> HashMap<String, (N, N)> {
    (0..)
        .fold_while(
            (HashMap::<String, (N, N)>::new(), instructions.clone()),
            |(coordinates, remaining_instructions), _| {
                if let Some((name, new_coordinates, instruction)) = remaining_instructions
                    .iter()
                    .find_map(|(name, instruction)| match instruction {
                        LocationInstruction::At { x, y } => {
                            Some((name.clone(), (*x, *y), (name.clone(), instruction.clone())))
                        }
                        LocationInstruction::Offset { dx, dy, anchor } => {
                            if let Some(&(x, y)) = coordinates.get(anchor) {
                                Some((
                                    name.clone(),
                                    (x + dx, y + dy),
                                    (name.clone(), instruction.clone()),
                                ))
                            } else if let Some(&(x, y)) = coordinates.get(name) {
                                Some((
                                    anchor.clone(),
                                    (x - dx, y - dy),
                                    (name.clone(), instruction.clone()),
                                ))
                            } else {
                                None
                            }
                        }
                        LocationInstruction::Between { first, second } => {
                            if let Some(&(x1, y1)) = coordinates.get(first)
                                && let Some(&(x2, y2)) = coordinates.get(second)
                            {
                                Some((
                                    name.clone(),
                                    ((x1 + x2) / 2, (y1 + y2) / 2),
                                    (name.clone(), instruction.clone()),
                                ))
                            } else if let Some(&(x1, y1)) = coordinates.get(first)
                                && let Some(&(xn, yn)) = coordinates.get(name)
                            {
                                Some((
                                    second.clone(),
                                    (2 * xn - x1, 2 * yn - y1),
                                    (name.clone(), instruction.clone()),
                                ))
                            } else if let Some(&(x2, y2)) = coordinates.get(second)
                                && let Some(&(xn, yn)) = coordinates.get(name)
                            {
                                Some((
                                    first.clone(),
                                    (2 * xn - x2, 2 * yn - y2),
                                    (name.clone(), instruction.clone()),
                                ))
                            } else {
                                None
                            }
                        }
                    })
                {
                    itertools::FoldWhile::Continue((
                        coordinates
                            .into_iter()
                            .chain(once((name.clone(), new_coordinates)))
                            .collect(),
                        remaining_instructions
                            .into_iter()
                            .filter(|instruction_| instruction_ != &instruction)
                            .collect(),
                    ))
                } else {
                    println!("Remaining instructions: {}", remaining_instructions.len());
                    itertools::FoldWhile::Done((coordinates, remaining_instructions))
                }
            },
        )
        .into_inner()
        .0
}

impl Day<7> for Day07 {
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        let (x, y) = solve(
            source
                .get_lines()
                .into_iter()
                .map(LocationInstruction::from_line)
                .collect(),
        )["SHOVEL"];
        format!("{},{}", x, y)
    }

    fn part2(&self, source: &PuzzleSource) -> impl Display {
        let (x, y) = solve(
            source
                .get_lines()
                .into_iter()
                .map(LocationInstruction::from_line)
                .collect(),
        )["X"];
        format!("{},{}", x, y)
    }

    fn dummy_data(&self) -> &str {
        "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B"
    }
}

fn main() {
    // Day07.evaluate_averaged(false, 2048);
    Day07.evaluate();
    // Day07.evaluate_with_dummy();
}
