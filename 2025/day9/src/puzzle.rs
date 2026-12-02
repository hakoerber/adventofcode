use crate::helpers::{ClosedPathRectangular, DisplayCell, Grid, Point, Rectangle};

#[derive(Debug, Clone)]
pub struct Input {
    points: Vec<Point>,
}

pub fn parse(input: &str) -> Input {
    Input {
        points: input
            .lines()
            .map(|line| {
                let (x, y) = line.split_once(',').unwrap();
                Point {
                    x: x.parse::<usize>().unwrap(),
                    y: y.parse::<usize>().unwrap(),
                }
            })
            .collect(),
    }
}

pub fn part_1(input: &Input) -> crate::Output {
    fn area(a: &Point, b: &Point) -> Option<usize> {
        if a.x > b.x && a.y > b.y {
            Some((a.x - b.x + 1) * (a.y - b.y + 1))
        } else {
            None
        }
    }

    input
        .points
        .iter()
        .flat_map(move |a| input.points.iter().cloned().map(move |b| (a.clone(), b)))
        .filter_map(|(a, b)| area(&a, &b))
        .max()
        .expect("must not be empty")
        .into()
}

pub fn part_2(input: &Input) -> crate::Output {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum State {
        Occupied,
        Free,
    }

    impl DisplayCell for State {
        fn symbol(&self) -> Option<char> {
            match self {
                Self::Free => None,
                Self::Occupied => Some('x'),
            }
        }
    }

    let path = ClosedPathRectangular::from_vec(input.points.clone());

    let path_area = path.area();

    let mut grid = Grid::<State>::filled(State::Free, path_area.x + 1, path_area.y + 1);

    grid.fill_inside_path(&path, State::Occupied);

    let mut rectangles: Vec<Rectangle> = vec![];
    for i in 0..input.points.len() {
        for j in (i + 1)..input.points.len() {
            rectangles.push(Rectangle {
                a: input.points[i].clone(),
                b: input.points[j].clone(),
            });
        }
    }

    let mut rectangles: Vec<(Rectangle, usize)> = rectangles
        .into_iter()
        .map(|rectangle| {
            let area = rectangle.area();
            (rectangle, area)
        })
        .collect();

    rectangles.sort_by_key(|(_r, area)| *area);
    rectangles.reverse();

    for (rectangle, area) in rectangles {
        if grid
            .subgrid_rectangle_copy_iter(&rectangle)
            .all(|value| value == State::Occupied)
        {
            return area.into();
        }
    }

    panic!("no rectangle fits")
}

#[cfg(test)]
pub const EXAMPLE_RESULTS: [Option<crate::Output>; 2] =
    [Some(crate::Output::Int(50)), Some(crate::Output::Int(24))];
