use aoc26::aoc::{Day, PuzzleSource};
use itertools::{FoldWhile, Itertools};

use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

type N = i64;

pub struct Day06;

fn get_connection_map(lines: &Vec<String>) -> Vec<(usize, Vec<usize>)> {
    lines
        .iter()
        .map(|line| {
            let (light, connections) = line.split_once('-').expect("Invalid line input");
            (
                light.parse::<usize>().expect("Invalid light"),
                connections
                    .split(',')
                    .map(|x| x.parse::<usize>().unwrap())
                    .collect::<Vec<_>>(),
            )
        })
        .collect()
}

fn get_adjacency_map(lines: &Vec<String>) -> HashMap<usize, Vec<usize>> {
    let mut map = HashMap::new();
    for (light, connections) in get_connection_map(lines) {
        map.entry(light)
            .or_insert_with(Vec::new)
            .extend(connections.clone());
        for &connection in &connections {
            map.entry(connection).or_insert_with(Vec::new).push(light);
        }
    }
    map
}

fn get_maximal_node_distance(adjacency_map: &HashMap<usize, Vec<usize>>, node: usize) -> usize {
    (0..)
        .fold_while(
            (HashSet::<usize>::new(), vec![(node, 0)], 0),
            |(mut visited, mut stack, max_distance), _| {
                if stack.is_empty() {
                    FoldWhile::Done((visited, stack, max_distance))
                } else {
                    let (current, distance) = stack.remove(0);
                    if visited.contains(&current) {
                        return FoldWhile::Continue((visited, stack, max_distance));
                    }
                    visited.insert(current);
                    if let Some(neighbors) = adjacency_map.get(&current) {
                        for &neighbor in neighbors {
                            stack.push((neighbor, distance + 1));
                        }
                    }
                    FoldWhile::Continue((visited, stack, max_distance.max(distance)))
                }
            },
        )
        .into_inner()
        .2
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, Copy)]
struct Position {
    x: N,
    y: N,
}

impl Position {
    fn at(x: N, y: N) -> Position {
        Position { x, y }
    }

    fn adjacents(&self) -> Vec<Position> {
        vec![
            Position::at(self.x + 1, self.y),
            Position::at(self.x - 1, self.y),
            Position::at(self.x, self.y + 1),
            Position::at(self.x, self.y - 1),
        ]
    }
}

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

fn possible_futures(
    adjacency_map: &HashMap<usize, Vec<usize>>,
    known_positions: &HashMap<usize, Position>,
) -> Vec<HashMap<usize, Position>> {
    let nodes_to_layout: Vec<usize> = adjacency_map
        .keys()
        .filter(|node| !known_positions.contains_key(node))
        .copied()
        .collect();

    let find_nodes_with_neighbor_count = |count: usize| {
        nodes_to_layout
            .iter()
            .copied()
            .filter(|node| {
                adjacency_map
                    .get(node)
                    .unwrap()
                    .iter()
                    .filter(|neighbor| known_positions.contains_key(neighbor))
                    .count()
                    == count
            })
            .collect::<Vec<usize>>()
    };

    let neighbor_neighbors = |node: usize| {
        adjacency_map
            .get(&node)
            .unwrap()
            .iter()
            .flat_map(|neighbor| adjacency_map.get(neighbor).unwrap())
            .filter(|neighbor| known_positions.contains_key(neighbor))
            .count()
    };

    let allowed_positions = |node: usize| {
        let neighbors = adjacency_map
            .get(&node)
            .unwrap()
            .iter()
            .flat_map(|neighbor| known_positions.get(&neighbor))
            .collect::<Vec<&Position>>();
        neighbors
            .iter()
            .map(|neighbor| neighbor.adjacents())
            .reduce(|allowed_neighbors, new_neighbors| {
                allowed_neighbors
                    .into_iter()
                    .filter(|pos| new_neighbors.contains(pos))
                    .collect()
            })
            .expect("Layouting unanchored node")
            .iter()
            .filter(|position| !known_positions.values().contains(position))
            .copied()
            .collect::<Vec<Position>>()
    };

    let allowed_futures = |node: usize| {
        // if there are no allowed positions, we return an empty vector. This is intentional.
        // There are no possible future progressions of this state.
        allowed_positions(node)
            .iter()
            .map(|candidate| -> HashMap<usize, Position> {
                let mut new_positions = known_positions.clone();
                new_positions.insert(node, candidate.clone());
                new_positions
            })
            .collect::<Vec<HashMap<usize, Position>>>()
    };

    // Only return for the first node. This is ok. We start the process over and continue there.
    // But this way we can ensure that we work with a full set of known positions before proceeding.
    for node in find_nodes_with_neighbor_count(4) {
        return allowed_futures(node);
    }
    for node in find_nodes_with_neighbor_count(3) {
        return allowed_futures(node);
    }
    for node in find_nodes_with_neighbor_count(2) {
        return allowed_futures(node);
    }
    // for node in find_nodes_with_neighbor_count(1)
    //     .iter()
    //     .sorted_by_key(|node| neighbor_neighbors(**node))
    // {
    //     return allowed_futures(*node);
    // }
    if let Some(node) = find_nodes_with_neighbor_count(1)
        .iter()
        .find(|node| neighbor_neighbors(**node) > 4)
    {
        return allowed_futures(*node);
    }

    for node in find_nodes_with_neighbor_count(1) {
        return allowed_futures(node);
    }

    // there are no possible future progressions of this state
    return Vec::new();
}

fn final_futures(
    adjacency_map: &HashMap<usize, Vec<usize>>,
    known_positions: &HashMap<usize, Position>,
) -> HashMap<usize, Position> {
    let mut futures = possible_futures(adjacency_map, known_positions);
    while let Some(current_future) = futures.pop() {
        let new_futures = possible_futures(adjacency_map, &current_future);
        for future in new_futures {
            if futures.contains(&future) {
                continue;
            } else if adjacency_map.keys().all(|node| future.contains_key(node)) {
                return future;
            } else {
                futures.push(future);
            }
        }
    }
    panic!("No valid future found");
}

impl Day<6> for Day06 {
    fn part1(&self, source: &PuzzleSource) -> impl Display {
        let world = get_adjacency_map(&source.get_lines());
        world
            .keys()
            .copied()
            .min_by_key(|node| get_maximal_node_distance(&world, *node))
            .unwrap()
    }
    fn part2(&self, _source: &PuzzleSource) -> impl Display {
        final_futures(
            &get_adjacency_map(&_source.get_lines()),
            &HashMap::from([
                (1, Position::at(47, 30)),
                (2, Position::at(29, 59)),
                (3, Position::at(56, 35)),
            ]),
        )[&2026]
    }

    fn dummy_data(&self) -> &str {
        "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3"
    }
}

fn main() {
    Day06.evaluate_averaged(false, 8);
    // Day06.evaluate();
    // Day06.evaluate_with_dummy();
}
