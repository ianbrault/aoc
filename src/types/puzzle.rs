/*
** src/types/puzzle.rs
*/

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub struct Puzzle {
    pub year: usize,
    pub day: usize,
}

impl Puzzle {
    pub fn new(year: usize, day: usize) -> Self {
        Self { year, day }
    }
}

impl std::fmt::Display for Puzzle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AOC {} puzzle {}", self.year, self.day)
    }
}

pub enum Answer {
    Int(i64),
    UInt(u64),
    String(String),
}

impl From<i32> for Answer {
    fn from(n: i32) -> Self {
        Self::Int(n as i64)
    }
}

impl From<i64> for Answer {
    fn from(n: i64) -> Self {
        Self::Int(n)
    }
}

impl From<&i64> for Answer {
    fn from(n: &i64) -> Self {
        Self::Int(*n)
    }
}

impl From<u32> for Answer {
    fn from(n: u32) -> Self {
        Self::UInt(n as u64)
    }
}

impl From<u64> for Answer {
    fn from(n: u64) -> Self {
        Self::UInt(n)
    }
}

impl From<&u64> for Answer {
    fn from(n: &u64) -> Self {
        Self::UInt(*n)
    }
}

impl From<usize> for Answer {
    fn from(n: usize) -> Self {
        Self::UInt(n as u64)
    }
}

impl From<&usize> for Answer {
    fn from(n: &usize) -> Self {
        Self::UInt(*n as u64)
    }
}

impl From<String> for Answer {
    fn from(n: String) -> Self {
        Self::String(n)
    }
}

impl std::fmt::Display for Answer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::Int(x) => write!(f, "{}", x),
            Self::UInt(x) => write!(f, "{}", x),
            Self::String(x) => write!(f, "{}", x),
        }
    }
}

#[derive(Default)]
pub struct Solution {
    pub part_a: Option<Answer>,
    pub part_b: Option<Answer>,
}

impl Solution {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_part_a<T>(&mut self, answer: T)
    where
        T: Into<Answer>,
    {
        self.part_a = Some(answer.into());
    }

    pub fn set_part_b<T>(&mut self, answer: T)
    where
        T: Into<Answer>,
    {
        self.part_b = Some(answer.into());
    }

    pub fn maybe_set_part_a<T>(&mut self, answer: Option<T>)
    where
        T: Into<Answer>,
    {
        self.part_a = answer.map(|x| x.into());
    }

    #[allow(unused)]
    pub fn maybe_set_part_b<T>(&mut self, answer: Option<T>)
    where
        T: Into<Answer>,
    {
        self.part_b = answer.map(|x| x.into());
    }
}
