use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};

use crate::year2026::day06::light::{Light, LightGraph, LightGrid};
mod light {
    use std::collections::{BTreeSet, HashMap};

    #[derive(Debug)]
    pub struct LightGrid {
        n: usize,
        lights: Vec<Vec<u32>>,
    }

    impl LightGrid {
        pub fn new(size: usize) -> Self {
            let n = size.isqrt();
            Self { n, lights: vec![vec![0u32; n]; n] }
        }

        pub fn set_light_at_position(&mut self, x: usize, y: usize, light_id: u32) {
            self.lights[y][x] = light_id;
        }

        pub fn get_size(&self) -> usize {
            self.n
        }

        pub fn get_coordinate_of_light(&self, light_id: &u32) -> (i32, i32) {
            for (y, row) in (0..).zip(self.lights.iter()) {
                for (x, light) in (0..).zip(row.iter()) {
                    if light == light_id {
                        return (x, y);
                    }
                }
            }

            panic!("Failed to get cooridinate of light");
        }

        pub fn rotate_clockwise(&mut self) {
            // transpose
            for y in 0..self.n {
                for x in y+1..self.n {
                    let temp = self.lights[y][x];
                    self.lights[y][x] = self.lights[x][y];
                    self.lights[x][y] = temp;
                }
            }

            // reverse rows
            self.mirror_horizontally();
        }

        pub fn mirror_horizontally(&mut self) {
            // reverse rows
            for y in 0..self.n {
                self.lights[y].reverse();
            }
        }

        pub fn mirror_vertically(&mut self) {
            self.lights.reverse();
        }
    }
    
    pub struct LightGraph {
        cells: HashMap<u32, Light>,
    }

    impl LightGraph {
        pub fn add_connection(&mut self, first_light_id: u32, second_light_id: u32) {
            let first_light = self.cells.entry(first_light_id).or_insert_with(|| Light::new(first_light_id));
            first_light.add_connection(second_light_id);

            let second_light = self.cells.entry(second_light_id).or_insert_with(|| Light::new(second_light_id));
            second_light.add_connection(first_light_id);
        }

        pub fn get_cells(&self) -> &HashMap<u32, Light> {
            &self.cells
        }

        pub fn get_cell(&self, position: &u32) -> &Light {
            &self.cells.get(position).unwrap()
        }
        
        pub fn new() -> Self {
            Self { cells: HashMap::new() }
        }
    }

    impl Default for LightGraph {
        fn default() -> Self {
            Self { cells: HashMap::new() }
        }
    }

    #[derive(Debug, Eq, PartialEq, Hash)]
    pub struct Light {
        id: u32,
        connected_lights: BTreeSet<u32>,
    }

    impl Light {
        fn new(id: u32) -> Self {
            Light {
                id,
                connected_lights: BTreeSet::new(),
            }
        }

        fn add_connection(&mut self, other_light: u32) {
            self.connected_lights.insert(other_light);
        }

        pub fn get_connections(&self) -> BTreeSet<u32> {
            self.connected_lights.clone()
        }

        pub fn get_id(&self) -> u32 {
            self.id
        }
    }
}

pub fn solve_part1(instruction_manual: &str) -> u32 {
    let graph = parse_graph(instruction_manual);
    let corners = identify_corners(&graph);

    let mut queue = VecDeque::new();
    queue.extend(corners.clone());

    let mut visited = HashSet::new();
    visited.extend(corners.clone());

    while queue.len() > 1 {
        let light = queue.pop_front().unwrap();

        for light in graph.get_cell(&light).get_connections() {
            if !visited.contains(&light) {
                visited.insert(light);
                queue.push_back(light);
            }
        }
    }

    queue.pop_front().unwrap()
}

pub fn solve_part2(instruction_manual: &str) -> (i32, i32) {
    let mut grid = parse_grid(instruction_manual);

    for _ in 0..4 {
        if validate_grid_matches_orientation(&grid) {
            break;
        }

        grid.rotate_clockwise();
    }

    if !validate_grid_matches_orientation(&grid) {
        grid.mirror_horizontally();
    }
    if !validate_grid_matches_orientation(&grid) {
        grid.mirror_vertically();
    }

    println!("{}", validate_grid_matches_orientation(&grid));

    let (untranslated_x, untranslated_y) = grid.get_coordinate_of_light(&2026);
    let (anchor_x, anchor_y) = grid.get_coordinate_of_light(&1);
    (untranslated_x + (47 - anchor_x), untranslated_y + (30 - anchor_y))
}

