use std::io::Write;
use std::fs::File;
use crate::board::{Board, GameGraph};

/// Serializes a GameGraph to a DOT file for visualization
/// with GraphViz
pub fn serialize_to_dot(g: &GameGraph) {
    // https://graphviz.org/doc/info/lang.html
    let node_entries: Vec<String> = g.iter().map(serialize_node).collect();
    let dot_graph = format!("digraph {{\n{}\n}}", node_entries.join("\n"));
    let mut out_file = File::create("../out.dot").expect("Failed to create out file");
    write!(out_file, "{}", dot_graph).expect("Failed to write file!");
}

// Yeah, I agree &Box is dumb but things keep breaking when I try to fix the lints
// and the code gets a lot messier to boot.
#[allow(clippy::borrowed_box)]
fn serialize_node(n: (&Board, &Box<[Board]>)) -> String {
    let (start, neighbors) = n;
    let ids: Vec<String> = neighbors.iter().map(|board| {
        node_id(board)
    }).collect();

    // Ex:
    // n1 -> {n2 n3 n4}
    format!("{} -> {{{}}}", node_id(start), ids.join(" "))
}

fn node_id(b: &Board) -> String {
    // DOT node IDs are not allowed to start with a digit
    // So we prefix the node with `n`
    format!("n{}", b.state())
}