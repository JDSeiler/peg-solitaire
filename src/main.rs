use crate::board::{build_graph_from, propagate_difficulty, Board};
use std::time::Instant;
use crate::coordinate::{row_offset, Coordinate};
use crate::movement::Move;

mod board;
mod coordinate;
mod movement;
mod viz;

// Basic testing boards of various sizes, saved as constants so that there is less
// chance of me debugging because of a typo...
// I tried! This is not computationally feasible, at least on
// my laptop. Maybe on my desktop?
// const EIGHT_ROW: u64 = 0b111111111111111111111111111111111110;
const SEVEN_ROW: u64 = 0b1111111111111111111111111110;
const SIX_ROW: u64 = 0b111111111111111111110;
const FIVE_ROW: u64 = 0b111111111111110;
const FOUR_ROW: u64 = 0b1111111110;

fn main() {
    let start = Instant::now();
    let mut start_board = Board::new(7);
    start_board.set(SEVEN_ROW);

    // let board_size = size_of::<Board>();
    // let board_ref_size = size_of::<&Board>();
    // let board_list_size = size_of::<Vec<Board>>();
    // let pairing_size = size_of::<(Board, Vec<Board>)>();
    // let map_size = size_of::<HashMap<Board, Vec<Board>>>();
    // println!("Board Size: {} bytes", board_size);
    // println!("&Board Size: {} bytes", board_ref_size);
    // println!("Vec<Board> Size: {} bytes", board_list_size);
    // println!("(Board, Vec<Board>) Size: {} bytes", pairing_size);
    // println!("HashMap<Board, Vec<Board>> Size: {} bytes", map_size);

    // NOTE: When recursively determining the difficulty of each node, all I need to do is pass
    // around a shared data structure for associating boards to their difficulty. I don't need to
    // mutate the adjacency list in place. So long as I return the lookup table at the end I can
    // use it to change node color during serialization.
    let g = build_graph_from(start_board);

    // TODO: I can still visualize the difficulty a little bit if I change what counts as "winning"
    // and use the 4 row version of the game, which is understandable.
    // serialize_to_dot(&g);
    // let difficulty_index = propagate_difficulty(&g, start_board);

    let target_order = 1;
    let solutions: Vec<_> = g
        .iter()
        .filter(|(b, n)| b.order() == target_order && n.is_empty())
        .collect();
    let duration = start.elapsed();

    println!("Time elapsed computing graph: {:?}", duration);
    println!("{} solutions of order {}", solutions.len(), target_order);

    for s in solutions {
        println!("{:?}", s.0);
        println!("{}", s.0);
    }

    // println!("Difficulty index:");
    // println!("{:#?}", difficulty_index);

    println!("Graph has {} nodes", g.len());
}
