//! Movement
//!
//! Defines the notion of relative movement on the game board through the Displacement struct as
//! well as specific movements through the Move struct.

use crate::coordinate::Coordinate;

#[derive(Debug, Copy, Clone)]
pub enum Axis {
    X, // left-right
    Y, // up-down
    H, // along the hypotenuse
}

#[derive(Debug, Copy, Clone)]
pub enum Direction {
    Positive,
    Negative,
}

#[derive(Debug, Copy, Clone)]
pub struct Displacement {
    pub axis: Axis,
    pub magnitude: isize,
}

// TODO: This function takes up a lot of time in the flamegraph and I'm not sure why.
// Inlining it seems to help.
// I *did* try a change where the displacements were bundled into `all_moves` and then
// passed to `move_valid`, meaning that it's a memory lookup instead of a function call.
// The performance gain was minimal and it made the code a lot less clear, so I reverted it.
#[inline(always)]
/// For a given axis and direction, returns two Displacements that point at the
/// cell to be jumped over and the cell to be jumped into, respectively.
pub fn displacements_to_check(axis: Axis, dir: Direction) -> (Displacement, Displacement) {
    // The board itself handles moving along a particular axis, so all we need to do
    // is assign the magnitudes based on the move direction.
    match dir {
        Direction::Positive => (
            Displacement { axis, magnitude: 1 },
            Displacement { axis, magnitude: 2 },
        ),
        Direction::Negative => (
            Displacement {
                axis,
                magnitude: -1,
            },
            Displacement {
                axis,
                magnitude: -2,
            },
        ),
    }
}

pub struct Move {
    pub source: Coordinate,
    pub over: Coordinate,
    pub dest: Coordinate,
}

pub fn all_moves() -> Vec<(Axis, Direction)> {
    let mut moves = Vec::new();
    let axes = [Axis::X, Axis::Y, Axis::H];
    let dirs = [Direction::Positive, Direction::Negative];

    for axe in axes {
        for dir in dirs {
            moves.push((axe, dir));
        }
    }
    moves
}
