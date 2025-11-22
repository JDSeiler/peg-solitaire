//! Coordinates
//!
//! Defines the coordinate system for the game board and provides the necessary functionality
//! for converting between coordinate formats.
//!
//! The board is stored as a single u64, where individual digits of the binary representation
//! represent cells on the board. However, for computing what moves are possible on the game
//! board, it is much easier to use a 2-dimensional row-column system. This module provides
//! the necessary functionality for converting between these two formats.

use crate::movement::{Axis, Displacement};

/// Computes the row that the board cell with index `idx` is a member of.
pub fn row_of_idx(idx: usize) -> usize {
    // Rather inelegant but should be pretty fast

    let mut j: usize = 0;
    let mut r: usize = 0;
    let mut cells_per_row: usize = 1;
    let mut cells_left_in_row: usize = 1;

    // We count along until we reach the target index
    while j < idx {
        // Every time we move a space, we're consuming a cell in this row
        j += 1;
        cells_left_in_row -= 1;

        // If we're out of cells, then we've gone through an entire row.
        if cells_left_in_row == 0 {
            cells_per_row += 1;
            cells_left_in_row = cells_per_row;
            r += 1;
        }
    }
    r
}

/*
Examples of row offset.
It's just the triangular numbers.

0  | 0
1  | 0 0
3  | 0 0 0
6  | 0 0 0 0
10 | 0 0 0 0 0
*/

static TRIANGULAR_NUMS: &[usize] = &[0, 1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 66];

/// The row_offset of a row is the number of elements you need to skip
/// in the triangular board before the specified row begins.
pub fn row_offset(r: usize) -> usize {
    // A generic implementation is:
    // (0..=r).sum()
    // But for *speed* I'm using a lookup table. We're never getting over 10 rows anyway because
    // anything larger doesn't fit in a u64, so this is fine.
    TRIANGULAR_NUMS[r]
}

#[derive(Eq, PartialEq, Debug, Copy, Clone)]
pub struct Coordinate {
    r: usize,
    c: usize,
}

impl Coordinate {
    /// Creates a new Coordinate. If `col` exceeds `row`, the Coordinate is invalid
    /// and None is returned.
    pub fn new(row: usize, col: usize) -> Option<Coordinate> {
        if col <= row {
            Some(Coordinate { r: row, c: col })
        } else {
            None
        }
    }

    /// Special version of the constructor that lets us create and bound a coordinate in
    /// one function call. This is necessary because checked_displace is always paired with
    /// a `bound` call, and so doing it all in one shot will be faster.
    pub fn bounded_new(row: usize, col: usize, board_rows: u8) -> Option<Coordinate> {
        if col <= row && row < board_rows.into() && col < board_rows.into() {
            Some(Coordinate { r: row, c: col })
        } else {
            None
        }
    }

    /// Returns a new Coordinate that is the result of applying the provided Displacement.
    /// If applying the displacement creates an invalid Coordinate (for example, one with negative
    /// row and column values), then None is returned.
    pub fn checked_displace(&self, displacement: Displacement, board_rows: u8) -> Option<Coordinate> {
        match displacement.axis {
            Axis::X => {
                if let Some(new_col) = self.c.checked_add_signed(displacement.magnitude) {
                    return Coordinate::bounded_new(self.r, new_col, board_rows);
                }
                None
            }
            Axis::Y => {
                if let Some(new_row) = self.r.checked_add_signed(displacement.magnitude) {
                    return Coordinate::bounded_new(new_row, self.c, board_rows);
                }
                None
            }
            Axis::H => {
                let r = self.r.checked_add_signed(displacement.magnitude)?;
                let c = self.c.checked_add_signed(displacement.magnitude)?;

                Coordinate::bounded_new(r, c, board_rows)
            }
        }
    }

    /// If this Coordinate is within bounds for a board with the specified number of rows,
    /// returns Some(self), otherwise, returns None.
    pub fn bound(self, board_rows: u8) -> Option<Coordinate> {
        if self.r < board_rows.into() && self.c < board_rows.into() {
            return Some(self);
        }
        None
    }
}

impl From<Coordinate> for usize {
    fn from(c: Coordinate) -> usize {
        row_offset(c.r) + c.c
    }
}

