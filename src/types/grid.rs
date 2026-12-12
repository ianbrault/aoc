/*
** src/types/grid.rs
*/

use super::{Direction, Point};

pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    pub inner: Vec<Vec<T>>,
}

impl<T> Grid<T> {
    pub fn new(width: usize, height: usize) -> Self
    where
        T: Clone + Default,
    {
        let inner = vec![vec![T::default(); width]; height];
        Self {
            width,
            height,
            inner,
        }
    }

    pub fn distance(from: (usize, usize), to: (usize, usize)) -> usize {
        let (ai, aj) = from;
        let (bi, bj) = to;
        let di = (bi as i64 - ai as i64).unsigned_abs();
        let dj = (bj as i64 - aj as i64).unsigned_abs();
        (di + dj) as usize
    }

    pub fn get(&self, i: usize, j: usize) -> &T {
        let row = self.inner.get(i).unwrap_or_else(|| {
            panic!(
                "Grid::get: index out of bounds: i: {}: size: {}x{}",
                i, self.width, self.height
            )
        });
        row.get(j).unwrap_or_else(|| {
            panic!(
                "Grid::get: index out of bounds: j: {}: size: {}x{}",
                j, self.width, self.height
            )
        })
    }

    pub fn get_mut(&mut self, i: usize, j: usize) -> &mut T {
        let row = self.inner.get_mut(i).unwrap_or_else(|| {
            panic!(
                "Grid::get_mut: index out of bounds: i: {}: size: {}x{}",
                i, self.width, self.height
            )
        });
        row.get_mut(j).unwrap_or_else(|| {
            panic!(
                "Grid::get_mut: index out of bounds: j: {}: size: {}x{}",
                j, self.width, self.height
            )
        })
    }

    pub fn set(&mut self, i: usize, j: usize, value: T) {
        let row = self.inner.get_mut(i).unwrap_or_else(|| {
            panic!(
                "Grid::set: index out of bounds: i: {}: size: {}x{}",
                i, self.width, self.height
            )
        });
        let col = row.get_mut(j).unwrap_or_else(|| {
            panic!(
                "Grid::set: index out of bounds: j: {}: size: {}x{}",
                j, self.width, self.height
            )
        });
        *col = value;
    }

    pub fn neighbor(&self, i: usize, j: usize, direction: Direction) -> Option<(usize, usize)> {
        let (di, dj) = direction.grid_delta();
        let point = Point::new_for_grid(i, j) + Point::new(di, dj);
        if point.x >= 0
            && point.y >= 0
            && point.x < self.height as i64
            && point.y < self.width as i64
        {
            Some((point.x as usize, point.y as usize))
        } else {
            None
        }
    }

    pub fn neighbors(&self, i: usize, j: usize) -> Vec<(usize, usize)> {
        Direction::cardinal()
            .filter_map(|direction| self.neighbor(i, j, direction))
            .collect::<Vec<_>>()
    }

    pub fn neighbors_with_diagonal(&self, i: usize, j: usize) -> Vec<(usize, usize)> {
        Direction::all_cases()
            .filter_map(|direction| self.neighbor(i, j, direction))
            .collect::<Vec<_>>()
    }

    pub fn iter_row(&self, i: usize) -> impl Iterator<Item = &T> {
        self.inner[i].iter()
    }

    pub fn iter_col(&self, j: usize) -> impl Iterator<Item = &T> {
        (0..self.height).map(move |i| &self.inner[i][j])
    }

    pub fn iter_grid(&self) -> impl Iterator<Item = (usize, usize, &T)> {
        self.inner
            .iter()
            .enumerate()
            .flat_map(|(i, row)| row.iter().enumerate().map(move |(j, item)| (i, j, item)))
    }

    pub fn iter_grid_mut(&mut self) -> impl Iterator<Item = (usize, usize, &mut T)> {
        self.inner.iter_mut().enumerate().flat_map(|(i, row)| {
            row.iter_mut()
                .enumerate()
                .map(move |(j, item)| (i, j, item))
        })
    }

    pub fn find(&self, element: &T) -> Option<(usize, usize)>
    where
        T: PartialEq,
    {
        for (i, j, x) in self.iter_grid() {
            if x == element {
                return Some((i, j));
            }
        }
        None
    }

    pub fn find_with<P>(&self, predicate: P) -> Option<(usize, usize)>
    where
        P: Fn(&T) -> bool,
    {
        for (i, j, x) in self.iter_grid() {
            if predicate(x) {
                return Some((i, j));
            }
        }
        None
    }

    pub fn find_all(&self, element: &T) -> Vec<(usize, usize)>
    where
        T: PartialEq,
    {
        let mut indices = Vec::new();
        for (i, j, x) in self.iter_grid() {
            if x == element {
                indices.push((i, j));
            }
        }
        indices
    }

    pub fn find_all_with<P>(&self, predicate: P) -> Vec<(usize, usize)>
    where
        P: Fn(&T) -> bool,
    {
        let mut indices = Vec::new();
        for (i, j, x) in self.iter_grid() {
            if predicate(x) {
                indices.push((i, j));
            }
        }
        indices
    }
}

impl<T> Clone for Grid<T>
where
    T: Clone,
{
    fn clone(&self) -> Self {
        Self {
            width: self.width,
            height: self.height,
            inner: self.inner.clone(),
        }
    }
}

impl<I, T> FromIterator<I> for Grid<T>
where
    I: Iterator<Item = T>,
    T: Clone,
{
    fn from_iter<J>(iter: J) -> Self
    where
        J: IntoIterator<Item = I>,
    {
        let inner = iter
            .into_iter()
            .map(|inner| inner.collect::<Vec<_>>())
            .collect::<Vec<_>>();
        let height = inner.len();
        let width = inner[0].len();
        Self {
            width,
            height,
            inner,
        }
    }
}

impl<T> From<Vec<Vec<T>>> for Grid<T>
where
    T: Clone,
{
    fn from(value: Vec<Vec<T>>) -> Self {
        let height = value.len();
        let width = value[0].len();
        Self {
            width,
            height,
            inner: value,
        }
    }
}

impl From<String> for Grid<char> {
    fn from(value: String) -> Self {
        value.split('\n').map(|line| line.chars()).collect()
    }
}

impl std::fmt::Display for Grid<char> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, j, c) in self.iter_grid() {
            if j == 0 && i > 0 {
                writeln!(f)?;
            }
            write!(f, "{}", c)?;
        }
        writeln!(f)
    }
}
