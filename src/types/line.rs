/*
** src/types/line.rs
*/

use super::Point;
use crate::utils;

use anyhow::Error;
use nalgebra::{Matrix2, Vector2};

use std::cmp;

#[derive(Clone, Eq, Hash, PartialEq)]
pub struct Line {
    pub p0: Point,
    pub p1: Point,
    pub slope: Option<i64>,
    pub y_intercept: Option<i64>,
}

impl Line {
    pub fn new(p0: Point, p1: Point) -> Self {
        let slope = if p0.x == p1.x {
            None
        } else {
            let lp = cmp::min_by_key(p0, p1, |p| p.x);
            let rp = if lp == p0 { p1 } else { p0 };
            Some((rp.y - lp.y) / (rp.x - lp.x))
        };
        let y_intercept = if p0.x == p1.x {
            None
        } else {
            Some(p0.y - (p0.x * slope.unwrap()))
        };
        Self {
            p0,
            p1,
            slope,
            y_intercept,
        }
    }

    pub fn is_horizontal(&self) -> bool {
        self.p0.y == self.p1.y
    }

    pub fn is_vertical(&self) -> bool {
        self.p0.x == self.p1.x
    }

    pub fn x_min(&self) -> i64 {
        cmp::min(self.p0.x, self.p1.x)
    }

    pub fn x_max(&self) -> i64 {
        cmp::max(self.p0.x, self.p1.x)
    }

    pub fn y_min(&self) -> i64 {
        cmp::min(self.p0.y, self.p1.y)
    }

    pub fn y_max(&self) -> i64 {
        cmp::max(self.p0.y, self.p1.y)
    }

    pub fn contains_point(&self, p: &Point) -> bool {
        if self.is_vertical() {
            p.x == self.p0.x && (self.y_min()..=self.y_max()).contains(&p.y)
        } else {
            p.y == (self.slope.unwrap() * p.x) + self.y_intercept.unwrap()
                && (self.x_min()..=self.x_max()).contains(&p.x)
                && (self.y_min()..=self.y_max()).contains(&p.y)
        }
    }

    fn has_intersection(a: &Self, b: &Self) -> bool {
        // Note: the below does not cover scenarios when an endpoint is the intersection
        a.contains_point(&b.p0) || a.contains_point(&b.p1)
            || b.contains_point(&a.p0) || b.contains_point(&a.p1)
        // See https://bryceboe.com/2006/10/23/line-segment-intersection-algorithm/
        // Lines A and B intersect if and only if points A0 and A1 are separated by segment B0-B1
        // and points B0 and B1 are separated by segment A0-A1 then: if A0 and A1 are separated by
        // segment B0-B1 then A0-B0-B1 and A1-B0-B1 should have opposite orientation; i.e. either
        // A0-B0-B1 or A1-B0-B1 is counter-clockwise but NOT both
            || Point::ccw(&a.p0, &b.p0, &b.p1)
            != Point::ccw(&a.p1, &b.p0, &b.p1)
            && Point::ccw(&a.p0, &a.p1, &b.p0)
                != Point::ccw(&a.p0, &a.p1, &b.p1)
    }

    pub fn intersection(a: &Self, b: &Self) -> Option<Point> {
        if Self::has_intersection(a, b) {
            // Solve the system of equations
            let ma = a.slope? as f64;
            let mb = b.slope? as f64;
            let mat = Matrix2::new(-ma, 1.0, -mb, 1.0);
            let vec = Vector2::new(a.y_intercept? as f64, b.y_intercept? as f64);
            let sol = mat.try_inverse()? * vec;
            let x = sol[0];
            let y = sol[1];
            if x.fract() == 0.0 && y.fract() == 0.0 {
                return Some(Point::new(x.round() as i64, y.round() as i64));
            }
        }
        None
    }
}

impl TryFrom<&str> for Line {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Error> {
        if let Some((p0_str, p1_str)) = utils::split(value, " -> ") {
            let p0 = Point::try_from(p0_str)?;
            let p1 = Point::try_from(p1_str)?;
            Result::Ok(Self::new(p0, p1))
        } else {
            Result::Err(Error::msg("missing separator"))
        }
    }
}

impl std::fmt::Display for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}->{}", self.p0, self.p1))
    }
}
