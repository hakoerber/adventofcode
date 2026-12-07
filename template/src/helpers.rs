#![allow(dead_code)]

use std::{fmt::Display, iter, ops::Range};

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
    fn squared_distance(&self) -> usize {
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
    fn squared_distance(&self) -> usize {
        usize::try_from(
            (isize::try_from(self.a.x).unwrap() - isize::try_from(self.b.x).unwrap()).pow(2)
                + (isize::try_from(self.a.y).unwrap() - isize::try_from(self.b.y).unwrap()).pow(2)
                + (isize::try_from(self.a.z).unwrap() - isize::try_from(self.b.z).unwrap()).pow(2),
        )
        .unwrap()
    }
}

#[derive(Debug, Clone)]
pub struct PointCloud(Vec<Point>);

impl PointCloud {
    pub fn from(v: Vec<Point>) -> Self {
        Self(v)
    }

    pub fn count(&self) -> usize {
        self.0.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Point> {
        self.0.iter()
    }

    pub fn into_iter(self) -> impl Iterator<Item = Point> {
        self.0.into_iter()
    }

    pub fn extend(&mut self, other: Self) {
        self.0.extend(other.0);
    }

    pub fn contains(&self, point: &Point) -> bool {
        self.0.iter().any(|p| p == point)
    }

    pub fn into_bool_grid(self) -> Grid<bool> {
        let mut points = self.0;
        points.sort_by_key(|p| (p.y, p.x));
        let min_x = points.iter().map(|p| p.x).min().unwrap();
        let min_y = points.iter().map(|p| p.y).min().unwrap();
        let max_x = points.iter().map(|p| p.x).max().unwrap();
        let max_y = points.iter().map(|p| p.y).max().unwrap();

        let mut points = points.into_iter();
        let mut next = points.next();
        let mut v = Vec::new();
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if next.as_ref().is_some_and(|p| *p == Point { x, y }) {
                    v.push(true);
                    next = points.next();
                } else {
                    v.push(false);
                }
            }
        }
        Grid {
            inner: v,
            width: max_x - min_x + 1,
        }
    }

    fn shortest_lines(&self) -> Vec<Line> {
        let mut lines: Vec<Line> = vec![];

        for i in 0..self.0.len() {
            for j in (i + 1)..self.0.len() {
                lines.push(Line {
                    a: self.0[i].clone(),
                    b: self.0[j].clone(),
                });
            }
        }

        // no square root necessary, as only ordering is required an no correct values
        lines.sort_by_key(|path| path.squared_distance());

        lines
    }
}

#[derive(Debug, Clone)]
pub struct PointCloud3D(Vec<Point3D>);

impl PointCloud3D {
    pub fn from(v: Vec<Point3D>) -> Self {
        Self(v)
    }

    pub fn count(&self) -> usize {
        self.0.len()
    }

    pub fn shortest_lines(&self) -> Vec<Line3D> {
        let mut lines: Vec<Line3D> = vec![];

        for i in 0..self.0.len() {
            for j in (i + 1)..self.0.len() {
                lines.push(Line3D {
                    a: self.0[i].clone(),
                    b: self.0[j].clone(),
                });
            }
        }

        // no square root necessary, as only ordering is required an no correct values
        lines.sort_by_key(|path| path.squared_distance());

        lines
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
pub struct Grid<T> {
    inner: Vec<T>,
    width: usize,
}

impl<T> std::iter::FromIterator<Vec<T>> for Grid<T> {
    fn from_iter<I: IntoIterator<Item = Vec<T>>>(iter: I) -> Self {
        let mut iter = iter.into_iter();
        let mut r = iter.next().unwrap();
        let width = r.len();
        for v in iter {
            assert_eq!(v.len(), width, "width differs between vecs");
            r.extend(v);
        }
        Self { inner: r, width }
    }
}

#[derive(Debug, Clone)]
pub struct GridRow<'a, T> {
    pub cells: &'a [T],
    pub y: usize,
}

impl<'a, T> GridRow<'a, T>
where
    T: Copy,
{
    pub fn points(&'a self) -> impl Iterator<Item = (Point, T)> + use<'a, T> {
        self.cells
            .iter()
            .enumerate()
            .map(|(x, cell)| (Point { y: self.y, x }, *cell))
    }
}

#[derive(Debug)]
pub struct GridRowMut<'a, T> {
    pub cells: &'a mut [T],
    pub y: usize,
}

impl<'a, T> GridRowMut<'a, T> {
    pub fn points_mut(&'a mut self) -> impl Iterator<Item = (Point, &'a mut T)> + use<'a, T> {
        self.cells
            .iter_mut()
            .enumerate()
            .map(|(x, cell)| (Point { y: self.y, x }, cell))
    }
}

