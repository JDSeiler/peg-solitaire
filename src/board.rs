use std::cmp::PartialEq;
use std::collections::HashSet;
use std::fmt::Display;

/*
This implementation is VERY memory inefficient.
The entire board can be represented in a single u32 or u64
and can then be manipulated using simple bitwise operations.

That refactoring would reduce the size of the board from
~15 bytes to ~4 bytes (u32). Technically I could use an u16
and get it even smaller, but there would be no room to explore
larger boards.
*/

#[derive(Eq, PartialEq, Debug, Copy, Clone)]
pub struct Coordinate {
    row: usize,
    col: usize,
}

impl Coordinate {
    pub fn new(row: usize, col: usize) -> Option<Coordinate> {
        if col <= row {
            Some(Coordinate { row, col })
        } else {
            None
        }
    }

    pub fn to_idx(&self) -> usize {
        row_offset(self.row) + self.col
    }
}

impl From<usize> for Coordinate {
    fn from(idx: usize) -> Coordinate {
        let row = row_of_idx(idx);
        let prior_elements = row_offset(row);
        let col = idx - prior_elements;
        Coordinate { row, col }
    }
}

#[derive(Eq, PartialEq, Copy, Clone)]
enum MoveAxis {
    X,
    Y,
    H,
}

#[derive(Eq, PartialEq, Copy, Clone)]
enum Direction {
    Positive,
    Negative,
}

fn all_moves() -> Vec<(MoveAxis, Direction)> {
    let mut moves = Vec::new();
    let axes = [MoveAxis::X, MoveAxis::Y, MoveAxis::H];
    let dirs = [Direction::Positive, Direction::Negative];

    for axe in axes {
        for dir in dirs {
            moves.push((axe, dir));
        }
    }
    moves
}

fn row_of_idx(idx: usize) -> usize {
    // Utterly vile imperative implementation because translating my recursive
    // Clojure code at 11:15pm was not going well for me
    let mut j: usize = 0;
    let mut r: usize = 0;
    let mut elems_per_row: usize = 1;
    let mut elems_in_row: usize = 1;

    while j < idx {
        j += 1;
        elems_in_row -= 1;

        if elems_in_row == 0 {
            elems_per_row += 1;
            elems_in_row = elems_per_row;
            r += 1;
        }
    }
    r
}

fn row_offset(r: usize) -> usize {
    if r == 0 {
        0
    } else {
        r + row_offset(r - 1)
    }
}

pub struct Move {
    source: Coordinate,
    over: Coordinate,
    dest: Coordinate
}

#[derive(Clone, Debug)]
pub struct Board {
    size: usize,
    cells: Vec<u8>,
}

impl Board {
    pub fn new(size: usize) -> Board {
        Board {
            size, // in rows
            cells: vec![0; row_offset(size)],
        }
    }

    pub fn order(&self) -> u32 {
        self.cells.iter().fold( 0, |acc, v| acc + *v as u32)
    }

    /// Converts the internal board state to a single positive integer by treating the array of
    /// 0s and 1s as an unsigned integer:
    /// [1, 0, 1, 1]
    /// 1011 (or 13)
    pub fn id(&self) -> u32 {
        let mut base: u32 = 0;
        for (idx, cell) in self.cells.iter().enumerate().rev() {
            base = base | (*cell as u32) << idx;
        }
        base
    }

    // Convenience to set initial states
    pub fn set_all(&mut self, board_state: Vec<u8>) {
        self.cells = board_state;
    }

