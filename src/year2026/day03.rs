use std::collections::BTreeSet;

#[derive(Ord, PartialOrd, Eq, PartialEq)]
struct Cell {
    y: usize,
    x: usize,
}

impl std::fmt::Debug for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Cell")
            .field("x", &self.x)
            .field("y", &self.y)
            .finish()
    }
}

pub fn solve_part1(input: &str) -> i32 {
    solve(input, |start_cell: &Cell, end_cell: &Cell| {
        end_cell.x > start_cell.x && end_cell.y == start_cell.y
    })
}

pub fn solve_part2(input: &str) -> i32 {
    solve(input, |start_cell: &Cell, end_cell: &Cell| {
        end_cell.x > start_cell.x && end_cell.y >= start_cell.y
    })
}

// Admittedly this re-implementation was found by looking at hints to just find
// edges and then calculate the other edges as vectors. 
fn solve(input: &str, predicate: impl Fn(&Cell, &Cell) -> bool) -> i32 {
    let input: Vec<String> = input.lines().map(String::from).collect();

    let mut trees: BTreeSet<Cell> = BTreeSet::new();

    for (row, string) in input.iter().enumerate() {
        for (col, c) in string.chars().enumerate() {
            if c == '#' {
                trees.insert(Cell { x: col, y: row });
            }
        }
    }

    let mut num_of_squares = 0;
    for start_tree in &trees {
        for end_tree in &trees {
            if !predicate(start_tree, end_tree) {
                continue;
            }

            if check_square_exists(&trees, &start_tree, &end_tree) {
                num_of_squares += 1;
            }
        }
    }

    num_of_squares
}

fn check_square_exists(trees: &BTreeSet<Cell>, starting_cell: &Cell, ending_cell: &Cell) -> bool {
    let i = ending_cell.x - starting_cell.x;
    let j = ending_cell.y - starting_cell.y;

    starting_cell.x >= j
        && ending_cell.x >= j
        && trees.contains(&Cell {
            x: starting_cell.x - j,
            y: starting_cell.y + i,
        })
        && trees.contains(&Cell {
            x: ending_cell.x - j,
            y: ending_cell.y + i,
        })
}