#[derive(Debug, Clone)]
pub struct GridCol<T> {
    pub cells: Vec<T>,
    pub x: usize,
}

impl<T> GridCol<T>
where
    T: Copy,
{
    pub fn iter(&self) -> impl Iterator<Item = T> {
        self.cells.iter().copied()
    }

    pub fn points(&self) -> impl Iterator<Item = (Point, T)> + use<'_, T> {
        self.cells
            .iter()
            .enumerate()
            .map(|(y, cell)| (Point { y, x: self.x }, *cell))
    }
}

impl<T> Grid<T> {
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn area(&self) -> Area {
        Area {
            x: self.width,
            y: self.height(),
        }
    }

    pub fn transform<U>(self, f: impl FnMut(T) -> U) -> Grid<U> {
        Grid {
            inner: self.inner.into_iter().map(f).collect(),
            width: self.width,
        }
    }

    pub fn flat_transform<const W: usize, U>(&self, f: impl FnMut(&T) -> [U; W]) -> Grid<U> {
        Grid {
            inner: self.inner.iter().flat_map(f).collect(),
            width: self.width * W,
        }
    }

    pub fn height(&self) -> usize {
        self.inner.len() / self.width
    }

    pub fn rows_mut(&mut self) -> impl Iterator<Item = GridRowMut<'_, T>> {
        self.inner
            .chunks_mut(self.width)
            .enumerate()
            .map(|(y, cells)| GridRowMut { cells, y })
    }

    pub fn rows(&self) -> impl Iterator<Item = GridRow<'_, T>> {
        self.inner
            .chunks(self.width)
            .enumerate()
            .map(|(y, cells)| GridRow { cells, y })
    }

    pub fn contains(&self, point: &Point) -> bool {
        point.y < self.height() && point.x < self.width()
    }

    pub fn get(&self, point: &Point) -> Option<&T> {
        if self.contains(point) {
            Some(&self.inner[point.y * self.width + point.x])
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, point: &Point) -> Option<&mut T> {
        if self.contains(point) {
            Some(&mut self.inner[point.y * self.width + point.x])
        } else {
            None
        }
    }

    pub fn neighbors_of<'a>(&'a self, point: &Point) -> impl Iterator<Item = GridPoint<'a, T>> {
        let mut v = Vec::new();
        for point in point.neighbors() {
            if let Some(value) = self.get(&point) {
                v.push(GridPoint { value, point });
            }
        }
        v.into_iter()
    }

    pub fn adjacents_of<'a>(&'a self, point: &Point) -> impl Iterator<Item = GridPoint<'a, T>> {
        let mut v = Vec::new();
        for point in point.adjacents() {
            if let Some(value) = self.get(&point) {
                v.push(GridPoint { value, point });
            }
        }
        v.into_iter()
    }

    pub fn iter(&self) -> impl Iterator<Item = GridPoint<'_, T>> {
        GridIterRef {
            point: Point { x: 0, y: 0 },
            grid: self,
        }
    }

    pub fn filter_points<F>(&self, f: F) -> impl Iterator<Item = Point>
    where
        F: Fn(&T) -> bool,
    {
        self.iter()
            .filter_map(move |elem| f(elem.value).then_some(elem.point))
    }

    pub fn subgrid(&self, x: Range<usize>, y: Range<usize>) -> Grid<&T> {
        assert!(x.end <= self.width() + 1);
        assert!(y.end <= self.height() + 1);

        self.rows()
            .skip(y.start)
            .map(|row| {
                row.cells
                    .iter()
                    .skip(x.start)
                    .take(x.end - x.start)
                    .collect::<Vec<&T>>()
            })
            .take(y.end - y.start)
            .collect::<Grid<&T>>()
    }

    pub fn subgrid_rectangle(&self, rectangle: &Rectangle) -> Grid<&T> {
        let (x, y) = rectangle.ranges();
        self.subgrid(x, y)
    }
}

pub trait DisplayCell {
    fn symbol(&self) -> Option<char>;
}

impl DisplayCell for bool {
    fn symbol(&self) -> Option<char> {
        match self {
            true => Some('x'),
            false => None,
        }
    }
}

