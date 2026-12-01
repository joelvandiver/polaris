use std::marker::PhantomData;

use super::analytic::Point;

/// Identifies an object in a scene by
/// its position in constuction order.
pub struct ConstructionIdx(usize);

/// TODO: Consider `Branch` for `which`.
/// TODO: Consider using NaturalNumber.

// /// Represents a step in a geometric construction.
// /// Objects refer to earlier objects by id.
// /// Only points hold coordinates.
// pub enum Construction {
//     Point(Point),
//     Line {
//         through: [ConstructionIdx; 2],
//     },
//     Circle {
//         center: ConstructionIdx,
//         through: ConstructionIdx,
//     },
//     Intersection {
//         of: [ConstructionIdx; 2],
//         /// Constructions can intersect multiple times;
//         /// `which` reprsents which one.
//         which: usize,
//     },
// }

pub struct Idx<S> {
    index: usize,
    sort: PhantomData<S>,
}

pub enum Intersection {
    First,
    Second,
}

pub enum PointStep {
    Free(Point),
    LineLine {
        lines: [Idx<LineStep>; 2],
    },
    LineCircle {
        line: Idx<LineStep>,
        circle: Idx<CircleStep>,
        branch: Intersection,
    },
    CircleCircle {
        circles: [Idx<CircleStep>; 2],
        branch: Intersection,
    },
}

pub enum LineStep {
    Through([Idx<PointStep>; 2]),
}

pub enum CircleStep {
    CenterThrough {
        center: Idx<PointStep>,
        through: Idx<PointStep>,
    },
}

enum Step {
    Point(PointStep),
    Line(LineStep),
    Circle(CircleStep),
}

#[derive(Default)]
pub struct Construction {
    steps: Vec<Step>,
}

impl Construction {
    pub fn point(&mut self, step: PointStep) -> Idx<PointStep> {
        self.push(Step::Point(step))
    }

    pub fn line(&mut self, step: LineStep) -> Idx<LineStep> {
        self.push(Step::Line(step))
    }

    pub fn circle(&mut self, step: CircleStep) -> Idx<CircleStep> {
        self.push(Step::Circle(step))
    }

    fn push<S>(&mut self, step: Step) -> Idx<S> {
        self.steps.push(step);
        Idx {
            index: self.steps.len() - 1,
            sort: PhantomData,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::arbitrary::any_with;

    use super::*;

    fn euclid_i_1() {
        let mut construction = Construction::default();
        let a = construction.point(PointStep::Free(Point { x: 0.0, y: 0.0 }));
        let b = construction.point(PointStep::Free(Point { x: 4.0, y: 0.0 }));
        let ca = construction.circle(CircleStep::CenterThrough {
            center: a,
            through: b,
        });
        let cb = construction.circle(CircleStep::CenterThrough {
            center: b,
            through: a,
        });
        let c = construction.point(PointStep::CircleCircle {
            circles: [ca, cb],
            branch: Intersection::First,
        });

        assert_eq!(c.index, 4);
        assert_eq!(construction.steps.len(), 5);
    }
}
