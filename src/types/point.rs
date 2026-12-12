/*
** src/types/point.rs
*/

use crate::utils;

use anyhow::Error;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    pub fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    pub fn origin() -> Self {
        Self::new(0, 0)
    }

    pub fn new_for_grid(i: usize, j: usize) -> Self {
        Self {
            x: i as i64,
            y: j as i64,
        }
    }

    pub fn reflect_x(&self, x: i64) -> Self {
        let dx = self.x - x;
        Self::new(x - dx, self.y)
    }

    pub fn reflect_y(&self, y: i64) -> Self {
        let dy = self.y - y;
        Self::new(self.x, y - dy)
    }

    pub fn manhattan_distance(a: Self, b: Self) -> i64 {
        let dx = a.x - b.x;
        let dy = a.y - b.y;
        dx.abs() + dy.abs()
    }

    pub fn ccw(a: &Point, b: &Point, c: &Point) -> bool {
        // Are the 3 points listed in counter-clockwise order?
        // If the slope of the line AB is less than the slope of the line AC
        (c.y - a.y) * (b.x - a.x) > (b.y - a.y) * (c.x - a.x)
    }
}

impl std::ops::Add for Point {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl std::ops::Sub for Point {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}

impl TryFrom<&str> for Point {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if let Some((x_str, y_str)) = utils::split(value, ",") {
            let x = x_str.parse::<i64>()?;
            let y = y_str.parse::<i64>()?;
            Result::Ok(Self::new(x, y))
        } else {
            Result::Err(Error::msg("missing comma"))
        }
    }
}

#[derive(Debug)]
pub struct Point3D {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

impl Point3D {
    pub fn new(x: i64, y: i64, z: i64) -> Self {
        Self { x, y, z }
    }
}

impl std::fmt::Display for Point3D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{},{})", self.x, self.y, self.z)
    }
}

impl TryFrom<&str> for Point3D {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts = value.split(',').collect::<Vec<_>>();
        match parts.as_slice() {
            [x_str, y_str, z_str] => {
                let x = x_str.parse::<i64>()?;
                let y = y_str.parse::<i64>()?;
                let z = z_str.parse::<i64>()?;
                Result::Ok(Self::new(x, y, z))
            }
            _ => {
                Result::Err(Error::msg("invalid format"))
            }
        }
    }
}
