use aoc26::aoc::{Day, PuzzleSource};
use itertools::Itertools;
use std::{
    cmp::Ordering::Equal,
    fmt::{Debug, Display},
};

pub struct Day11;

type N = i128;

fn max_ignoring_none(a: Option<N>, b: Option<N>) -> Option<N> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.max(y)),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

fn min_ignoring_none(a: Option<N>, b: Option<N>) -> Option<N> {
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

#[derive(Clone)]
struct InputRange {
    inclusive_lower_bound: Option<N>,
    inclusive_upper_bound: Option<N>,
}

impl InputRange {
    fn contains(&self, value: N) -> bool {
        self.inclusive_lower_bound.map_or(true, |lb| lb <= value)
            && self.inclusive_upper_bound.map_or(true, |ub| value <= ub)
    }

    fn size(&self) -> N {
        if let (Some(lb), Some(ub)) = (self.inclusive_lower_bound, self.inclusive_upper_bound) {
            ub - lb + 1
        } else {
            panic!("Cannot determine size for an unbounded range")
        }
    }

    fn values(&self) -> Vec<N> {
        if let (Some(lb), Some(ub)) = (self.inclusive_lower_bound, self.inclusive_upper_bound) {
            (lb..=ub).collect()
        } else {
            panic!("Cannot generate values for an unbounded range");
        }
    }

    fn negative(&self) -> Self {
        InputRange {
            inclusive_lower_bound: self.inclusive_upper_bound.map(|v| -v),
            inclusive_upper_bound: self.inclusive_lower_bound.map(|v| -v),
        }
    }

    fn adding(&self, value: N) -> Self {
        InputRange {
            inclusive_lower_bound: self.inclusive_lower_bound.map(|v| v + value),
            inclusive_upper_bound: self.inclusive_upper_bound.map(|v| v + value),
        }
    }

    fn subtracting(&self, value: N) -> Self {
        self.adding(-value)
    }

    fn overlaps(&self, other: &InputRange) -> bool {
        self.inclusive_lower_bound.map_or(true, |lb| {
            other.inclusive_upper_bound.map_or(true, |ub| lb <= ub)
        }) && self.inclusive_upper_bound.map_or(true, |ub| {
            other.inclusive_lower_bound.map_or(true, |lb| lb <= ub)
        })
    }

    fn overlaps_or_touches(&self, other: &InputRange) -> bool {
        self.inclusive_lower_bound.map_or(true, |lb| {
            other
                .inclusive_upper_bound
                .map_or(true, |ub| lb <= ub || ub + 1 == lb)
        }) && self.inclusive_upper_bound.map_or(true, |ub| {
            other
                .inclusive_lower_bound
                .map_or(true, |lb| lb <= ub || ub + 1 == lb)
        })
    }

    fn intersect(&self, other: &InputRange) -> Option<InputRange> {
        if !self.overlaps(other) {
            None
        } else {
            Some(InputRange {
                inclusive_lower_bound: max_ignoring_none(
                    self.inclusive_lower_bound,
                    other.inclusive_lower_bound,
                ),
                inclusive_upper_bound: min_ignoring_none(
                    self.inclusive_upper_bound,
                    other.inclusive_upper_bound,
                ),
            })
        }
    }

    fn union(&self, other: &InputRange) -> InputRange {
        if !self.overlaps_or_touches(other) {
            panic!("Cannot union non-overlapping ranges");
        }
        InputRange {
            inclusive_lower_bound: min_ignoring_none(
                self.inclusive_lower_bound,
                other.inclusive_lower_bound,
            ),
            inclusive_upper_bound: max_ignoring_none(
                self.inclusive_upper_bound,
                other.inclusive_upper_bound,
            ),
        }
    }
}

impl Display for InputRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let (Some(lb), Some(ub)) = (self.inclusive_lower_bound, self.inclusive_upper_bound) {
            if lb == ub {
                return write!(f, "R[{}]", lb);
            }
        }
        write!(
            f,
            "R[{} – {}]",
            self.inclusive_lower_bound
                .map_or_else(|| "X".to_string(), |v| v.to_string()),
            self.inclusive_upper_bound
                .map_or_else(|| "X".to_string(), |v| v.to_string())
        )
    }
}

impl Debug for InputRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl InputRange {
    fn exactly(value: N) -> Self {
        InputRange {
            inclusive_lower_bound: Some(value),
            inclusive_upper_bound: Some(value),
        }
    }

    fn below_inclusive(value: N) -> Self {
        InputRange {
            inclusive_lower_bound: None,
            inclusive_upper_bound: Some(value),
        }
    }

    fn above_inclusive(value: N) -> Self {
        InputRange {
            inclusive_lower_bound: Some(value),
            inclusive_upper_bound: None,
        }
    }

    fn collapsing(ranges: &Vec<InputRange>) -> Vec<InputRange> {
        let mut collapsed: Vec<InputRange> = ranges
            .iter()
            .cloned()
            .sorted_by(|a, b| {
                let cmp = a
                    .inclusive_lower_bound
                    .unwrap_or(N::MIN)
                    .cmp(&b.inclusive_lower_bound.unwrap_or(N::MIN));
                if cmp == Equal {
                    a.inclusive_upper_bound
                        .unwrap_or(N::MAX)
                        .cmp(&b.inclusive_upper_bound.unwrap_or(N::MAX))
                } else {
                    cmp
                }
            })
            .collect();

        let mut running = true;
        while running {
            running = false;
            for i in 0..collapsed.len() - 1 {
                let a = &collapsed[i];
                let b = &collapsed[i + 1];
                if a.overlaps_or_touches(b) {
                    let new_range = a.union(b);
                    collapsed[i] = new_range;
                    collapsed.remove(i + 1);
                    running = true;
                    break;
                }
            }
        }

        collapsed
    }
}

