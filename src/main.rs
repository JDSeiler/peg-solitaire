use crate::board::{build_graph_from, Board};
use std::time::Instant;
use crate::viz::serialize_to_dot;

mod board;
mod coordinate;
mod movement;
mod viz;

fn main() {
    let start = Instant::now();
    let mut start_board = Board::new(5);
    start_board.set(0b111111111111110);
    let g = build_graph_from(start_board);
    
    serialize_to_dot(&g);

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

    println!("Graph has {} nodes", g.len());
}
