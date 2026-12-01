use std::collections::{HashMap, BinaryHeap};
use std::cmp::Reverse;

pub fn solve(input: &str) -> i32 {
    let input: Vec<String> = input.lines().map(String::from).collect();

    let mut frequencies = HashMap::new();

    for id in input {
        let id = id.parse::<i32>().unwrap();
        if let Some(id) = frequencies.get_mut(&id) {
            *id += 1;
        } else {
            frequencies.insert(id, 0);
        }
    }

    let mut largest_frequencies = BinaryHeap::new();

    for (id, frequency) in frequencies.iter() {
        largest_frequencies.push((Reverse(frequency), id));

        if largest_frequencies.len() > 3 {
            largest_frequencies.pop();
        }
    }

    largest_frequencies.iter().fold(1, |acc, (_, id)| acc * *id)
}
