/*
** src/types/counter.rs
*/

use std::collections::HashMap;
use std::hash::Hash;

pub struct Counter<T>
where
    T: Hash + Eq,
{
    counts: HashMap<T, usize>,
}

impl<T> Counter<T>
where
    T: Hash + Eq,
{
    pub fn new() -> Self {
        Self {
            counts: HashMap::new(),
        }
    }

    pub fn get(&self, element: T) -> usize {
        *self.counts.get(&element).unwrap_or(&0)
    }

    pub fn add(&mut self, element: T) {
        let entry = self.counts.entry(element).or_insert(0);
        *entry += 1;
    }

    pub fn add_many(&mut self, element: T, count: usize) {
        let entry = self.counts.entry(element).or_insert(0);
        *entry += count;
    }

    pub fn extend<I>(&mut self, iter: I)
    where
        I: Iterator<Item = T>,
    {
        for item in iter {
            self.add(item);
        }
    }

    pub fn remove(&mut self, element: T) -> Option<usize> {
        self.counts.remove(&element)
    }

    pub fn sorted_increasing(&self) -> impl Iterator<Item = (&T, usize)> {
        let mut paired_list = self.counts.iter().map(|(k, &v)| (k, v)).collect::<Vec<_>>();
        paired_list.sort_by_key(|&(_, v)| v);
        paired_list.into_iter()
    }

    pub fn sorted_decreasing(&self) -> impl Iterator<Item = (&T, usize)> {
        let mut paired_list = self.counts.iter().map(|(k, &v)| (k, v)).collect::<Vec<_>>();
        paired_list.sort_by_key(|&(_, v)| v);
        paired_list.into_iter().rev()
    }

    pub fn min(&self) -> usize {
        self.sorted_increasing()
            .nth(0)
            .map_or(0, |(_, count)| count)
    }

    pub fn max(&self) -> usize {
        self.sorted_decreasing()
            .nth(0)
            .map_or(0, |(_, count)| count)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&T, &usize)> {
        self.counts.iter()
    }
}

impl<T> FromIterator<T> for Counter<T>
where
    T: Hash + Eq,
{
    fn from_iter<I>(iter: I) -> Self
    where
        I: IntoIterator<Item = T>,
    {
        let mut counter = Self::new();
        for element in iter {
            counter.add(element);
        }
        counter
    }
}
