//! Board
//!
//! Defines the game board

use crate::coordinate::{row_of_idx, Coordinate};
use crate::movement::{all_moves, displacements_to_check, Axis, Direction, Move};
use std::collections::HashSet;
use std::fmt::Display;

#[derive(Debug, Copy, Clone)]
pub struct Board {
    // Number of rows in the board
    pub rows: u8,
    // Number of cells in the board
    pub cells: u8,
    pub state: u64,
}

impl Board {
    pub fn new(rows: u8) -> Board {
        if rows > 10 {
            panic!("10 rows is the maximum board size that can be represented with a u64!");
        }
        // Technically speaking, we can overflow `cells` if we give a large enough value for
        // `rows`, but the game becomes computationally infeasible LONG before that's an issue.
        Board {
            rows,
            cells: (1..=rows).sum(),
            state: 0,
        }
    }

    /// Returns the number of pegs on the board.
    pub fn order(&self) -> u32 {
        self.state.count_ones()
    }

    /// Overwrites the entire board.
    pub fn set(&mut self, new_state: u64) {
        self.state = new_state;
    }

    pub fn move_valid(
        &self,
        c: Coordinate,
        axis: Axis,
        dir: Direction,
    ) -> Option<Move> {

        // First of all, we need to have a peg to move. We check this first
        // because we can shortcut a lot of work if we don't even have a
        // piece to move.
        if !self.check_occupied(c) {
            return None;
        }

        let (peg_at, empty_at) = displacements_to_check(axis, dir);

        let peg_at_coord = c.checked_displace(peg_at).and_then(|c| c.bound(self.rows));
        let empty_at_coord = c
            .checked_displace(empty_at)
            .and_then(|c| c.bound(self.rows));

        peg_at_coord.zip(empty_at_coord).and_then(|(p, e)| {
            let has_peg_to_jump = self.check_occupied(p);
            let has_space_to_land = self.check_empty(e);

            if has_peg_to_jump && has_space_to_land {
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
        let mut updated_board = *self;

        updated_board.clear_coordinate(m.source);
        updated_board.clear_coordinate(m.over);
        updated_board.set_coordinate(m.dest);

        updated_board
    }

    fn set_coordinate<C: Into<Coordinate> + Into<usize>>(&mut self, c: C) {
        let cell_digit: usize = c.into();
        // 000...1...000
        let mask: u64 = 1 << cell_digit;
        self.state |= mask;
    }

    fn clear_coordinate<C: Into<Coordinate> + Into<usize>>(&mut self, c: C) {
        let cell_digit: usize = c.into();
        // 111...0...111
        let mask: u64 = !(1 << cell_digit);
        self.state &= mask;
    }

    fn check_occupied<C: Into<Coordinate> + Into<usize>>(&self, c: C) -> bool {
        let cell_digit: usize = c.into();
        let mask: u64 = 1 << cell_digit;
        (self.state & mask) != 0
    }

    fn check_empty<C: Into<Coordinate> + Into<usize>>(&self, c: C) -> bool {
        !self.check_occupied(c)
    }

    /// Converts the internal u64 state in to a vector of bytes
    /// so that we can iterate over each cell in the board.
    pub fn as_byte_vec(&self) -> Vec<u8> {
        let mut output: Vec<u8> = Vec::with_capacity(self.cells.into());
        // This is not very efficient, but it's ok because this method
        // is only used for the implementation of Display, so we're
        // going to be calling this rarely on select boards.
        for i in 0..self.cells.into() {
            if self.check_occupied(i) {
                output.push(1);
            } else {
                output.push(0);
            }
        }
        output
    }
}

// TODO: This type desperately needs to be memory optimized.
// Exploring a board with 7 rows consumes almost 7 GB of memory
// We can save 8 bytes per edge by storing pointers to boards
// instead of cloning. Considering the graph has 40 million nodes,
// cutting the memory usage of edges by 50% will be substantial.
pub type GameGraph = Vec<(Board, Vec<Board>)>;

pub fn build_graph_from(start: Board) -> GameGraph {
    let all_moves = all_moves();
    let mut graph: GameGraph = Vec::new();
    let mut processed: HashSet<u64> = HashSet::new();
    let mut frontier: Vec<Board> = vec![start];

    let all_coords: Vec<Coordinate> = (0..start.cells).map(|i| {
        let as_usize: usize = i.into();
        Coordinate::from(as_usize)
    }).collect();

    while let Some(board) = frontier.pop() {
        if processed.contains(&board.state) {
            continue;
        }

        let mut neighbors: Vec<Board> = Vec::new();
        for c in &all_coords {
            for (axis, dir) in all_moves.iter() {
                if let Some(m) = board.move_valid(*c, *axis, *dir) {
                    let n = board.apply_move(m);
                    neighbors.push(n)
                }
            }
        }
        processed.insert(board.state);

        graph.push((board, neighbors.clone()));
        for n in neighbors {
            frontier.push(n);
        }
    }

    graph
}

impl Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let with_idx: Vec<(usize, u8)> = self.as_byte_vec().into_iter().enumerate().collect();
        let rows = with_idx.chunk_by(|(a, _), (b, _)| row_of_idx(*a) == row_of_idx(*b));
        let as_strings: Vec<String> = rows
            .map(|row| {
                let mut base = String::new();
                let chars: Vec<char> = row
                    .iter()
                    .map(|(_, v)| if *v == 0 { '0' } else { '1' })
                    .collect();
                for c in chars {
                    base.push(c);
                    base.push(' ');
                }
                base
            })
            .collect();
        for row_string in as_strings {
            let w: usize = self.rows.into();
            writeln!(f, "{:^width$}", row_string, width = w * 2)?;
        }
        Ok(())
    }
}
