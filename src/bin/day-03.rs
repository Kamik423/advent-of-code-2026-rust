use aoc26::aoc::{Day, PuzzleSource};

use itertools::Itertools;
use std::{collections::HashSet, fmt::Display, ops};

pub struct Day03;

impl Day03 {}

type N = i32;

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
struct Point {
    x: N,
    y: N,
}

impl From<(N, N)> for Point {
    fn from((x, y): (N, N)) -> Self {
        Self { x, y }
    }
}

impl From<(usize, usize)> for Point {
    fn from((x, y): (usize, usize)) -> Self {
        Self::from((x as N, y as N))
    }
}

struct Offset {
    dx: N,
    dy: N,
}

impl From<(N, N)> for Offset {
    fn from((dx, dy): (N, N)) -> Self {
        Self { dx, dy }
    }
}

impl Offset {
    fn rotated(&self) -> Offset {
        Offset::from((-self.dy, self.dx))
    }
}

impl ops::Add<&Offset> for &Point {
    type Output = Point;

    fn add(self, rhs: &Offset) -> Point {
        Point::from((self.x + rhs.dx, self.y + rhs.dy))
    }
}

impl ops::Add<Offset> for &Point {
    type Output = Point;

    fn add(self, rhs: Offset) -> Point {
        self + &rhs
    }
}

impl ops::Sub<&Point> for &Point {
    type Output = Offset;

    fn sub(self, rhs: &Point) -> Offset {
        Offset::from((self.x - rhs.x, self.y - rhs.y))
    }
}

impl ops::Sub<Point> for &Point {
    type Output = Offset;

    fn sub(self, rhs: Point) -> Offset {
        self - &rhs
    }
}

impl ops::Sub<&Offset> for &Point {
    type Output = Point;

    fn sub(self, rhs: &Offset) -> Point {
        Point::from((self.x - rhs.dx, self.y - rhs.dy))
    }
}

impl ops::Sub<Offset> for &Point {
    type Output = Point;

    fn sub(self, rhs: Offset) -> Point {
        self - &rhs
    }
}

fn tree_rows_for_source(source: &PuzzleSource) -> Vec<Vec<Point>> {
    source
        .get_lines()
        .iter()
        .enumerate()
        .map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(|(x, _)| Point::from((x, y)))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
}

fn square_exists(tree_set: &HashSet<Point>, top_left: &Point, top_right: &Point) -> bool {
    let bottom_left = top_left + (top_right - top_left).rotated();
    let bottom_right = &bottom_left + (top_right - top_left);
    tree_set.contains(&bottom_left) && tree_set.contains(&bottom_right)
}

impl Day<3> for Day03 {
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        // keep this intentionally orderered for combinations
        let trees: Vec<Vec<Point>> = tree_rows_for_source(source);
        let tree_set: HashSet<Point> = trees.iter().flatten().cloned().collect();

        trees
            .into_iter()
            .flat_map(|row| {
                row.into_iter()
                    .combinations(2)
                    .filter(|pair| square_exists(&tree_set, &pair[0], &pair[1]))
            })
            .count()
    }
    fn part2(&self, source: &PuzzleSource) -> impl Display {
        let trees = tree_rows_for_source(source)
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>();
        let tree_set: HashSet<Point> = trees.iter().cloned().collect();

        trees
            .iter()
            .combinations(2)
            .map(|pair| (pair[0], pair[1]))
            .filter(|(a, b)| b.x > a.x)
            .filter(|(a, b)| square_exists(&tree_set, &a, &b))
            .count()
    }

    fn dummy_data(&self) -> &str {
        // "#.#.#\n.....\n#.#.#\n.....\n#.#.#"
        "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."
    }
}

fn main() {
    Day03.evaluate_averaged(false, 2048);
    // Day03.evaluate();
    // Day03.evaluate_with_dummy();
}
