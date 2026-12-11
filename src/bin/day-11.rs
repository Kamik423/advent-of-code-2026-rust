use aoc26::aoc::{Day, PuzzleSource};
use itertools::Itertools;
use std::{
    cmp::Ordering::{self, Equal},
    fmt::{Debug, Display},
};

pub struct Day11;

type N = i128;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Bound {
    UnboundedNegative,
    UnboundedPositive,
    Finite(N),
}

impl Bound {
    fn negative(self) -> Self {
        match self {
            Bound::UnboundedNegative => Bound::UnboundedPositive,
            Bound::UnboundedPositive => Bound::UnboundedNegative,
            Bound::Finite(v) => Bound::Finite(-v),
        }
    }

    fn add(self, value: N) -> Self {
        match self {
            Bound::UnboundedNegative => Bound::UnboundedNegative,
            Bound::UnboundedPositive => Bound::UnboundedPositive,
            Bound::Finite(v) => Bound::Finite(v + value),
        }
    }

    fn min(self, other: Self) -> Self {
        match (self, other) {
            (Bound::UnboundedNegative, _) | (_, Bound::UnboundedNegative) => {
                Bound::UnboundedNegative
            }
            (Bound::UnboundedPositive, b) => b,
            (a, Bound::UnboundedPositive) => a,
            (Bound::Finite(a), Bound::Finite(b)) => Bound::Finite(a.min(b)),
        }
    }

    fn max(self, other: Self) -> Self {
        match (self, other) {
            (Bound::UnboundedPositive, _) | (_, Bound::UnboundedPositive) => {
                Bound::UnboundedPositive
            }
            (Bound::UnboundedNegative, b) => b,
            (a, Bound::UnboundedNegative) => a,
            (Bound::Finite(a), Bound::Finite(b)) => Bound::Finite(a.max(b)),
        }
    }
}

impl Display for Bound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Bound::UnboundedNegative => write!(f, "-∞"),
            Bound::UnboundedPositive => write!(f, "∞"),
            Bound::Finite(v) => write!(f, "{}", v),
        }
    }
}

impl Debug for Bound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Bound::UnboundedNegative => write!(f, "-∞"),
            Bound::UnboundedPositive => write!(f, "∞"),
            Bound::Finite(v) => write!(f, "{}", v),
        }
    }
}

impl Ord for Bound {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Bound::UnboundedNegative, Bound::UnboundedNegative) => Equal,
            (Bound::UnboundedNegative, _) => Ordering::Less,
            (_, Bound::UnboundedNegative) => Ordering::Greater,
            (Bound::UnboundedPositive, Bound::UnboundedPositive) => Equal,
            (Bound::UnboundedPositive, _) => Ordering::Greater,
            (_, Bound::UnboundedPositive) => Ordering::Less,
            (Bound::Finite(a), Bound::Finite(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for Bound {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone)]
struct InputRange {
    inclusive_lower_bound: Bound,
    inclusive_upper_bound: Bound,
}

impl InputRange {
    fn size(&self) -> N {
        if let (Bound::Finite(lb), Bound::Finite(ub)) =
            (self.inclusive_lower_bound, self.inclusive_upper_bound)
        {
            ub - lb + 1
        } else {
            panic!("Cannot determine size for an unbounded range")
        }
    }

    fn negative(&self) -> Self {
        InputRange {
            inclusive_lower_bound: self.inclusive_upper_bound.negative(),
            inclusive_upper_bound: self.inclusive_lower_bound.negative(),
        }
    }

    fn adding(&self, value: N) -> Self {
        InputRange {
            inclusive_lower_bound: self.inclusive_lower_bound.add(value),
            inclusive_upper_bound: self.inclusive_upper_bound.add(value),
        }
    }

    fn subtracting(&self, value: N) -> Self {
        self.adding(-value)
    }

    fn overlaps(&self, other: &InputRange) -> bool {
        self.inclusive_lower_bound <= other.inclusive_upper_bound
            && other.inclusive_lower_bound <= self.inclusive_upper_bound
    }

    fn overlaps_or_touches(&self, other: &InputRange) -> bool {
        if let (Bound::Finite(lb1), Bound::Finite(ub1)) =
            (self.inclusive_lower_bound, self.inclusive_upper_bound)
        {
            if let (Bound::Finite(lb2), Bound::Finite(ub2)) =
                (other.inclusive_lower_bound, other.inclusive_upper_bound)
            {
                return self.overlaps(other) || ub1 + 1 == lb2 || ub2 + 1 == lb1;
            }
        }
        self.overlaps(other)
    }

    fn intersect(&self, other: &InputRange) -> Option<InputRange> {
        if !self.overlaps(other) {
            None
        } else {
            Some(InputRange {
                inclusive_lower_bound: self.inclusive_lower_bound.max(other.inclusive_lower_bound),
                inclusive_upper_bound: self.inclusive_upper_bound.min(other.inclusive_upper_bound),
            })
        }
    }

    fn union(&self, other: &InputRange) -> InputRange {
        if !self.overlaps_or_touches(other) {
            panic!("Cannot union non-overlapping ranges");
        }
        InputRange {
            inclusive_lower_bound: self.inclusive_lower_bound.min(other.inclusive_lower_bound),
            inclusive_upper_bound: self.inclusive_upper_bound.max(other.inclusive_upper_bound),
        }
    }
}

impl Display for InputRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let (Bound::Finite(lb), Bound::Finite(ub)) =
            (self.inclusive_lower_bound, self.inclusive_upper_bound)
        {
            if lb == ub {
                return write!(f, "R[{}]", lb);
            }
        }
        write!(
            f,
            "R[{} – {}]",
            self.inclusive_lower_bound, self.inclusive_upper_bound,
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
            inclusive_lower_bound: Bound::Finite(value),
            inclusive_upper_bound: Bound::Finite(value),
        }
    }

    fn below_inclusive(value: N) -> Self {
        InputRange {
            inclusive_lower_bound: Bound::UnboundedNegative,
            inclusive_upper_bound: Bound::Finite(value),
        }
    }

    fn above_inclusive(value: N) -> Self {
        InputRange {
            inclusive_lower_bound: Bound::Finite(value),
            inclusive_upper_bound: Bound::UnboundedPositive,
        }
    }

    fn collapsing(ranges: &Vec<InputRange>) -> Vec<InputRange> {
        let mut collapsed: Vec<InputRange> = ranges
            .iter()
            .cloned()
            .sorted_by(|a, b| {
                let cmp = a.inclusive_lower_bound.cmp(&b.inclusive_lower_bound);
                if cmp == Equal {
                    a.inclusive_upper_bound.cmp(&b.inclusive_upper_bound)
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
    Day11.evaluate_averaged(false, 128);
    // Day11.evaluate();
    // Day11.evaluate_with_dummy();
}
