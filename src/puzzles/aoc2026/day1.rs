/*
** src/puzzles/aoc2026/day1.rs
*/

use crate::types::{Counter, Solution};

pub fn solve(input: String) -> Solution {
    let mut solution = Solution::new();
    // All of the crates, tanks, boxes, and bins are labeled with the ID number of the type of
    // thing they contain; the Elves have found a list of each container ID for you to reference.
    let id_counter = input
        .split('\n')
        .map(|id| id.parse::<u32>().unwrap())
        .collect::<Counter<_>>();

    // Part A: What do you get if you multiply together the three IDs which appear most often?
    let most_often = id_counter
        .sorted_decreasing()
        .take(3)
        .map(|(&id, _)| id)
        .product::<u32>();
    solution.set_part_a(most_often);

    // Part B: What do you get if you multiply together the three IDs which appear least often?
    let least_often = id_counter
        .sorted_increasing()
        .take(3)
        .map(|(&id, _)| id)
        .product::<u32>();
    solution.set_part_b(least_often);

    solution
}
