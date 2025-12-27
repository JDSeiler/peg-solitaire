//! Board
//!
//! Defines the game board

use std::cmp::PartialEq;
use crate::coordinate::{row_of_idx, Coordinate};
use crate::movement::{all_moves, displacements_to_check, Axis, Direction, Move};
use std::fmt::Display;
use std::hash::Hash;
use rustc_hash::{FxHashMap, FxHashSet};

/*
Memory Layout:

Most Sig ----------- Least Sig
[ 8 bits ][ 1 bit ][ 55 bits ]

The most significant 8 bits are reserved for the number of rows
in the board, from which we can derive the number of cells
trivially using a memory lookup.

The bottom 55 bits are used to store the board state. A 10 row
board has 55 cells, and an 11 row board can't even fit a u64,
so we only have to reserve 55 bits.
*/
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct Board(u64);
const ROW_OFFSET: usize = 56;

/// AND this with the packed state to get the cell count.
const ROW_COUNT_MASK: u64 = 0b11111111 << ROW_OFFSET;

/// AND this with the packed state to get the cell values.
const BOARD_MASK: u64 = u64::MAX >> 9;

static TRIANGULAR_NUMS: &[u8] = &[0, 1, 3, 6, 10, 15, 21, 28, 36, 45, 55, 66];

impl Board {
    pub fn new(rows: u64) -> Board {
        if rows > 10 {
            panic!("10 rows is the maximum board size that can be represented with a u64!");
        }
        // Stash the number of rows in the top 8 bits but leave everything
        // else 0 to start.
        Board(rows << ROW_OFFSET)
    }

    // For debugging
    pub fn packed_state(&self) -> u64 {
        self.0
    }

    pub fn state(&self) -> u64 {
        // 0000000001...1
        self.0 & BOARD_MASK
    }

    pub fn rows(&self) -> u8 {
        // First, we mask out the row count
        // Then we shift the bits back down to little end and
        // cast to u8.
        ((self.0 & ROW_COUNT_MASK) >> ROW_OFFSET) as u8
    }

    pub fn cells(&self) -> u8 {
        TRIANGULAR_NUMS[self.rows() as usize]
    }

    /// Returns the number of pegs on the board.
    pub fn order(&self) -> u32 {
        self.state().count_ones()
    }

    /// Overwrites the entire board.
    pub fn set(&mut self, new_state: u64) {
        let num_cells = u64::from(self.rows());
        self.0 = new_state | (num_cells << ROW_OFFSET);
    }

    pub fn move_valid(
        &self,
        c: Coordinate,
        axis: Axis,
        dir: Direction,
    ) -> Option<Move> {

        // WARN: Optimized this check out into the caller(s) of this method!
        // *technically* this code really needs to be in here for correctness
        // but... I'm trying to make this code as fast as possible.
        // if !self.check_occupied(c) {
        //     return None;
        // }

        let (peg_at, empty_at) = displacements_to_check(axis, dir);

        let peg_at_coord = c.checked_displace(peg_at, self.rows())?;
        let empty_at_coord = c.checked_displace(empty_at, self.rows())?;

        let has_peg_to_jump = self.check_occupied(peg_at_coord);
        let has_space_to_land = self.check_empty(empty_at_coord);

        if has_peg_to_jump && has_space_to_land {
            return Some(Move {
                source: c,
                over: peg_at_coord,
                dest: empty_at_coord,
            });
        }

        None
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
        self.0 |= mask;
    }

    fn clear_coordinate<C: Into<Coordinate> + Into<usize>>(&mut self, c: C) {
        let cell_digit: usize = c.into();
        // 111...0...111
        let mask: u64 = !(1 << cell_digit);
        self.0 &= mask;
    }

    fn check_occupied<C: Into<Coordinate> + Into<usize>>(&self, c: C) -> bool {
        let cell_digit: usize = c.into();
        let mask: u64 = 1 << cell_digit;
        (self.0 & mask) != 0
    }

    fn check_empty<C: Into<Coordinate> + Into<usize>>(&self, c: C) -> bool {
        // Same as !self.check_occupied(c) but without the overhead
        let cell_digit: usize = c.into();
        let mask: u64 = 1 << cell_digit;
        (self.0 & mask) == 0
    }

    /// Converts the internal u64 state in to a vector of bytes
    /// so that we can iterate over each cell in the board.
    pub fn as_byte_vec(&self) -> Vec<u8> {
        let mut output: Vec<u8> = Vec::with_capacity(self.cells().into());
        // This is not very efficient, but it's ok because this method
        // is only used for the implementation of Display, so we're
        // going to be calling this rarely on select boards.
        for i in 0..self.cells().into() {
            if self.check_occupied(i) {
                output.push(1);
            } else {
                output.push(0);
            }
        }
        output
    }
}

pub type GameGraph = FxHashMap<Board, Box<[Board]>>;

// This function makes the difficulty calculation extremely slow.
// A HashMap based GameGraph would make this much faster.
fn neighbors_of<'a>(b: &Board, g: &'a GameGraph) -> Option<&'a Box<[Board]>> {
    g.get(b)
}