impl<T> Display for Grid<T>
where
    T: DisplayCell,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let height = self.height();
        for (i, line) in self.rows().enumerate() {
            for cell in line.cells {
                write!(f, "{}", cell.symbol().unwrap_or(' '))?;
            }
            if i < height - 1 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct GridPoint<'a, T> {
    pub value: &'a T,
    pub point: Point,
}

#[derive(Debug)]
pub struct GridPointOwned<T> {
    pub value: T,
    pub point: Point,
}

impl<T> Grid<T>
where
    T: Copy,
{
    pub fn iter_copy(&self) -> impl Iterator<Item = GridPointOwned<T>> {
        GridIterCopy {
            point: Point { x: 0, y: 0 },
            grid: self,
        }
    }

    pub fn filter_points_copy<F>(&self, f: F) -> impl Iterator<Item = Point>
    where
        F: Fn(T) -> bool,
    {
        self.iter_copy()
            .filter_map(move |elem| f(elem.value).then_some(elem.point))
    }

    pub fn neighbors_of_copy(&self, point: &Point) -> impl Iterator<Item = GridPointOwned<T>> {
        let mut v = Vec::new();
        for point in point.neighbors() {
            if let Some(value) = self.get(&point) {
                v.push(GridPointOwned {
                    value: *value,
                    point,
                });
            }
        }
        v.into_iter()
    }

    pub fn adjacents_of_copy(&self, point: &Point) -> impl Iterator<Item = GridPointOwned<T>> {
        let mut v = Vec::new();
        for point in point.adjacents() {
            if let Some(value) = self.get(&point) {
                v.push(GridPointOwned {
                    value: *value,
                    point,
                });
            }
        }
        v.into_iter()
    }

    pub fn cols(&self) -> impl Iterator<Item = GridCol<T>> + use<'_, T> {
        (0..self.width()).map(|x| GridCol {
            x,
            cells: self
                .inner
                .iter()
                .skip(x)
                .step_by(self.width())
                .copied()
                .collect(),
        })
    }

    pub fn subgrid_copy(&self, x: Range<usize>, y: Range<usize>) -> Self {
        assert!(x.end <= self.width() + 1);
        assert!(y.end <= self.height() + 1);

        self.rows()
            .skip(y.start)
            .map(|row| {
                row.cells
                    .iter()
                    .copied()
                    .skip(x.start)
                    .take(x.end - x.start)
                    .collect::<Vec<T>>()
            })
            .take(y.end - y.start)
            .collect::<Self>()
    }

    pub fn subgrid_rectangle_copy(&self, rectangle: &Rectangle) -> Self {
        let (x, y) = rectangle.ranges();
        self.subgrid_copy(x, y)
    }

    pub fn subgrid_rectangle_copy_iter(&self, rectangle: &Rectangle) -> impl Iterator<Item = T> {
        let (x, y) = rectangle.ranges();

        assert!(x.end <= self.width() + 1);
        assert!(y.end <= self.height() + 1);

        self.rows()
            .skip(y.start)
            .flat_map(move |row| {
                row.cells
                    .iter()
                    .copied()
                    .skip(x.start)
                    .take(x.end - x.start)
            })
            .take((y.end - y.start) * (x.end - x.start))
    }

    pub fn filled(value: T, width: usize, height: usize) -> Self {
        Self {
            inner: vec![value; width * height],
            width,
        }
    }

    pub fn mark_path(&mut self, path: &impl RectangularPath, with: T) {
        for line in path.lines() {
            for point in line.points() {
                self[&point] = with;
            }
        }
    }

    pub fn fill_inside_path(&mut self, path: &impl RectangularPath, with: T) {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Direction {
            Above,
            Below,
        }

        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Mark {
            Inside,
            Outside,
        }

        impl Mark {
            fn flip(self) -> Self {
                match self {
                    Self::Inside => Self::Outside,
                    Self::Outside => Self::Inside,
                }
            }
        }

        enum State {
            OnLine {
                previous_mark: Mark,
                initial_direction: Direction,
                last_direction: Option<Direction>,
            },
            Clear {
                current_mark: Mark,
            },
        }

        enum Shape {
            S,
            U,
        }

        for (i, mut row) in self.rows_mut().enumerate() {
            let mut state = State::Clear {
                current_mark: Mark::Outside,
            };

            let points: Vec<Point> = path
                .lines()
                .iter()
                .flat_map(|line| line.points())
                .filter(|point| point.y == i)
                .collect();

            for (point, cell) in row.points_mut() {
                if points.contains(&point) {
                    *cell = with;

                    let has_above = match point.add(&Vector { x: 0, y: -1 }) {
                        Some(point) => path.contains(&point),
                        None => false,
                    };
                    let has_below = match point.add(&Vector { x: 0, y: 1 }) {
                        Some(point) => path.contains(&point),
                        None => false,
                    };

                    match state {
                        State::OnLine {
                            previous_mark: _,
                            initial_direction: _,
                            ref mut last_direction,
                        } => {
                            // we are *still* on a complex line, need to remember a potential direction
                            match (has_above, has_below) {
                                (true, true) => {
                                    panic!("path error, junction ┫ at {point}")
                                }
                                (true, false) => {
                                    assert!(last_direction.is_none());
                                    *last_direction = Some(Direction::Above);
                                }
                                (false, true) => {
                                    assert!(last_direction.is_none());
                                    *last_direction = Some(Direction::Below);
                                }
                                (false, false) => {
                                    // horizontal line, nothing to do
                                }
                            }
                        }
                        State::Clear { current_mark } => {
                            match (has_above, has_below) {
                                // simple straight line
                                (true, true) => {
                                    state = State::Clear {
                                        current_mark: current_mark.flip(),
                                    };
                                }

                                // start of a complex line. we need to remember where the line "came from"
                                (true, false) => {
                                    state = State::OnLine {
                                        initial_direction: Direction::Above,
                                        last_direction: None,
                                        previous_mark: current_mark,
                                    };
                                }
                                (false, true) => {
                                    state = State::OnLine {
                                        initial_direction: Direction::Below,
                                        last_direction: None,
                                        previous_mark: current_mark,
                                    };
                                }
                                (false, false) => {
                                    todo!("path error, dangling line from the right at {point}")
                                }
                            }
                        }
                    }
                } else {
                    match state {
                        State::OnLine {
                            previous_mark,
                            initial_direction,
                            last_direction,
                        } => {
                            let Some(last_direction) = last_direction else {
                                panic!("dangling line from the left at {point}");
                            };

                            // end of a complex line, figure out whether S or U shape
                            let shape = if initial_direction == last_direction {
                                Shape::U
                            } else {
                                Shape::S
                            };

                            let mark = match shape {
                                Shape::S => previous_mark.flip(),
                                Shape::U => previous_mark,
                            };

                            if mark == Mark::Inside {
                                *cell = with;
                            }

                            state = State::Clear { current_mark: mark }
                        }
                        State::Clear { current_mark } => {
                            if current_mark == Mark::Inside {
                                *cell = with;
                            }
                        }
                    }
                }
            }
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

impl<T> Grid<T>
where
    T: From<char>,
{
    pub fn from_str(input: &str) -> Self {
        input
            .lines()
            .map(|line| line.chars().map(|c| c.into()).collect())
            .collect()
    }
}

impl<T> Grid<T> {
    pub fn from_str_with<F: Fn(char) -> T + Copy>(input: &str, f: F) -> Self {
        input
            .lines()
            .map(|line| line.chars().map(f).collect())
            .collect()
    }
}

impl Grid<u8> {
    pub fn from_str_as_digits(input: &str) -> Self {
        Self::from_str_with(input, |c| u8::try_from(c.to_digit(10).unwrap()).unwrap())
    }
}

impl<T> std::ops::Index<&Point> for Grid<T> {
    type Output = T;

    fn index(&self, index: &Point) -> &Self::Output {
        self.get(index).unwrap()
    }
}

impl<T> std::ops::IndexMut<&Point> for Grid<T> {
    fn index_mut(&mut self, index: &Point) -> &mut Self::Output {
        self.get_mut(index).unwrap()
    }
}

pub struct GridIterCopy<'a, T> {
    point: Point,
    grid: &'a Grid<T>,
}

impl<T> Iterator for GridIterCopy<'_, T>
where
    T: Copy,
{
    type Item = GridPointOwned<T>;

    fn next(&mut self) -> Option<Self::Item> {
        assert!(self.point.y <= self.grid.height());
        let elem = self.grid.get(&self.point).map(|e| GridPointOwned {
            point: self.point.clone(),
            value: *e,
        });

        if self.point.x == self.grid.width() - 1 {
            self.point = Point {
                x: 0,
                y: self.point.y + 1,
            }
        } else {
            self.point = Point {
                x: self.point.x + 1,
                y: self.point.y,
            }
        }

        elem
    }
}

pub struct GridIterRef<'a, T> {
    point: Point,
    grid: &'a Grid<T>,
}

