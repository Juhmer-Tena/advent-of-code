use std::{
    cmp::min,
    collections::{HashSet, VecDeque},
};

#[derive(Hash, Eq, PartialEq, Debug, Copy, Clone)]
struct Cell {
    x: usize,
    y: usize,
}

pub fn solve_part1(input: &str) -> i32 {
    let directions = vec![(0, 1), (1, 0), (1, 1)];

    let input: Vec<String> = input.lines().map(String::from).collect();
    let input: Vec<Vec<char>> = input.iter().map(|s| s.chars().collect()).collect();

    let n = input.len();

    let mut deq: VecDeque<Cell> = VecDeque::new();
    let mut visited: HashSet<Cell> = HashSet::new();

    let cursor = Cell { x: 0, y: 0 };

    deq.push_back(cursor);
    visited.insert(cursor);

    let mut num_of_squares = 0;
    while !deq.is_empty() {
        let cursor = deq.pop_front().unwrap();

        let max_square_size = min(n - cursor.x, n - cursor.y);

        for size_of_square in 1..max_square_size {
            if check_square_exists(&input, &cursor, size_of_square) {
                num_of_squares += 1;
            }
        }

        for (delta_x, delta_y) in &directions {
            let cursor_preview = Cell {
                x: cursor.x + delta_x,
                y: cursor.y + delta_y,
            };
            if cursor_preview.x < n && cursor_preview.y < n && !visited.contains(&cursor_preview) {
                deq.push_back(cursor_preview);
                visited.insert(cursor_preview);
            }
        }
    }

    num_of_squares
}

fn check_square_exists(grid: &Vec<Vec<char>>, starting_cell: &Cell, size_of_square: usize) -> bool {
    grid[starting_cell.y][starting_cell.x] == '#'
        && grid[starting_cell.y][starting_cell.x + size_of_square] == '#'
        && grid[starting_cell.y + size_of_square][starting_cell.x] == '#'
        && grid[starting_cell.y + size_of_square][starting_cell.x + size_of_square] == '#'
}
