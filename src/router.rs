/*
** src/router.rs
*/

use crate::types::{Puzzle, Solution};

use std::collections::BTreeSet;

include!(env!("PUZZLE_ROUTER_PATH"));

pub fn iter_puzzles(year: Option<usize>, day: Option<usize>) -> impl Iterator<Item = Puzzle> {
    PUZZLES
        .iter()
        .cloned()
        .filter(move |&(y, d)| {
            if let Some(fy) = year {
                if let Some(fd) = day {
                    y == fy && d == fd
                } else {
                    y == fy
                }
            } else {
                true
            }
        })
        .map(|(y, d)| Puzzle::new(y, d))
}

pub fn iter_all_puzzles() -> impl Iterator<Item = Puzzle> {
    iter_puzzles(None, None)
}

pub fn iter_puzzle_years() -> impl Iterator<Item = usize> {
    PUZZLES
        .iter()
        .map(|&(year, _)| year)
        .collect::<BTreeSet<_>>()
        .into_iter()
}

pub fn get_solver(puzzle: Puzzle) -> fn(String) -> Solution {
    get_puzzle_solver(puzzle.year, puzzle.day)
}