impl From<usize> for Coordinate {
    fn from(idx: usize) -> Coordinate {
        let r = row_of_idx(idx);
        let prior_elements = row_offset(r);
        let c = idx - prior_elements;

        Coordinate { r, c }
    }
}

#[test]
fn coordinate_conversions() {
    assert_eq!(Coordinate::from(0), Coordinate { r: 0, c: 0 });
    assert_eq!(Coordinate::from(1), Coordinate { r: 1, c: 0 });
    assert_eq!(Coordinate::from(2), Coordinate { r: 1, c: 1 });
    assert_eq!(Coordinate::from(3), Coordinate { r: 2, c: 0 });
    assert_eq!(Coordinate::from(4), Coordinate { r: 2, c: 1 });
    assert_eq!(Coordinate::from(5), Coordinate { r: 2, c: 2 });
    assert_eq!(Coordinate::from(6), Coordinate { r: 3, c: 0 });
    assert_eq!(Coordinate::from(7), Coordinate { r: 3, c: 1 });
    assert_eq!(Coordinate::from(8), Coordinate { r: 3, c: 2 });
    assert_eq!(Coordinate::from(9), Coordinate { r: 3, c: 3 });
    assert_eq!(Coordinate::from(10), Coordinate { r: 4, c: 0 });
    assert_eq!(Coordinate::from(11), Coordinate { r: 4, c: 1 });
    assert_eq!(Coordinate::from(12), Coordinate { r: 4, c: 2 });
    assert_eq!(Coordinate::from(13), Coordinate { r: 4, c: 3 });
    assert_eq!(Coordinate::from(14), Coordinate { r: 4, c: 4 });

    assert_eq!(usize::from(Coordinate::new(0, 0).unwrap()), 0);
    assert_eq!(usize::from(Coordinate::new(1, 0).unwrap()), 1);
    assert_eq!(usize::from(Coordinate::new(1, 1).unwrap()), 2);
    assert_eq!(usize::from(Coordinate::new(2, 0).unwrap()), 3);
    assert_eq!(usize::from(Coordinate::new(2, 1).unwrap()), 4);
    assert_eq!(usize::from(Coordinate::new(2, 2).unwrap()), 5);
    assert_eq!(usize::from(Coordinate::new(3, 0).unwrap()), 6);
    assert_eq!(usize::from(Coordinate::new(3, 1).unwrap()), 7);
    assert_eq!(usize::from(Coordinate::new(3, 2).unwrap()), 8);
    assert_eq!(usize::from(Coordinate::new(3, 3).unwrap()), 9);
    assert_eq!(usize::from(Coordinate::new(4, 0).unwrap()), 10);
    assert_eq!(usize::from(Coordinate::new(4, 1).unwrap()), 11);
    assert_eq!(usize::from(Coordinate::new(4, 2).unwrap()), 12);
    assert_eq!(usize::from(Coordinate::new(4, 3).unwrap()), 13);
    assert_eq!(usize::from(Coordinate::new(4, 4).unwrap()), 14);
}

#[test]
fn test_row_offset() {
    assert_eq!(row_offset(0), 0);
    assert_eq!(row_offset(1), 1);
    assert_eq!(row_offset(2), 3);
    assert_eq!(row_offset(3), 6);
    assert_eq!(row_offset(4), 10);
}

#[test]
fn test_row_of_idx() {
    assert_eq!(row_of_idx(0), 0);
    assert_eq!(row_of_idx(1), 1);
    assert_eq!(row_of_idx(2), 1);
    assert_eq!(row_of_idx(3), 2);
    assert_eq!(row_of_idx(4), 2);
    assert_eq!(row_of_idx(5), 2);
    assert_eq!(row_of_idx(6), 3);
    assert_eq!(row_of_idx(7), 3);
    assert_eq!(row_of_idx(8), 3);
    assert_eq!(row_of_idx(9), 3);
    assert_eq!(row_of_idx(10), 4);
    assert_eq!(row_of_idx(11), 4);
    assert_eq!(row_of_idx(12), 4);
    assert_eq!(row_of_idx(13), 4);
    assert_eq!(row_of_idx(14), 4);
}