fn validate_grid_matches_orientation(grid: &LightGrid) -> bool {
    let (anchor_x, anchor_y) = grid.get_coordinate_of_light(&1);

    grid.get_coordinate_of_light(&2) == (anchor_x - 18, anchor_y + 29) &&
        grid.get_coordinate_of_light(&3) == (anchor_x + 9, anchor_y + 5)
}

fn parse_grid(instruction_manual: &str) -> LightGrid {
    let graph = parse_graph(instruction_manual);
    let mut grid = LightGrid::new(graph.get_cells().len());

    // Let's just work with one corner for now
    let mut first_in_row = graph.get_cell(identify_corners(&graph).iter().next().unwrap());
    let mut last_in_row: &Light = {
        let mut visited = HashSet::new();
        visited.insert(first_in_row.get_id());

        let mut queue = VecDeque::new();
        queue.push_back(first_in_row.get_connections().into_iter().next().unwrap());

        let light_id = loop {
            if queue.is_empty() {
                panic!("Failed to find last in the row");
            }

            let light = queue.pop_front().unwrap();
            let connections = graph.get_cell(&light).get_connections();

            if connections.len() == 2 {
                break light;
            }

            for light in connections {
                if !visited.contains(&light) && graph.get_cell(&light).get_connections().len() < 4 {
                    visited.insert(light);
                    queue.push_back(light);
                }
            }
        };

        graph.get_cell(&light_id)
    };

    let mut visited = HashSet::new();
    // let mut grid = vec![]; // new
    for y in 0..graph.get_cells().len().isqrt() {
        let connections: BTreeSet<u32> = first_in_row.get_connections().into_iter().filter(|light| !visited.contains(light)).collect();

        if connections.is_empty() {
            break;
        }

        let row = get_row(first_in_row, last_in_row, &graph, &mut visited);
        row.into_iter().enumerate().for_each(|(x, light)| {
            grid.set_light_at_position(x, y, light);
        });
        if visited.len() >= grid.get_size().pow(2) {
            break;
        }
        first_in_row = graph.get_cell(first_in_row.get_connections().iter().find(|light| !visited.contains(light)).unwrap());

        last_in_row = graph.get_cell(last_in_row.get_connections().iter().find(|light| !visited.contains(light)).unwrap());
    }

    grid
}

fn get_row(first_in_row: &Light, last_in_row: &Light, graph: &LightGraph, visited: &mut HashSet<u32>) -> VecDeque<u32> {
    let mut prev: HashMap<&Light, Option<&Light>> = HashMap::new();

    let mut queue = VecDeque::new();
    queue.push_back(first_in_row);
    prev.insert(first_in_row, None);

    while !queue.is_empty() {
        let light = queue.pop_front().unwrap();

        if light == last_in_row {
            break;
        }

        for connected_light in light.get_connections() {
            let connected_light = graph.get_cell(&connected_light);
            if prev.contains_key(connected_light) {
                continue;
            }

            queue.push_back(connected_light);
            prev.insert(connected_light, Some(light));
        }
    }

    let mut row = VecDeque::new();
    let mut cursor = last_in_row;
    row.push_front(cursor.get_id());
    while let Some(previous_light) = prev.get(cursor) && let Some(previous_light) = previous_light {
        row.push_front(previous_light.get_id());
        cursor = previous_light;
    }
    visited.extend(&row);

    row
}

fn parse_graph(instruction_manual: &str) -> LightGraph {
    let mut graph = LightGraph::new();

    for line in instruction_manual.lines() {
        if line.is_empty() {
            continue;
        }

        let mut tokens = line.split("-");

        let light = tokens.next().unwrap().parse::<u32>().unwrap();
        
        let tokens = tokens.next().unwrap().split(",");

        // for char in chars {
        for connection in tokens {
            graph.add_connection(light, connection.parse::<u32>().unwrap());
        }
    }

    graph
}

fn identify_corners(grid: &LightGraph) -> HashSet<u32> {
    let mut corners = HashSet::new();
    corners.reserve(4);

    for (position, light) in grid.get_cells() {
        if light.get_connections().len() == 2 {
            corners.insert(*position);
        }
    }

    corners
}
