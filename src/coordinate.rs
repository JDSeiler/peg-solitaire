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

/// The row_offset of a row is the number of elements you need to skip
/// in the triangular board before the specified row begins.
pub fn row_offset(r: usize) -> usize {
    (0..=r).sum()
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

    /// Converts this Coordinate to its corresponding cell index. The index is given by numbering
    /// the cells on the board top to bottom, left to right, starting with 0.
    pub fn to_idx(self) -> usize {
        row_offset(self.r) + self.c
    }

    /// Returns a new Coordinate that is the result of applying the provided Displacement.
    /// If applying the displacement creates an invalid Coordinate (for example, one with negative
    /// row and column values), then None is returned.
    pub fn checked_displace(&self, displacement: Displacement) -> Option<Coordinate> {
        match displacement.axis {
            Axis::X => self
                .c
                .checked_add_signed(displacement.magnitude)
                .and_then(|new_col| Coordinate::new(self.r, new_col)),
            Axis::Y => self
                .r
                .checked_add_signed(displacement.magnitude)
                .and_then(|new_row| Coordinate::new(new_row, self.c)),
            Axis::H => {
                let new_row = self.r.checked_add_signed(displacement.magnitude);
                let new_col = self.c.checked_add_signed(displacement.magnitude);

                new_row
                    .zip(new_col)
                    .and_then(|(r, c)| Coordinate::new(r, c))
            }
        }
    }

    /// If this Coordinate is within bounds for a board with the specified number of rows,
    /// returns Some(self), otherwise, returns None.
    pub fn bound(self, board_rows: usize) -> Option<Coordinate> {
        if self.r < board_rows && self.c < board_rows {
            return Some(self);
        }
        None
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

    assert_eq!(Coordinate::new(0, 0).unwrap().to_idx(), 0);
    assert_eq!(Coordinate::new(1, 0).unwrap().to_idx(), 1);
    assert_eq!(Coordinate::new(1, 1).unwrap().to_idx(), 2);
    assert_eq!(Coordinate::new(2, 0).unwrap().to_idx(), 3);
    assert_eq!(Coordinate::new(2, 1).unwrap().to_idx(), 4);
    assert_eq!(Coordinate::new(2, 2).unwrap().to_idx(), 5);
    assert_eq!(Coordinate::new(3, 0).unwrap().to_idx(), 6);
    assert_eq!(Coordinate::new(3, 1).unwrap().to_idx(), 7);
    assert_eq!(Coordinate::new(3, 2).unwrap().to_idx(), 8);
    assert_eq!(Coordinate::new(3, 3).unwrap().to_idx(), 9);
    assert_eq!(Coordinate::new(4, 0).unwrap().to_idx(), 10);
    assert_eq!(Coordinate::new(4, 1).unwrap().to_idx(), 11);
    assert_eq!(Coordinate::new(4, 2).unwrap().to_idx(), 12);
    assert_eq!(Coordinate::new(4, 3).unwrap().to_idx(), 13);
    assert_eq!(Coordinate::new(4, 4).unwrap().to_idx(), 14);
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
