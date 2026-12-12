/*
** src/types/maze.rs
*/

use super::Grid;

use std::cmp::Ordering;
use std::collections::BinaryHeap;

pub type Maze = Grid<char>;

impl Maze {
    pub fn create(width: usize, height: usize) -> Self {
        let inner = vec![vec!['.'; width]; height];
        Self {
            width,
            height,
            inner,
        }
    }

    pub fn is_wall(&self, i: usize, j: usize) -> bool {
        self.get(i, j) == &'#'
    }

    pub fn distance_matrix(&self, start: (usize, usize)) -> Grid<usize> {
        let mut distances = Grid::from(vec![vec![usize::MAX; self.width]; self.height]);
        let mut heap = BinaryHeap::new();

        distances.set(start.0, start.1, 0);
        heap.push(SearchState {
            position: start,
            cost: 0,
        });

        while let Some(SearchState {
            position: (i, j),
            cost,
        }) = heap.pop()
        {
            let distance = distances.get(i, j);
            if *distance < cost {
                continue;
            }
            for (ii, jj) in self.neighbors(i, j) {
                if self.is_wall(ii, jj) {
                    continue;
                }
                let next_distance = distances.get_mut(ii, jj);
                if *next_distance > cost + 1 {
                    *next_distance = cost + 1;
                    heap.push(SearchState {
                        position: (ii, jj),
                        cost: cost + 1,
                    });
                }
            }
        }
        distances
    }

    #[allow(unused)]
    pub fn to_csv(&self) -> String {
        let mut rows = Vec::with_capacity(self.height);
        for i in 0..self.height {
            let row = self
                .iter_row(i)
                .map(|c| c.to_string())
                .collect::<Vec<_>>()
                .join(",");
            rows.push(row);
        }
        rows.join("\n")
    }
}

#[derive(Clone, Eq, PartialEq)]
pub struct SearchState {
    position: (usize, usize),
    cost: usize,
}

impl Ord for SearchState {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}

impl PartialOrd for SearchState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
