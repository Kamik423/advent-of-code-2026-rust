use aoc26::aoc::{Day, PuzzleSource};
use itertools::Itertools;
use std::{fmt::Display, slice::Iter};

pub struct Day10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Square {
    Robot,
    Shelter,
    Wall,
    Path,
}

impl Square {
    fn from_char(c: char) -> Self {
        match c {
            '@' => Square::Robot,
            'S' => Square::Shelter,
            '#' => Square::Wall,
            '.' => Square::Path,
            _ => panic!("Invalid character for Square"),
        }
    }

    fn matrix_world_from_map(map: String) -> Vec<Vec<Self>> {
        map.lines()
            .map(|line| line.chars().map(Self::from_char).collect())
            .collect()
    }

    fn char(&self) -> char {
        match self {
            Square::Robot => '@',
            Square::Shelter => 'S',
            Square::Wall => '#',
            Square::Path => '.',
        }
    }
}

fn neighbors(x: usize, y: usize, matrix: &Vec<Vec<Square>>) -> Vec<(usize, usize)> {
    [(-1i64, 0), (1i64, 0), (0, -1i64), (0, 1i64)]
        .iter()
        .map(|(dx, dy)| ((x as i64) + *dx, (y as i64) + *dy))
        .filter(|(x, y)| {
            *x >= 0 && *y >= 0 && (*x as usize) < matrix[0].len() && (*y as usize) < matrix.len()
        })
        .map(|(x, y)| (x as usize, y as usize))
        .collect()
}

fn count_non_null(matrix: &Vec<Vec<Option<usize>>>) -> usize {
    matrix.iter().flatten().filter(|v| v.is_some()).count()
}

fn distances(matrix: &Vec<Vec<Square>>) -> Vec<Vec<Option<usize>>> {
    (1usize..)
        .fold_while(
            matrix
                .iter()
                .map(|line| {
                    line.iter()
                        .map(|s| match s {
                            Square::Robot => None,
                            Square::Shelter => Some(0),
                            Square::Wall => None,
                            Square::Path => None,
                        })
                        .collect()
                })
                .collect::<Vec<Vec<Option<usize>>>>(),
            |distances, distance| {
                let new_distances = distances
                    .iter()
                    .zip(matrix.iter())
                    .enumerate()
                    .map(|(y, (dist_line, matrix_line))| {
                        dist_line
                            .iter()
                            .zip(matrix_line.iter())
                            .enumerate()
                            .map(|(x, (&d, &s))| match (d, s) {
                                (None, Square::Path | Square::Robot) => neighbors(x, y, matrix)
                                    .iter()
                                    .filter_map(|(xn, yn)| distances[*yn][*xn].map(|n| n + 1))
                                    .min(),
                                (_, _) => d,
                            })
                            .collect::<Vec<Option<usize>>>()
                    })
                    .collect::<Vec<Vec<Option<usize>>>>();
                if count_non_null(&new_distances) == count_non_null(&distances) {
                    itertools::FoldWhile::Done(new_distances)
                } else {
                    itertools::FoldWhile::Continue(new_distances)
                }
            },
        )
        .into_inner()
}

impl Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Square::Robot => '@',
            Square::Shelter => 'S',
            Square::Wall => '#',
            Square::Path => '.',
        };
        write!(f, "{}", c)
    }
}

impl Day<10> for Day10 {
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        source
            .get_full_string()
            .split("\n\n")
            .map(|subsource| {
                let world = Square::matrix_world_from_map(subsource.to_string());
                println!("{:?}", distances(&world));
                distances(&world)
                    .iter()
                    .zip(world.iter())
                    .flat_map(|(distance_row, world_row)| {
                        distance_row
                            .iter()
                            .zip(world_row.iter())
                            .map(|(&d, &s)| match s {
                                Square::Robot => d,
                                _ => None,
                            })
                    })
                    .flatten()
                    .sum::<usize>()
            })
            .product::<usize>()
    }

    fn part2(&self, source: &PuzzleSource) -> impl Display {
        ""
    }

    fn dummy_data(&self) -> &str {
        // "###################\n#@#...#@....#@....#\n#.#.#.#.###.#.#####\n#...#.#.#.#.#.#...#\n#.#####.#.#.#.#.#.#\n#....S#...#S#...#S#\n###################"
        "###################\n#@#...#@....#@....#\n#.#.#.#.###.#.#####\n#...#.#.#.#.#.#...#\n#.#####.#.#.#.#.#.#\n#....S#...#S#...#S#\n###################\n\n#########################\n#@..#.#@....#@..#.#@....#\n#.###.#.#####.#.#.#####.#\n#.....#.#...#.#.#.#.#...#\n#####.#.#.###.###.#.#.###\n#....S#....S#....S#....S#\n#########################\n\n#########################\n#@..#...#@....#.#@......#\n#.#.#.#.#.#####.#.#.#####\n#.#...#.#.#.....#.#.....#\n#.#######.#.###.#.#####.#\n#...#...#.#...#.#.#...#.#\n#.#.#.###.###.#.#.###.#.#\n#.#....S#.....#S#...#..S#\n#########################"
    }
}

fn main() {
    // Day10.evaluate_averaged(false, 2048);
    Day10.evaluate();
    // Day10.evaluate_with_dummy();
}
