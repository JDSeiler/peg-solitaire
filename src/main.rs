use crate::board::{build_graph_from, GameGraph, Board};

pub mod board;

fn main() {
    let mut start_board = Board::new(5);
    start_board.set_all(vec![0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1]);

    let g = build_graph_from(start_board);

    let target_order = 1;
    let solutions: Vec<_> = g.iter().filter(|(b, n)| {
        b.order() == target_order && n.is_empty()
    }).collect();

    println!("{} solutions of order {}", solutions.len(), target_order);
    println!("{}", solutions[0].0);

    println!("Graph has {} nodes", g.len());
}