    pub fn move_valid<C: Into<Coordinate>>(&self, peg: C, axis: MoveAxis, dir: Direction) -> Option<Move> {
        let c = peg.into();
        // Sorry, this is one of the ugliest methods I've ever written in my life.
        let (peg_at, empty_at) = match axis {
            MoveAxis::X => match dir {
                Direction::Positive => (
                    Coordinate::new(c.row, c.col + 1),
                    Coordinate::new(c.row, c.col + 2),
                ),
                Direction::Negative => {
                    let col1 = c.col.checked_sub(1);
                    let col2 = c.col.checked_sub(2);
                    (
                        col1.map_or(None, |c1| Coordinate::new(c.row, c1)),
                        col2.map_or(None, |c2| Coordinate::new(c.row, c2)),
                    )
                },
            },
            MoveAxis::Y => match dir {
                Direction::Positive => (
                    Coordinate::new(c.row + 1, c.col),
                    Coordinate::new(c.row + 2, c.col),
                ),
                Direction::Negative => {
                    let row1 = c.row.checked_sub(1);
                    let row2 = c.row.checked_sub(2);
                    (
                        row1.map_or(None, |r1| Coordinate::new(r1, c.col)),
                        row2.map_or(None, |r2| Coordinate::new(r2, c.col)),
                    )
                }
            },
            MoveAxis::H => match dir {
                Direction::Positive => (
                    Coordinate::new(c.row + 1, c.col + 1),
                    Coordinate::new(c.row + 2, c.col + 2),
                ),
                Direction::Negative => {
                    let r1 = c.row.checked_sub(1);
                    let c1 = c.col.checked_sub(1);
                    let mut coord1 = None;
                    if r1.is_some() && c1.is_some() {
                        coord1 = Coordinate::new(r1.unwrap(), c1.unwrap());
                    }

                    let r2 = c.row.checked_sub(2);
                    let c2 = c.col.checked_sub(2);
                    let mut coord2 = None;
                    if r2.is_some() && c2.is_some() {
                        coord2 = Coordinate::new(r2.unwrap(), c2.unwrap());
                    }
                    (coord1, coord2)
                }
            },
        };
        let something_to_jump = self.cells.get(c.to_idx()).is_some_and(|v| *v == 1);
        let something_to_jump_over = peg_at.clone().is_some_and(|c| self.cells.get(c.to_idx()).is_some_and(|v| *v == 1));
        let somewhere_to_jump_to = empty_at.clone().is_some_and(|c| self.cells.get(c.to_idx()).is_some_and(|v| *v == 0));
        if (something_to_jump && something_to_jump_over && somewhere_to_jump_to) {
            Some(Move {
                source: c,
                over: peg_at.unwrap(),
                dest: empty_at.unwrap()
            })
        } else {
            None
        }
    }

    pub fn apply_move(&mut self, m: Move) {
        self.cells[m.source.to_idx()] = 0;
        self.cells[m.over.to_idx()] = 0;
        self.cells[m.dest.to_idx()] = 1;
    }
}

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

pub type GameGraph = Vec<(Board, Vec<Board>)>;

pub fn build_graph_from(start: Board) -> GameGraph {
    let all_moves = all_moves();
    let mut graph: GameGraph = Vec::new();
    let mut processed: HashSet<u32> = HashSet::new();
    let mut frontier: Vec<Board> = vec![start];

    while let Some(board) = frontier.pop() {
        if (processed.contains(&board.id())) { continue }

        let mut neighbors: Vec<Board> = Vec::new();
        for idx in 0..board.cells.len() {
            for (axis, dir) in all_moves.iter() {
                if let Some(m) = board.move_valid(idx, *axis, *dir) {
                    let mut n = board.clone();
                    n.apply_move(m);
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
    assert_eq!(Coordinate::from(0), Coordinate { row: 0, col: 0 });
    assert_eq!(Coordinate::from(1), Coordinate { row: 1, col: 0 });
    assert_eq!(Coordinate::from(2), Coordinate { row: 1, col: 1 });
    assert_eq!(Coordinate::from(3), Coordinate { row: 2, col: 0 });
    assert_eq!(Coordinate::from(4), Coordinate { row: 2, col: 1 });
    assert_eq!(Coordinate::from(5), Coordinate { row: 2, col: 2 });
    assert_eq!(Coordinate::from(6), Coordinate { row: 3, col: 0 });
    assert_eq!(Coordinate::from(7), Coordinate { row: 3, col: 1 });
    assert_eq!(Coordinate::from(8), Coordinate { row: 3, col: 2 });
    assert_eq!(Coordinate::from(9), Coordinate { row: 3, col: 3 });
    assert_eq!(Coordinate::from(10), Coordinate { row: 4, col: 0 });
    assert_eq!(Coordinate::from(11), Coordinate { row: 4, col: 1 });
    assert_eq!(Coordinate::from(12), Coordinate { row: 4, col: 2 });
    assert_eq!(Coordinate::from(13), Coordinate { row: 4, col: 3 });
    assert_eq!(Coordinate::from(14), Coordinate { row: 4, col: 4 });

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
