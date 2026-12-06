use std::collections::{HashSet, VecDeque};

use crate::year2026::day06::Light::LightGrid;
mod Light {
    use std::collections::{HashMap, HashSet};

    pub struct LightGrid {
        pub size: u32,
        cells: HashMap<u32, Light>,
    }

    impl LightGrid {
        pub fn new(size: u32) -> Self {
            let mut grid = Self { size, cells: HashMap::new() };
            let num_of_cells = size.pow(2);
            grid.cells.reserve(usize::try_from(num_of_cells).unwrap());
            for i in 0..num_of_cells {
                grid.cells.insert(i, Light::new(i));
            }

            grid
        }

        pub fn add_connection(&mut self, first_light: u32, second_light: u32) {
            self.cells.get_mut(&first_light).unwrap().add_connection(second_light);
            self.cells.get_mut(&second_light).unwrap().add_connection(first_light);
        }

        pub fn get_cells(&self) -> &HashMap<u32, Light> {
            &self.cells
        }

        pub fn get_cell(&self, position: &u32) -> &Light {
            &self.cells.get(position).unwrap()
        }
    }

    #[derive(Debug)]
    pub struct Light {
        position: u32,
        connected_lights: HashSet<u32>,
    }

    impl Light {
        fn new(position: u32) -> Self {
            Light {
                position,
                connected_lights: HashSet::new(),
            }
        }

        fn add_connection(&mut self, other_light: u32) {
            self.connected_lights.insert(other_light);
        }

        pub fn get_connections(&self) -> &HashSet<u32> {
            &self.connected_lights
        }
    }
}

pub fn solve_part1(instruction_manual: &str) -> u32 {
    let grid = parse_grid(instruction_manual);
    let corners = identify_corners(&grid);

    let mut queue = VecDeque::new();
    queue.extend(corners.iter());

    let mut visited = HashSet::new();
    visited.extend(corners.iter());

    while queue.len() > 1 {
        let light = queue.pop_front().unwrap();

        for light in grid.get_cell(light).get_connections() {
            if !visited.contains(light) {
                visited.insert(light);
                queue.push_back(light);
            }
        }
    }

    *queue.pop_front().unwrap()
}

fn parse_grid(instruction_manual: &str) -> LightGrid {
    let lines = instruction_manual.lines();

    let mut grid = LightGrid::new(u32::try_from(lines.count()).ok().unwrap());

    for line in instruction_manual.lines() {
        if line.is_empty() {
            continue;
        }

        let mut tokens = line.split("-");

        let light = tokens.next().unwrap().parse::<u32>().unwrap();
        
        let tokens = tokens.next().unwrap().split(",");

        // for char in chars {
        for connection in tokens {
            grid.add_connection(light, connection.parse::<u32>().unwrap());
        }
    }

    grid
}

fn identify_corners(grid: &LightGrid) -> HashSet<&u32> {
    let mut corners = HashSet::new();
    corners.reserve(4);

    for (position, light) in grid.get_cells() {
        if light.get_connections().len() == 2 {
            corners.insert(position);
        }
    }

    corners
}
