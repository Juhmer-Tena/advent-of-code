use std::collections::HashMap;

pub fn solve(input: &str) -> i32 {
    let distances_to_red = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);

    let mut distance = 0;

    let mut last_color = 'r';

    for c in input.trim().chars() {
        let distance_from_last_red = distances_to_red.get(&last_color).unwrap();
        let distance_to_next_red = distances_to_red.get(&c).unwrap();

        // Calculate around the 6 colors
        let distance_to_next_color = (distance_to_next_red - distance_from_last_red + 6) % 6;
        if distance_to_next_color == 0 {
            distance += 6;
        } else {
            distance += distance_to_next_color;
        }

        last_color = c;
    }

    distance
}
