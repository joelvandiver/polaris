use std::f64;

// TODO: Build geometry module
// TODO: Add slope of a Line
// TODO: Add length of a Segment
// TODO: Add midpoint of a Segment
// TODO: Add intersection of two Lines
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Find the distance between 2 points in the Euclidean plane.
pub fn distance(a: &Point, b: &Point) -> f64 {
    (b.x - a.x).hypot(b.y - a.y)
}

pub struct Line {
    pub point_1: Point,
    pub point_2: Point,
}

pub struct Segment {
    pub point_1: Point,
    pub point_2: Point,
}

/// Represents the possible intersections
/// between two curves.
pub enum Intersections {
    /// The curves do not intersect.
    None,
    /// The curves intersect at one point.
    One(Point),
    /// The curves intersect at two points.
    Two(Point, Point),
    /// The curves coincide and share all points.
    Infinite,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_exact_3_4_5() {
        let a = Point { x: 0.0, y: 0.0 };
        let b = Point { x: 3.0, y: 4.0 };
        assert_eq!(distance(&a, &b), 5.0);
    }

    #[test]
    fn distance_is_symmetric() {
        let a = Point { x: 1.5, y: -2.0 };
        let b = Point { x: -3.0, y: 0.25 };
        assert_eq!(distance(&a, &b), distance(&b, &a));
    }

    #[test]
    fn distance_float_tolerance() {
        let a = Point { x: 0.1, y: 0.2 };
        let b = Point { x: 0.4, y: 0.6 };
        // 0.3-0.4-0.5 triangle; exact equality would fail in f64
        assert!((distance(&a, &b) - 0.5).abs() < 1e-12);
    }

    #[test]
    fn distance_zero_for_same_point() {
        let a = Point { x: 7.0, y: -1.0 };
        assert_eq!(distance(&a, &a), 0.0);
    }
}
