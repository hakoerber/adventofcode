use std::{
    collections::{HashMap, HashSet},
    fmt,
};

use helpers::{geometry::Point, grid::Grid};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
struct Node(u16);

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone)]
pub struct Input {
    nodes: HashMap<Node, HashSet<Node>>,
}

pub fn parse(#[allow(unused_variables)] input: &str) -> Input {
    Input {
        nodes: input
            .lines()
            .map(|line| {
                let (node, connections) = line.split_once('-').unwrap();
                (
                    Node(node.parse::<u16>().unwrap()),
                    connections
                        .split(',')
                        .map(|node| Node(node.parse::<u16>().unwrap()))
                        .collect(),
                )
            })
            .collect(),
    }
}

fn normalize(input: &HashMap<Node, HashSet<Node>>) -> HashMap<Node, HashSet<Node>> {
    let mut nodes = input.clone();

    for (node, connections) in input {
        for connection in connections {
            nodes
                .entry(*connection)
                .and_modify(|nodes| {
                    nodes.insert(*node);
                })
                .or_insert_with(|| HashSet::from([*node]));
        }
    }

    nodes
}

fn validate(nodes: &HashMap<Node, HashSet<Node>>) -> usize {
    // check whether it's actually a square and all positions are taken
    let width = nodes.len().isqrt();
    assert_eq!(nodes.len(), width * width);

    // check whether we have four edges that are actually connected
    assert_eq!(nodes.values().filter(|nodes| nodes.len() == 2).count(), 4);

    // check that all edges are also properly connected
    assert_eq!(
        nodes.values().filter(|nodes| nodes.len() == 3).count(),
        4 * width - 8
    );

    // check that all inner nodes are also properly connected
    assert_eq!(
        nodes.values().filter(|nodes| nodes.len() == 4).count(),
        (width - 2) * (width - 2)
    );

    width
}

pub fn part_1(#[allow(unused_variables)] input: &Input) -> crate::Output {
    // We assume that the pipes for a perfect square. first we normalize it and
    // add all backwards connections
    let mut nodes = normalize(&input.nodes);

    validate(&nodes);

    let middle_node = loop {
        let mut perimeter_nodes = HashSet::new();

        for (node, connections) in &nodes {
            if [2, 3].contains(&connections.len()) {
                perimeter_nodes.insert(*node);
            }
        }

        nodes = nodes
            .into_iter()
            .filter_map(|(node, connections)| {
                if perimeter_nodes.contains(&node) {
                    None
                } else {
                    Some((
                        node,
                        connections
                            .into_iter()
                            .filter(|connection| !perimeter_nodes.contains(connection))
                            .collect(),
                    ))
                }
            })
            .collect();

        if nodes.len() == 1 {
            break nodes.keys().next().unwrap();
        }
    };

    u64::from(middle_node.0).into()
}

pub fn part_2(#[allow(unused_variables)] input: &Input) -> crate::Output {
    // We actually have to populate the grid completely
    //
    // Strategy:
    //
    // 1. We identify a any corner (identified by having two connections)
    // 2. From that corner, we go alone an edge (identified by having three
    //    connections, one shared with the corner or the edge) until we find
    //    another corner
    // 3. We repeat this with the next row until it's all done. For that, we
    //    need to go in the right direction at the start, so we always stay
    //    in the same row
    //
    // Each time, we remove the node from the list (and track it's id to
    // filter the connections of remaining nodes) and insert it to the grid

    let mut nodes = normalize(&input.nodes);

    let width = validate(&nodes);

    let mut grid = Grid::new_from_default(width, width, None::<Node>);
    let mut cursor = Point { x: 0, y: 0 };

    let mut removed_nodes = HashSet::new();
    let mut line_nodes = HashSet::new();
    let mut first = true;

    while !nodes.is_empty() {
        let corner = *nodes
            .iter()
            .find(|(_node, connections)| {
                connections.iter().map(|c| !removed_nodes.contains(c)).len() == 2
            })
            .unwrap()
            .0;

        dbg!(corner);

        grid[&cursor] = Some(corner);
        cursor.add_x(1);

        let mut current_node = corner;
        let mut new_line_nodes = HashSet::new();

        new_line_nodes.insert(corner);

        loop {
            println!("{grid}");

            let (edge_or_corner, connection_len) = {
                let node = nodes
                    .iter()
                    .map(|(node, connections)| {
                        (
                            node,
                            connections,
                            connections
                                .iter()
                                .filter(|c| !removed_nodes.contains(*c))
                                .collect::<HashSet<_>>(),
                        )
                    })
                    .find(|(_node, connections, cleaned_connections)| {
                        [2, 3].contains(&cleaned_connections.len())
                            && cleaned_connections.contains(&current_node)
                            && (first || connections.intersection(&line_nodes).count() != 0)
                    })
                    .unwrap();

                (*node.0, node.2.len())
            };

            line_nodes.insert(edge_or_corner);

            match connection_len {
                2 => {
                    grid[&cursor] = Some(edge_or_corner);
                    nodes.remove(&edge_or_corner);
                    cursor.set_x(0);
                    cursor.add_y(1);
                    break;
                }
                3 => {
                    // dbg!(&cursor);
                    dbg!(nodes.len());
                    *grid.get_mut(&cursor).unwrap() = Some(edge_or_corner);
                    nodes.remove(&edge_or_corner);
                    current_node = edge_or_corner;
                    cursor.add_x(1);
                    continue;
                }
                _ => unreachable!(),
            }
        }

        nodes.remove(&corner);
        removed_nodes.extend(line_nodes.clone());
        line_nodes = new_line_nodes;
        first = false;
    }

    0.into()
}
