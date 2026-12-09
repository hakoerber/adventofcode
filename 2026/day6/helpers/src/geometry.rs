use std::{fmt::Display, range::Range};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point {
    pub x: usize,
    pub y: usize,
}

impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point3D {
    pub x: usize,
    pub y: usize,
    pub z: usize,
}

impl Display for Point3D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{},{}", self.x, self.y, self.z)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub a: Point,
    pub b: Point,
}

impl Display for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}-{}", self.a, self.b)
    }
}

impl Line {
    pub(crate) fn squared_distance(&self) -> usize {
        usize::try_from(
            (isize::try_from(self.a.x).unwrap() - isize::try_from(self.b.x).unwrap()).pow(2)
                + (isize::try_from(self.a.y).unwrap() - isize::try_from(self.b.y).unwrap()).pow(2),
        )
        .unwrap()
    }
}

pub struct RectangularLine(Line);

impl Display for RectangularLine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl RectangularLine {
    pub fn points(&self) -> Vec<Point> {
        if self.0.a.x == self.0.b.x {
            (usize::min(self.0.a.y, self.0.b.y)..=usize::max(self.0.a.y, self.0.b.y))
                .map(|y| Point { x: self.0.a.x, y })
                .collect()
        } else {
            (usize::min(self.0.a.x, self.0.b.x)..=usize::max(self.0.a.x, self.0.b.x))
                .map(|x| Point { x, y: self.0.a.y })
                .collect()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line3D {
    pub a: Point3D,
    pub b: Point3D,
}

impl Line3D {
    pub(crate) fn squared_distance(&self) -> usize {
        usize::try_from(
            (isize::try_from(self.a.x).unwrap() - isize::try_from(self.b.x).unwrap()).pow(2)
                + (isize::try_from(self.a.y).unwrap() - isize::try_from(self.b.y).unwrap()).pow(2)
                + (isize::try_from(self.a.z).unwrap() - isize::try_from(self.b.z).unwrap()).pow(2),
        )
        .unwrap()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vector {
    pub x: isize,
    pub y: isize,
}

impl Vector {
    pub fn rev(&self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }

    pub fn mul(&self, m: isize) -> Self {
        Self {
            x: self.x * m,
            y: self.y * m,
        }
    }
}

impl Point {
    pub fn add(&self, v: &Vector) -> Option<Self> {
        Some(Self {
            x: usize::try_from(isize::try_from(self.x).unwrap().checked_add(v.x).unwrap()).ok()?,
            y: usize::try_from(isize::try_from(self.y).unwrap().checked_add(v.y).unwrap()).ok()?,
        })
    }

    pub fn add_x(&mut self, x: usize) {
        self.x = self.x.checked_add(x).unwrap();
    }

    pub fn add_y(&mut self, y: usize) {
        self.y = self.y.checked_add(y).unwrap();
    }

    pub fn set_x(&mut self, x: usize) {
        self.x = x;
    }

    pub fn set_y(&mut self, y: usize) {
        self.y = y;
    }

    pub fn vector_to(&self, p: &Self) -> Vector {
        Vector {
            x: isize::try_from(p.x).unwrap() - isize::try_from(self.x).unwrap(),
            y: isize::try_from(p.y).unwrap() - isize::try_from(self.y).unwrap(),
        }
    }

    pub fn neighbors(&self) -> impl Iterator<Item = Self> {
        self.all_neighbors().flatten()
    }

    pub fn all_neighbors(&self) -> impl Iterator<Item = Option<Self>> {
        let mut v = Vec::new();
        for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            v.push(self.add(&Vector { x, y }));
        }
        v.into_iter()
    }

    pub fn adjacents(&self) -> impl Iterator<Item = Self> {
        self.all_adjacents().flatten()
    }

    pub fn all_adjacents(&self) -> impl Iterator<Item = Option<Self>> {
        let mut v = Vec::new();
        for x in -1..=1 {
            for y in -1..=1 {
                if (x, y) != (0, 0) {
                    v.push(self.add(&Vector { x, y }));
                }
            }
        }
        v.into_iter()
    }
}

#[derive(Debug, Clone)]
pub struct Path(pub Vec<Point>);

impl Display for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, point) in self.0.iter().enumerate() {
            write!(f, "({point})")?;
            if i != self.0.len() - 1 {
                write!(f, " -> ")?;
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct Area {
    pub x: usize,
    pub y: usize,
}

impl Display for Area {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}", self.x, self.y)
    }
}

pub struct Rectangle {
    pub a: Point,
    pub b: Point,
}

impl Rectangle {
    pub fn area(&self) -> usize {
        let (a, b) = (&self.a, &self.b);
        (usize::max(a.x, b.x) - usize::min(a.x, b.x) + 1)
            * (usize::max(a.y, b.y) - usize::min(a.y, b.y) + 1)
    }

    pub fn ranges(&self) -> (Range<usize>, Range<usize>) {
        let (a, b) = (&self.a, &self.b);
        (
            Range::from(usize::min(a.x, b.x)..(usize::max(a.x, b.x) + 1)),
            Range::from(usize::min(a.y, b.y)..(usize::max(a.y, b.y) + 1)),
        )
    }
}

pub struct ClosedPathRectangular(Vec<Point>);

impl ClosedPathRectangular {
    pub fn from_vec(value: Vec<Point>) -> Self {
        assert!(
            value
                .windows(2)
                .all(|p| p[0].x == p[1].x || p[0].y == p[1].y)
        );
        Self(value)
    }

    pub fn area(&self) -> Area {
        Area {
            x: self.0.iter().map(|p| p.x).max().unwrap(),
            y: self.0.iter().map(|p| p.y).max().unwrap(),
        }
    }
}

pub trait RectangularPath {
    fn lines(&self) -> Vec<RectangularLine>;

    fn contains(&self, point: &Point) -> bool {
        self.lines()
            .iter()
            .any(|line| line.points().iter().any(|p| p == point))
    }
}

impl RectangularPath for ClosedPathRectangular {
    fn lines(&self) -> Vec<RectangularLine> {
        self.0
            .windows(2)
            .map(|p| {
                RectangularLine(Line {
                    a: p[0].clone(),
                    b: p[1].clone(),
                })
            })
            .chain(std::iter::once(RectangularLine(Line {
                a: self.0.last().unwrap().clone(),
                b: self.0[0].clone(),
            })))
            .collect()
    }
}

impl Display for ClosedPathRectangular {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, point) in self.0.iter().enumerate() {
            write!(f, "({point})")?;
            if i != self.0.len() - 1 {
                write!(f, " -> ")?;
            }
        }
        Ok(())
    }
}