#[derive(Debug, Clone, Copy)]
enum Condition {
    LessThan(N),
    GreaterThan(N),
}

impl Condition {
    fn is_satisfied(&self, value: N) -> bool {
        match self {
            Condition::LessThan(v) => value < *v,
            Condition::GreaterThan(v) => value > *v,
        }
    }

    fn range(&self) -> InputRange {
        match self {
            Condition::LessThan(v) => InputRange::below_inclusive(*v - 1),
            Condition::GreaterThan(v) => InputRange::above_inclusive(*v + 1),
        }
    }

    fn anti_range(&self) -> InputRange {
        match self {
            Condition::LessThan(v) => InputRange::above_inclusive(*v),
            Condition::GreaterThan(v) => InputRange::below_inclusive(*v),
        }
    }
}

impl Condition {
    fn from_str(s: String) -> Option<Self> {
        if s.is_empty() {
            None
        } else if let Some((_, value)) = s.split_once(" < ") {
            Some(Condition::LessThan(value.parse().unwrap()))
        } else if let Some((_, value)) = s.split_once(" > ") {
            Some(Condition::GreaterThan(value.parse().unwrap()))
        } else {
            panic!("Invalid condition string: {}", s);
        }
    }
}

impl Display for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Condition::LessThan(v) => write!(f, "acc < {}", v),
            Condition::GreaterThan(v) => write!(f, "acc > {}", v),
        }
    }
}

enum Operation {
    Add {
        value: N,
        condition: Option<Condition>,
    },
    SubFrom {
        value: N,
        condition: Option<Condition>,
    },
}

impl Operation {
    fn get_condition(&self) -> Option<Condition> {
        match self {
            Operation::Add { condition, .. } => *condition,
            Operation::SubFrom { condition, .. } => *condition,
        }
    }
    fn is_satisfied(&self, acc: N) -> bool {
        self.get_condition()
            .map(|c| c.is_satisfied(acc))
            .unwrap_or(true)
    }

    fn apply(&self, acc: N) -> N {
        if self.is_satisfied(acc) {
            match self {
                Operation::Add { value, .. } => acc + *value,
                Operation::SubFrom { value, .. } => *value - acc,
            }
        } else {
            acc
        }
    }

    fn all_producers_of(&self, range: InputRange) -> Vec<InputRange> {
        let transformed_range = match self {
            Operation::Add {
                value,
                condition: _,
            } => range.subtracting(*value),
            Operation::SubFrom {
                value,
                condition: _,
            } => range.negative().adding(*value),
        };
        if let Some(condition) = self.get_condition() {
            vec![
                transformed_range.intersect(&condition.range()),
                range.intersect(&condition.anti_range()),
            ]
            .into_iter()
            .flatten()
            .collect()
        } else {
            vec![transformed_range]
        }
    }

    fn all_producers_of_ranges(&self, ranges: Vec<InputRange>) -> Vec<InputRange> {
        let next_ranges: Vec<InputRange> = ranges
            .into_iter()
            .flat_map(|range| self.all_producers_of(range))
            .collect();
        InputRange::collapsing(&next_ranges)
    }
}

impl Operation {
    fn from_str(s: String) -> Self {
        let operation = s.trim_prefix("acc = ");
        let (instruction, condition) = operation.split_once(" if ").unwrap_or((operation, ""));
        if let Some(add_components) = instruction.split_once(" + ") {
            Operation::Add {
                value: add_components.1.parse().unwrap(),
                condition: Condition::from_str(condition.to_string()),
            }
        } else if let Some(sub_components) = instruction.split_once(" - ") {
            Operation::SubFrom {
                value: sub_components.0.parse().unwrap(),
                condition: Condition::from_str(condition.to_string()),
            }
        } else {
            panic!("Invalid instruction string: {}", s);
        }
    }
}

impl Display for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operation::Add { value, condition } => {
                write!(
                    f,
                    "acc = acc + {} if {}",
                    value,
                    condition.map_or_else(|| "ALWAYS".to_string(), |c| c.to_string())
                )
            }
            Operation::SubFrom { value, condition } => {
                write!(
                    f,
                    "acc = {} - acc if {}",
                    value,
                    condition.map_or_else(|| "ALWAYS".to_string(), |c| c.to_string())
                )
            }
        }
    }
}

const MAGIC_NUMBER: N = 2026;

impl Day<11> for Day11 {
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        source
            .get_lines()
            .into_iter()
            .map(Operation::from_str)
            .fold(MAGIC_NUMBER, |acc, op| op.apply(acc))
    }
    fn part2(&self, source: &PuzzleSource) -> impl Display {
        source
            .get_lines()
            .into_iter()
            .map(Operation::from_str)
            .rev()
            .fold(
                vec![InputRange::exactly(MAGIC_NUMBER)],
                |options, operation| operation.all_producers_of_ranges(options),
            )
            .iter()
            .map(|input_range| input_range.size())
            .sum::<N>()
    }

    fn dummy_data(&self) -> &str {
        "acc = acc + 48 if acc < 460\nacc = 1538 - acc\nacc = 2109 - acc if acc > 1055\nacc = acc + 513\nacc = acc + -8 if acc > 1554\nacc = 3937 - acc\nacc = 4773 - acc if acc > 2385\nacc = acc + 1 if acc > 2380\nacc = 4765 - acc if acc < 2382\nacc = acc + -1 if acc < 2384\nacc = 4769 - acc if acc < 2385\nacc = acc + -359"
    }
}

fn main() {
    Day11.evaluate_averaged(false, 2048);
    // Day11.evaluate();
    // Day11.evaluate_with_dummy();
}
