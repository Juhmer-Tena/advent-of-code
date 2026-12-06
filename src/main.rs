use std::io::{self, read_to_string};

mod year2026;

fn main() -> io::Result<()> {
    let stdin = read_to_string(io::stdin())?;
    let solution = year2026::day06::solve_part1(&stdin);
    println!("{solution}");
    // let solution = year2026::day05::solve(&stdin, false);
    // println!("{solution}");
    Ok(())
}
