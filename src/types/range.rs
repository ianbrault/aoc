/*
** src/types/range.rs
*/

use std::cmp;
use std::ops::Sub;

#[derive(Clone, Debug)]
pub struct RangeInclusive<T>
where
    T: Clone + Copy + Ord + PartialOrd + Sub<Output = T>,
{
    pub start: T,
    pub end: T,
}

impl<T> RangeInclusive<T>
where
    T: Clone + Copy + Ord + PartialOrd + Sub<Output = T>,
{
    pub fn new(start: T, end: T) -> Self {
        Self { start, end }
    }

    pub fn contains(&self, value: &T) -> bool {
        value >= &self.start && value <= &self.end
    }

    pub fn size(&self) -> T {
        self.end - self.start
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        (other.start >= self.start && other.start <= self.end)
            || (other.end >= self.start && other.end <= self.end)
    }

    fn try_combine(&self, other: &Self) -> (Self, Option<Self>) {
        if self.overlaps(other) {
            let min = cmp::min(self.start, other.start);
            let max = cmp::max(self.end, other.end);
            (Self::new(min, max), None)
        } else {
            (self.clone(), Some(other.clone()))
        }
    }

    fn reduce_recursive(input: Vec<Self>, current: Self, index: usize, output: &mut Vec<Self>) {
        match &input[index..] {
            [] => {
                output.push(current);
            }
            [next, ..] => {
                let combination = current.try_combine(next);
                if let (range_a, Some(range_b)) = combination {
                    // Unsuccessful combination
                    output.push(range_a);
                    Self::reduce_recursive(input, range_b, index + 1, output)
                } else if let (range_a, None) = combination {
                    // Successful combination
                    Self::reduce_recursive(input, range_a, index + 1, output)
                } else {
                    unreachable!()
                }
            }
        }
    }

    pub fn reduce(mut ranges: Vec<Self>) -> Vec<Self> {
        let mut output = Vec::with_capacity(ranges.len());
        // Sort the ranges to start
        ranges.sort_by(|a, b| a.start.cmp(&b.start));
        if !ranges.is_empty() {
            let first = ranges[0].clone();
            Self::reduce_recursive(ranges, first, 1, &mut output);
        }
        output
    }
}
