use std::collections::{HashMap, HashSet};

pub fn solve_part1(input: &str) -> i32 {
    let mut distance = 0;

    let mut last_color = 'r';

    for c in input.trim().chars() {
        distance += calculate_distance_between_colors(&last_color, &c);
        last_color = c;
    }

    distance
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Debug)]
enum ColorPriorityForMaxDistance {
    Red,
    Violet,
    Blue,
    Green,
    Yellow,
    Orange,
    ThisReallyShouldntExistButIWantedToTryImplementingTraits,
}

impl ColorPriorityForMaxDistance {
    fn to_color(&self) -> char {
        match self {
            ColorPriorityForMaxDistance::Red => 'r',
            ColorPriorityForMaxDistance::Orange => 'o',
            ColorPriorityForMaxDistance::Yellow => 'y',
            ColorPriorityForMaxDistance::Green => 'g',
            ColorPriorityForMaxDistance::Blue => 'b',
            ColorPriorityForMaxDistance::Violet => 'v',
            _ => '\0',
        }
    }
}

impl From<char> for ColorPriorityForMaxDistance {
    fn from(value: char) -> Self {
        match value {
            'r' => ColorPriorityForMaxDistance::Red,
            'o' => ColorPriorityForMaxDistance::Orange,
            'y' => ColorPriorityForMaxDistance::Yellow,
            'g' => ColorPriorityForMaxDistance::Green,
            'b' => ColorPriorityForMaxDistance::Blue,
            'v' => ColorPriorityForMaxDistance::Violet,
            _ => ColorPriorityForMaxDistance::ThisReallyShouldntExistButIWantedToTryImplementingTraits
        }
    }
}

impl From<&char> for ColorPriorityForMaxDistance {
    fn from(value: &char) -> Self {
        match value {
            'r' => ColorPriorityForMaxDistance::Red,
            'o' => ColorPriorityForMaxDistance::Orange,
            'y' => ColorPriorityForMaxDistance::Yellow,
            'g' => ColorPriorityForMaxDistance::Green,
            'b' => ColorPriorityForMaxDistance::Blue,
            'v' => ColorPriorityForMaxDistance::Violet,
            _ => ColorPriorityForMaxDistance::ThisReallyShouldntExistButIWantedToTryImplementingTraits
        }
    }
}

pub fn solve_part2(input: &str) -> i32 {
    // Kind of a weird hack to ensure that we start from a red point and calculate distance required
    // to the next color
    let mut visited_colors = HashSet::from(['r']);
    let mut distance = 0;

    for c in input.trim().chars() {
        if visited_colors.contains(&c) {
            distance += 6;
        }
        visited_colors.insert(c);
    }

    let mut sorted_color_priorities: Vec<ColorPriorityForMaxDistance> = visited_colors
        .iter()
        .map(ColorPriorityForMaxDistance::from)
        .collect();
    sorted_color_priorities.sort();

    for ind in 1..sorted_color_priorities.len() {
        let current_color = &sorted_color_priorities[ind];
        let last_color = &sorted_color_priorities[ind - 1];
        let distance_to_next_color =
            calculate_distance_between_colors(&last_color.to_color(), &current_color.to_color());
        distance += distance_to_next_color;
    }

    distance
}

fn calculate_distance_between_colors(from_color: &char, to_color: &char) -> i32 {
    let distances_to_red =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    // Calculate around the 6 colors
    let distance_to_next_color =
        (distances_to_red.get(to_color).unwrap() - distances_to_red.get(from_color).unwrap() + 6)
            % 6;
    if distance_to_next_color == 0 {
        return 6;
    }

    distance_to_next_color
}
