use std::fmt::Display;

use crate::helpers::{Point3D, PointCloud3D};

#[derive(Debug, Clone)]
pub struct Input {
    junctions: PointCloud3D,
}

pub fn parse(input: &str) -> Input {
    Input {
        junctions: PointCloud3D::from(
            input
                .lines()
                .map(|line| {
                    let coords: [usize; 3] = line
                        .split(',')
                        .map(|s| s.parse::<usize>().unwrap())
                        .collect::<Vec<usize>>()
                        .try_into()
                        .unwrap();

                    Point3D {
                        x: coords[0],
                        y: coords[1],
                        z: coords[2],
                    }
                })
                .collect(),
        ),
    }
}

#[derive(Debug)]
struct Circuit {
    points: Vec<Point3D>,
}

impl Display for Circuit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, point) in self.points.iter().enumerate() {
            write!(f, "{point}")?;
            if i != self.points.len() - 1 {
                write!(f, " | ")?;
            }
        }
        Ok(())
    }
}

pub fn part_1(input: &Input) -> crate::Output {
    const CONNECTION_ATTEMPTS: usize = if cfg!(test) { 10 } else { 1000 };

    let shortest_lines = input.junctions.shortest_lines();

    let mut circuits: Vec<Circuit> = vec![];

    for path in shortest_lines.iter().take(CONNECTION_ATTEMPTS) {
        let mut existing_circuits = circuits
            .iter_mut()
            .filter(|circuit| circuit.points.contains(&path.a) || circuit.points.contains(&path.b))
            .collect::<Vec<&mut Circuit>>();

        match existing_circuits.len() {
            0 => {
                circuits.push(Circuit {
                    points: vec![path.a.clone(), path.b.clone()],
                });
            }
            1 => {
                let circuit = existing_circuits.get_mut(0).unwrap();
                if !circuit.points.contains(&path.a) {
                    circuit.points.push(path.a.clone());
                }
                if !circuit.points.contains(&path.b) {
                    circuit.points.push(path.b.clone());
                }
            }
            2 => {
                let (a, b) = existing_circuits.split_at_mut(1);

                a[0].points.extend_from_slice(&b[0].points[..]);
                b[0].points.truncate(0);
            }
            _ => unreachable!(),
        }
    }

    let mut sizes: Vec<usize> = circuits
        .iter()
        .map(|circuit| circuit.points.len())
        .collect();

    sizes.sort_unstable();
    sizes.reverse();

    sizes.into_iter().take(3).product::<usize>().into()
}

pub fn part_2(input: &Input) -> crate::Output {
    let shortest_paths = input.junctions.shortest_lines();

    let junction_count = input.junctions.count();

    let mut circuits: Vec<Circuit> = vec![];

    let mut iter = shortest_paths.iter();
    let last_connection = loop {
        let path = iter.next().unwrap();
        let mut existing_circuits = circuits
            .iter_mut()
            .filter(|circuit| circuit.points.contains(&path.a) || circuit.points.contains(&path.b))
            .collect::<Vec<&mut Circuit>>();

        match existing_circuits.len() {
            0 => {
                circuits.push(Circuit {
                    points: vec![path.a.clone(), path.b.clone()],
                });
            }
            1 => {
                let circuit = existing_circuits.get_mut(0).unwrap();
                if !circuit.points.contains(&path.a) {
                    circuit.points.push(path.a.clone());
                }
                if !circuit.points.contains(&path.b) {
                    circuit.points.push(path.b.clone());
                }
            }
            2 => {
                let (a, b) = existing_circuits.split_at_mut(1);

                a[0].points.extend_from_slice(&b[0].points[..]);
                b[0].points.truncate(0);
            }
            _ => unreachable!(),
        }

        if circuits.iter().any(|c| c.points.len() == junction_count) {
            break path;
        }
    };

    (last_connection.a.x * last_connection.b.x).into()
}

#[cfg(test)]
pub const EXAMPLE_RESULTS: [Option<crate::Output>; 2] = [
    Some(crate::Output::Int(40)),
    Some(crate::Output::Int(25272)),
];
