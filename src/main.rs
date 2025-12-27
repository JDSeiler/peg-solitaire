use crate::board::{build_graph_from, propagate_difficulty, Board};
use std::time::Instant;
use crate::coordinate::{row_offset, Coordinate};
use crate::movement::Move;
use crate::viz::serialize_to_dot;

mod board;
mod coordinate;
mod movement;
mod viz;

// Basic testing boards of various sizes, saved as constants so that there is less
// chance of me debugging because of a typo...

// If you have several hundred gigabytes of RAM this might be feasible.
// const EIGHT_ROW: u64 = 0b111111111111111111111111111111111110;
const SEVEN_ROW: u64 = 0b1111111111111111111111111110;
const SEVEN_ROW_A: u64 = 0b1111111111111111111111111110;
const SEVEN_ROW_B: u64 = 0b1111111111111111111111111101;
const SEVEN_ROW_C: u64 = 0b1111111111111111111111110111;
const SIX_ROW: u64 = 0b111111111111111111110;
const FIVE_ROW: u64 = 0b111111111111110;
const FIVE_ROW_A: u64 = 0b111111111111110;
const FIVE_ROW_B: u64 = 0b111111111111101;
const FIVE_ROW_C: u64 = 0b111111111110111;
const FIVE_ROW_D: u64 = 0b111111111101111;
const FOUR_ROW: u64 = 0b1111111110;

fn main() {
    // let to_analyze: Vec<u64> = vec![FIVE_ROW_A, FIVE_ROW_B, FIVE_ROW_C, FIVE_ROW_D];
    let to_analyze: Vec<u64> = vec![SIX_ROW];
    for b in to_analyze {
        println!("--------");
        println!("Board: 0b{:b}", b);
        analyze_board(b, 6, 1);
        println!("--------\n\n");
    }
}

fn analyze_board(b: u64, rows: u64, target_order: u32) {
    let start = Instant::now();
    let mut start_board = Board::new(rows);
    let start_state: u64 = b;
    start_board.set(start_state);

    // NOTE: When recursively determining the difficulty of each node, all I need to do is pass
    // around a shared data structure for associating boards to their difficulty. I don't need to
    // mutate the adjacency list in place. So long as I return the lookup table at the end I can
    // use it to change node color during serialization.
    let g = build_graph_from(start_board);
    let duration = start.elapsed();
    println!("Time elapsed computing graph: {:?}", duration);

    // TODO: I can still visualize the difficulty a little bit if I change what counts as "winning"
    // and use the 4 row version of the game, which is understandable.
    // serialize_to_dot(&g);
    let difficulty_index = propagate_difficulty(&g, start_board, target_order);

    let target_order = 1;
    let solutions: Vec<_> = g
        .iter()
        .filter(|(b, n)| b.order() == target_order && n.is_empty())
        .collect();

    let total_duration = start.elapsed();
    println!("Total duration: {:?}", total_duration);
    println!("{} solutions of order {}", solutions.len(), target_order);

    // for s in solutions {
    //     println!("{:?}", s.0);
    //     println!("{}", s.0);
    // }

    // println!("Difficulty index:");
    // println!("{:#?}", difficulty_index);

    let edges: usize = g.values().map(|e| e.len()).sum();
    let max_pegs = g.iter()
        .filter(|(_, e)| e.is_empty())
        .max_by(|x, y| x.0.order().cmp(&y.0.order()));

    println!("Graph has {} nodes, {} edges", g.len(), edges);
    println!("Win Chance: {:?}", difficulty_index.get(&start_state));
    println!("Worst you can do is: {:?}", max_pegs.map(|b| b.0.order()));
}
