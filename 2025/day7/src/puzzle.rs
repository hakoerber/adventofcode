use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Manifold {
    rows: Vec<Line>,
}

#[derive(Debug, Clone)]
pub struct Line {
    splitters: Vec<usize>,
}

#[derive(Debug, Clone)]
pub struct Input {
    start: usize,
    manifold: Manifold,
}

pub fn parse(input: &str) -> Input {
    let lines = input.lines().collect::<Vec<&str>>();

    let start = lines.first().unwrap().find('S').unwrap();

    Input {
        start,
        manifold: Manifold {
            rows: lines
                .into_iter()
                .skip(1)
                .map(|line| Line {
                    splitters: line
                        .chars()
                        .enumerate()
                        .filter(|(_i, c)| *c == '^')
                        .map(|(i, _c)| i)
                        .collect(),
                })
                .collect::<Vec<Line>>(),
        },
    }
}

fn split_count(input: &Input) -> usize {
    let mut beams = vec![input.start];
    let mut split_count: usize = 0;
    for line in &input.manifold.rows {
        for splitter in &line.splitters {
            if beams.contains(splitter) {
                let left_beam = splitter - 1;
                if !beams.contains(&left_beam) {
                    beams.push(left_beam);
                }

                let right_beam = splitter + 1;
                if !beams.contains(&right_beam) {
                    beams.push(right_beam);
                }

                split_count += 1;
                let i = beams.iter().position(|i| i == splitter).unwrap();
                beams.remove(i);
            }
        }
    }
    split_count
}

pub fn part_1(input: &Input) -> crate::Output {
    split_count(input).into()
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Position {
    row: usize,
    index: usize,
}

fn paths_from_position(
    acc: &mut HashMap<Position, usize>,
    manifold: &Manifold,
    position: Position,
) -> usize {
    if position.row == manifold.rows.len() {
        1
    } else {
        match acc.get(&position) {
            Some(paths) => *paths,
            None => {
                let paths = if manifold.rows[position.row]
                    .splitters
                    .contains(&position.index)
                {
                    paths_from_position(
                        acc,
                        manifold,
                        Position {
                            row: position.row + 1,
                            index: position.index + 1,
                        },
                    ) + paths_from_position(
                        acc,
                        manifold,
                        Position {
                            row: position.row + 1,
                            index: position.index - 1,
                        },
                    )
                } else {
                    paths_from_position(
                        acc,
                        manifold,
                        Position {
                            row: position.row + 1,
                            index: position.index,
                        },
                    )
                };
                acc.insert(position, paths);
                paths
            }
        }
    }
}

pub fn part_2(input: &Input) -> crate::Output {
    let start = Position {
        row: 0,
        index: input.start,
    };

    paths_from_position(&mut HashMap::new(), &input.manifold, start).into()
}

#[cfg(test)]
pub const EXAMPLE_RESULTS: [Option<crate::Output>; 2] =
    [Some(crate::Output::Int(21)), Some(crate::Output::Int(40))];
