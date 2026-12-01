use std::collections::{HashMap, BinaryHeap};

pub fn solve(input: &str, most_common: bool) -> i32 {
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
        let frequency_ord = {
            if most_common == true {
                -1 * (*frequency)
            } else {
                *frequency
            }
        };

        largest_frequencies.push((frequency_ord, id));

        if largest_frequencies.len() > 3 {
            largest_frequencies.pop();
        }
    }

    largest_frequencies.iter().fold(1, |acc, (_, id)| acc * *id)
}
