use std::collections::HashSet;
use crate::movement::{all_moves, displacements_to_check, Axis, Direction, Displacement, Move};

/// Computes the row that the board cell with index `idx` is a member of.
fn row_of_idx(idx: usize) -> usize {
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
fn row_offset(r: usize) -> usize {
    (0..=r).sum()
}

#[derive(Eq, PartialEq, Debug, Copy, Clone)]
pub struct Coordinate {
    r: usize,
    c: usize,
}

impl Coordinate {
    pub fn new(row: usize, col: usize) -> Option<Coordinate> {
        // TODO: Need to figure out a better way to constrain the board size
        if col <= row && (row < 5) && (col < 5) {
            Some(Coordinate {
                r: row,
                c: col
            })
        } else {
            None
        }
    }

    pub fn to_idx(&self) -> usize {
        row_offset(self.r) + self.c
    }

    pub fn checked_displace(&self, displacement: Displacement) -> Option<Coordinate> {
        match displacement.axis {
            Axis::X => {
                self.c
                    .checked_add_signed(displacement.magnitude)
                    .and_then(|new_col| {
                        Coordinate::new(self.r, new_col)
                    })
            }
            Axis::Y => {
                self.r
                    .checked_add_signed(displacement.magnitude)
                    .and_then(|new_row| {
                        Coordinate::new(new_row, self.c)
                    })
            }
            Axis::H => {
                let new_row = self.r.checked_add_signed(displacement.magnitude);
                let new_col = self.c.checked_add_signed(displacement.magnitude);

                new_row
                    .zip(new_col)
                    .and_then(|(r, c)| Coordinate::new(r, c))
            }
        }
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

// TODO: I need some notion of board size.
#[derive(Debug, Copy, Clone)]
pub struct Board(pub u64);

impl Board {
    /// Returns the number of pegs on the board.
    pub fn order(&self) -> u32 {
        self.0.count_ones()
    }

    pub fn id(&self) -> u64 {
        self.0
    }

    /// Overwrites the entire board.
    pub fn set(&mut self, new_state: u64) {
        self.0 = new_state;
    }

    pub fn move_valid<C: Into<Coordinate>>(&self, peg: C, axis: Axis, dir: Direction) -> Option<Move> {
        let c = peg.into();

        let (peg_at, empty_at) = displacements_to_check(axis, dir);

        let peg_at_coord = c.checked_displace(peg_at);
        let empty_at_coord = c.checked_displace(empty_at);

        peg_at_coord.zip(empty_at_coord).and_then(|(p, e)| {
            let has_peg_to_move = self.check_occupied(c);
            let has_peg_to_jump = self.check_occupied(p);
            let has_space_to_land = self.check_empty(e);

            if has_peg_to_move && has_peg_to_jump && has_space_to_land {
                return Some(Move {
                    source: c,
                    over: p,
                    dest: e,
                });
            }

            None
        })
    }

    pub fn apply_move(&self, m: Move) -> Board {
        let mut updated_board = Board(self.0);

        updated_board.clear_coordinate(m.source);
        updated_board.clear_coordinate(m.over);
        updated_board.set_coordinate(m.dest);

        updated_board
    }

    fn set_coordinate(&mut self, c: Coordinate) {
        let cell_digit = c.to_idx();
        // 000...1...000
        let mask: u64 = 1 << cell_digit;
        self.0 |= mask;
    }

    fn clear_coordinate(&mut self, c: Coordinate) {
        let cell_digit = c.to_idx();
        // 111...0...111
        let mask: u64 = !(1 << cell_digit);
        self.0 &= mask;
    }

    fn check_occupied(&self, c: Coordinate) -> bool {
        let cell_digit = c.to_idx();
        let mask: u64 = 1 << cell_digit;
        (self.0 & mask) != 0
    }

    fn check_empty(&self, c: Coordinate) -> bool {
        // Checking if a cell is empty is the same as flipping all the bits
        // in the board and then checking if that cell is occupied.
        let cell_digit = c.to_idx();
        let mask: u64 = 1 << cell_digit;
        (!self.0 & mask) != 0
    }
}

pub type GameGraph = Vec<(Board, Vec<Board>)>;

pub fn build_graph_from(start: Board) -> GameGraph {
    let all_moves = all_moves();
    let mut graph: GameGraph = Vec::new();
    let mut processed: HashSet<u64> = HashSet::new();
    let mut frontier: Vec<Board> = vec![start];

    while let Some(board) = frontier.pop() {
        if (processed.contains(&board.id())) { continue }

        let mut neighbors: Vec<Board> = Vec::new();
        let mut board_size = 15;
        for idx in 0..board_size {
            for (axis, dir) in all_moves.iter() {
                if let Some(m) = board.move_valid(idx, *axis, *dir) {
                    let n = board.apply_move(m);
                    neighbors.push(n)
                }
            }
        }
        processed.insert(board.id());

        graph.push((board, neighbors.clone()));
        for n in neighbors {
            frontier.push(n);
        }
    }

    graph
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

/*
Keeping this around for reference.
I'll need to add:
1. A notion of the size of the board.
2. An ability to iterate over the bits of the backing u64.
Before this can be implemented

impl Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let with_idx: Vec<(usize, &u8)> = self.cells.iter().enumerate().collect();
        let rows = with_idx.chunk_by(|(a, _), (b, _)| row_of_idx(*a) == row_of_idx(*b));
        let as_strings: Vec<String> = rows
            .map(|row| {
                let mut base = String::new();
                let mut chars: Vec<char> = row
                    .iter()
                    .map(|(_, v)| if **v == 0 { '0' } else { '1' })
                    .collect();
                for c in chars {
                    base.push(c);
                    base.push(' ');
                }
                base
            })
            .collect();
        Ok(for row_string in as_strings {
            write!(f, "{:^width$}\n", row_string, width = self.size * 2)?;
        })
    }
}
*/