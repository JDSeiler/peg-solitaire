use std::time::Instant;
use crate::board::{build_graph_from, Board};
mod board;
mod movement;

fn main() {
    let start = Instant::now();
    let start_board = Board(0b111111111111110);
    let g = build_graph_from(start_board);

    let target_order = 1;
    let solutions: Vec<_> = g.iter().filter(|(b, n)| {
        b.order() == target_order && n.is_empty()
    }).collect();
    let duration = start.elapsed();

    println!("Time elapsed computing graph: {:?}", duration);
    println!("{} solutions of order {}", solutions.len(), target_order);
    println!("{:?}", solutions);

    println!("Graph has {} nodes", g.len());
}