impl<'a, T> Iterator for GridIterRef<'a, T> {
    type Item = GridPoint<'a, T>;

    fn next(&mut self) -> Option<Self::Item> {
        assert!(self.point.y <= self.grid.height());
        let elem = self.grid.get(&self.point).map(|e| GridPoint {
            point: self.point.clone(),
            value: e,
        });

        if self.point.x == self.grid.width() - 1 {
            self.point = Point {
                x: 0,
                y: self.point.y + 1,
            }
        } else {
            self.point = Point {
                x: self.point.x + 1,
                y: self.point.y,
            }
        }

        elem
    }
}

impl<T> IntoIterator for Grid<T> {
    type Item = (Point, T);

    type IntoIter = std::vec::IntoIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        todo!()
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
            usize::min(a.x, b.x)..(usize::max(a.x, b.x) + 1),
            usize::min(a.y, b.y)..(usize::max(a.y, b.y) + 1),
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
            .chain(iter::once(RectangularLine(Line {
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

pub fn parse_into_fields<T, const LEN: usize, const SEP: char>(input: &str) -> [T; LEN]
where
    T: Copy + std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Debug,
{
    let split = input.split(SEP).collect::<Vec<&str>>();
    assert_eq!(split.len(), LEN, "field count did not match");
    split
        .into_iter()
        .map(|e| e.parse::<T>().unwrap())
        .collect::<Vec<T>>()
        .as_slice()
        .try_into()
        .unwrap()
}

pub fn parse_into_vec<T, const SEP: char>(input: &str) -> Vec<T>
where
    T: Copy + std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Debug,
{
    input
        .split(SEP)
        .map(|e| e.parse::<T>().unwrap())
        .collect::<Vec<T>>()
}

pub fn subgrids<T, U>(grid: &[U], size_y: usize, size_x: usize) -> Vec<Vec<&[T]>>
where
    T: Copy,
    U: AsRef<[T]>,
{
    let mut subgrids = Vec::new();
    for y in 0..=(grid.len() - size_y) {
        for x in 0..=(grid[y].as_ref().len() - size_x) {
            subgrids.push(
                grid[y..(y + size_y)]
                    .iter()
                    .map(|line| &line.as_ref()[x..(x + size_x)])
                    .collect::<Vec<_>>(),
            );
        }
    }

    subgrids
}

pub fn iter_grid<'a, T, U>(grid: &'a [U]) -> impl Iterator<Item = (usize, usize)> + use<'a, T, U>
where
    U: AsRef<[T]>,
    T: PartialEq<T> + Copy + 'a,
{
    grid.iter().enumerate().flat_map(|(y, line)| {
        line.as_ref()
            .iter()
            .enumerate()
            .map(move |(x, _elem)| (y, x))
    })
}

pub fn number_of_digits(num: usize) -> u32 {
    num.ilog10() + 1
}

pub fn unique<T>(v: impl Iterator<Item = T>) -> Vec<T>
where
    T: PartialEq<T> + Clone,
{
    let mut result = Vec::new();
    for elem in v {
        if !result.contains(&elem) {
            result.push(elem);
        }
    }
    result
}

pub fn whole_div(a: isize, b: isize) -> Option<isize> {
    if b == 0 || a % b != 0 {
        None
    } else {
        Some(a / b)
    }
}

#[macro_export]
macro_rules! char_elements {
    (name: $ident:ident, derive: ( $( $derives:ident ),+ ), container: $container:ident, container_derive: ( $( $container_derives:ident ),+ ), { $( $name:ident => $char:literal ),+ $(,)?}) => {
        #[derive($( $derives ),+)]
        enum $ident {
            $( $name ),+
        }

        impl ::std::fmt::Display for $ident {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(
                    f,
                    "{}",
                    match self {
                        $( Self::$name => $char ),+
                    }
                )
            }
        }

        impl ::std::convert::TryFrom<char> for $ident {
            type Error = !;

            fn try_from(value: char) -> Result<Self, Self::Error> {
                match value {
                    $( $char => Ok(Self::$name) ),+,
                    other => panic!("invalid input {other}"),
                }
            }
        }

        #[derive($( $container_derives ),+)]
        struct $container(Vec<$ident>);

    };
}