// Crazy trick from: https://davidlattimore.github.io/posts/2025/09/02/rustforge-wild-performance-tricks.html#buffer-reuse
// This lets you move a Vec allocation out of a loop and reuse it between iterations.
fn reuse_vec<T, U>(mut v: Vec<T>) -> Vec<U> {
    const {
        assert!(size_of::<T>() == size_of::<U>());
        assert!(align_of::<T>() == align_of::<U>());
    }
    v.clear();
    v.into_iter().map(|_| unreachable!()).collect()
}


pub fn build_graph_from(start: Board) -> GameGraph {
    let all_moves = all_moves();
    let all_coords: Vec<Coordinate> = (0..start.cells()).map(|i| {
        Coordinate::from(usize::from(i))
    }).collect();

    let mut graph: GameGraph = FxHashMap::default();
    graph.try_reserve(10_000).expect("Failed to speculatively allocate the GameGraph");

    let mut processed: FxHashSet<u64> = FxHashSet::default();
    processed.try_reserve(10_000).expect("Failed to speculatively allocate `processed` HashSet");

    let mut frontier: Vec<Board> = Vec::with_capacity(5_000);
    frontier.push(start);

    let mut neighbors_buffer: Vec<Board> = Vec::with_capacity(start.cells().into());
    while let Some(board) = frontier.pop() {
        if processed.contains(&board.state()) {
            continue;
        }

        let mut neighbors = reuse_vec(neighbors_buffer);
        for c in &all_coords {
            // We can't possibly have a move start at an empty cell, so we can filter those out
            // up front. Previously we did this checking inside `move_valid` which meant we checked
            // empty cells 6 times...
            if board.check_empty(*c) {
                continue
            }

            // Yup! This is manual loop unrolling! Gross I know... I know...

            // SAFETY: This is safe because all_moves is a pure function that always
            // returns the same 6 elements.
            let (axis, dir) = unsafe { &all_moves.get_unchecked(0) };
            if let Some(m) = board.move_valid(*c, *axis, *dir) {
                let n = board.apply_move(m);
                neighbors.push(n)
            }
            let (axis, dir) = unsafe { &all_moves.get_unchecked(1) };
            if let Some(m) = board.move_valid(*c, *axis, *dir) {
                let n = board.apply_move(m);
                neighbors.push(n)
            }
            let (axis, dir) = unsafe { &all_moves.get_unchecked(2) };
            if let Some(m) = board.move_valid(*c, *axis, *dir) {
                let n = board.apply_move(m);
                neighbors.push(n)
            }
            let (axis, dir) = unsafe { &all_moves.get_unchecked(3) };
            if let Some(m) = board.move_valid(*c, *axis, *dir) {
                let n = board.apply_move(m);
                neighbors.push(n)
            }
            let (axis, dir) = unsafe { &all_moves.get_unchecked(4) };
            if let Some(m) = board.move_valid(*c, *axis, *dir) {
                let n = board.apply_move(m);
                neighbors.push(n)
            }
            let (axis, dir) = unsafe { &all_moves.get_unchecked(5) };
            if let Some(m) = board.move_valid(*c, *axis, *dir) {
                let n = board.apply_move(m);
                neighbors.push(n)
            }
        }
        processed.insert(board.state());

        graph.insert(board, neighbors.clone().into_boxed_slice());
        frontier.append(&mut neighbors);
        neighbors_buffer = reuse_vec(neighbors);
    }

    graph
}

type DifficultyIndex = FxHashMap<u64, f64>;
pub fn propagate_difficulty(g: &GameGraph, start: Board, target_order: u32) -> DifficultyIndex {
    let mut index: DifficultyIndex = FxHashMap::default();

    compute_node_difficulty(&start, g, &mut index, target_order);

    index
}

// The naming here is a snafu because I call it "difficulty" when the game actually gets easier
// the closer this is to 1, and harder the closer this is to 0. It would be more intuitive for me
// to return 1-(compute_node_difficulty) but I honestly can't be bothered anymore.
fn compute_node_difficulty(b: &Board, g: &GameGraph, diff_idx: &mut DifficultyIndex, target_order: u32) -> f64 {
    // If this node has already been computed, just return the result.
    if let Some(diff) = diff_idx.get(&b.state()) {
        return *diff
    }

    // Keep in mind that if target_order is > 1, then this does NOT mean that this is a terminal node.
    // That's ok, because for the purpose of "difficulty" we just want to reach any board state with
    // the desired order.
    if b.order() <= target_order {
        diff_idx.insert(b.state(), 1.0);

        1.0
    } else if neighbors_of(b, g).is_some_and(|n| !n.is_empty()) {
        let neighbors = neighbors_of(b, g).unwrap();
        let total: f64 = neighbors.iter().map(|n| compute_node_difficulty(n, g, diff_idx, target_order)).sum();

        let difficulty = total / neighbors.len() as f64;

        diff_idx.insert(b.state(), difficulty);
        difficulty
    } else {
        diff_idx.insert(b.state(), 0.0);
        0.0
    }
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
            let w: usize = self.rows().into();
            writeln!(f, "{:^width$}", row_string, width = w * 2)?;
        }
        Ok(())
    }
}
