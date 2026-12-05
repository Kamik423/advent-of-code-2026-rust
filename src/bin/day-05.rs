use aoc26::aoc::{Day, PuzzleSource};
use itertools::Itertools;

use std::{collections::HashSet, fmt::Display};

pub struct Day05;

pub enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace { origin: String, target: String },
    Octal,
    Backspace,
}

impl Button {
    fn convert(&self, input: usize) -> usize {
        match self {
            Self::Append(append) => input * 10 + append,
            Self::Multiply(factor) => input * factor,
            Self::Divide(divisor) => input / divisor,
            Self::Replace { origin, target } => {
                input.to_string().replace(origin, target).parse().unwrap()
            }
            Self::Octal => format!("{input:o}").parse().unwrap(),
            Self::Backspace => input / 10,
        }
    }
}

impl Button {
    fn from_code(command: &str) -> Self {
        let syntax = command.strip_circumfix("[", "]").unwrap_or("");
        if syntax.starts_with('*') {
            Button::Multiply(syntax.trim_start_matches('*').parse().unwrap())
        } else if syntax.starts_with('/') {
            Button::Divide(syntax.trim_start_matches('/').parse().unwrap())
        } else if syntax.contains("->") {
            let parts: Vec<&str> = syntax.split("->").collect();
            Button::Replace {
                origin: parts[0].to_string(),
                target: parts[1].to_string(),
            }
        } else if syntax == "oct" {
            Button::Octal
        } else if syntax == "bksp" {
            Button::Backspace
        } else {
            Button::Append(syntax.parse().unwrap())
        }
    }
}

fn to_commands(source: &PuzzleSource) -> Vec<Button> {
    source
        .get_full_string()
        .trim()
        .split(' ')
        .map(Button::from_code)
        .collect()
}

fn apply_commands(
    reachable_values: &HashSet<usize>,
    commands: &[Button],
    max_value: Option<usize>,
) -> HashSet<usize> {
    reachable_values
        .iter()
        .copied()
        .into_iter()
        .flat_map(|value| commands.iter().map(move |command| command.convert(value)))
        // .chain(reachable_values.into_iter()) // Include previously reachable values to avoid losing them
        // edit: this was removed since it is not neede.
        // I can for example press [oct] any number of times on the starting 0
        // this means I don't need to include previously reachable values explicitly, as they can be reached again at each stage.
        .filter(|x| max_value.map_or(true, |max| *x <= max))
        .collect()
}

impl Day<5> for Day05 {
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        let commands = to_commands(source);
        (0..3)
            .fold(HashSet::from([0usize]), |reachable_values, _| {
                apply_commands(&reachable_values, &commands, None)
            })
            .iter()
            .sum::<usize>()
    }
    fn part2(&self, source: &PuzzleSource) -> impl Display {
        let commands = to_commands(source);
        (0..)
            .fold_while(HashSet::from([0usize]), |reachable_values, _| {
                let next_values = apply_commands(&reachable_values, &commands, Some(9999));
                if next_values == reachable_values {
                    itertools::FoldWhile::Done(next_values)
                } else {
                    itertools::FoldWhile::Continue(next_values)
                }
            })
            .into_inner()
            .iter()
            .sum::<usize>()
    }

    fn dummy_data(&self) -> &str {
        "[9] [*9] [/2] [1->9] [oct] [bksp]"
    }
}

fn main() {
    Day05.evaluate_averaged(false, 128);
    // Day05.evaluate();
    // Day05.evaluate_with_dummy();
}
