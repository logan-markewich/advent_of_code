use itertools::Itertools;
use std::collections::VecDeque;
use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

/*
Reads a list of adjaceny values from a file.
*/
fn read_ids(file_path: &str) -> HashMap<i32, HashMap<i32, ()>> {
    let contents = read_to_string(file_path).expect("Could not read file");
    let mut matrix = HashMap::new();

    for line in contents.lines() {
        let root_val = line.split("-").collect::<Vec<_>>()[0]
            .parse::<i32>()
            .expect("non-numeric ID");
        let connected_vals = line.split("-").collect::<Vec<_>>()[1]
            .split(",")
            .map(|v| v.parse::<i32>().expect("non-numeric ID"))
            .collect::<Vec<_>>();

        for connected_val in connected_vals {
            matrix
                .entry(root_val)
                .or_insert_with(HashMap::new)
                .insert(connected_val, ());

            // Insert the reverse connection as well
            matrix
                .entry(connected_val)
                .or_insert_with(HashMap::new)
                .insert(root_val, ());
        }
    }

    matrix
}

pub fn bfs_distances(start: i32, matrix: &HashMap<i32, HashMap<i32, ()>>) -> HashMap<i32, i32> {
    let mut distances = HashMap::new();
    let mut queue = VecDeque::new();
    queue.push_back((start, 0));
    distances.insert(start, 0);

    while let Some((current, dist)) = queue.pop_front() {
        if let Some(neighbors) = matrix.get(&current) {
            for &neighbor in neighbors.keys() {
                if !distances.contains_key(&neighbor) {
                    distances.insert(neighbor, dist + 1);
                    queue.push_back((neighbor, dist + 1));
                }
            }
        }
    }

    distances
}

// If we know the distance of one point to two corners, we can solve two equations to find its coordinates in the grid
// distance_to_corner_1 = x + y
// distance_to_corner_2 = (edge_length - 1 - x) + y
// Solving these two equations gives:
// x = distance_to_corner_1 - y
// y = (distance_to_corner_2 - (edge_length - 1 - distance_to_corner_1)) / 2;
pub fn asssign_x_y(
    distance_to_corner_1: i32,
    distance_to_corner_2: i32,
    edge_length: i32,
) -> (i32, i32) {
    let y = (distance_to_corner_2 - (edge_length - 1 - distance_to_corner_1)) / 2;
    let x = distance_to_corner_1 - y;
    (x, y)
}

pub fn solve(input_file: &str) -> String {
    let matrix = read_ids(input_file);

    // We need to get the middle of grid that is formed by this matrix
    // The middle can be found by
    // - finding all corners (nodes with exactly two connections)
    // - compute a BFS to find the one node that has equal distance to all corners
    let corners = matrix
        .iter()
        .filter(|(_, connections)| connections.len() == 2)
        .map(|(node, _)| *node)
        .collect::<Vec<_>>();

    let mut distances_to_corners = HashMap::new();
    for &corner in &corners {
        let distances = bfs_distances(corner, &matrix);
        for (node, dist) in distances {
            distances_to_corners
                .entry(node)
                .or_insert_with(Vec::new)
                .push(dist);
        }
    }

    let middle = distances_to_corners
        .iter()
        .find(|(_, dists)| dists.len() == corners.len() && dists.iter().all(|&d| d == dists[0]))
        .map(|(&node, _)| node);

    let _part_1 = format!("{:?}", middle);

    // Part 2: Align the grid to match given coordinates
    // To do this:
    // - calculate the relative positions of the three given coordinates
    // - pick a corner to be 0,0, assign labels to each node
    // - check if relative positions match the given coordinates
    // - if not, rotate the grid and try again until it matches
    //
    // Hard part: figuring out from a corner how to propagate node positions correctly in the grid
    // Answer: We don't need to. All we need to do is ensure manhattan distances between nodes match the given coordinates.
    let target_node = 2026;
    let edge_length = (matrix.len() as f64).sqrt() as i32;

    let id_one: (i32, i32) = (47, 30);
    let id_two: (i32, i32) = (29, 59);
    let id_three: (i32, i32) = (56, 35);

    for corner in corners.into_iter().permutations(2).collect::<Vec<_>>() {
        let mut algined_grid = HashMap::new();
        algined_grid.insert(corner[0], (0, 0));
        algined_grid.insert(corner[1], (edge_length - 1, 0));

        let distance_to_corner_1 = bfs_distances(corner[0], &matrix);
        let distance_to_corner_2 = bfs_distances(corner[1], &matrix);

        // If the distance between the two corners is not equal to the edge length minus one, skip this pair
        if distance_to_corner_1.get(&corner[1]) != Some(&(edge_length - 1)) {
            continue;
        }

        for (node, dist) in distance_to_corner_1 {
            if let Some(&dist2) = distance_to_corner_2.get(&node) {
                let (x, y) = asssign_x_y(dist, dist2, edge_length);
                algined_grid.insert(node, (x, y));
            }
        }

        // Align the grid to the target coordinates in id_one
        if let Some((x, y)) = &mut algined_grid.get(&1) {
            let dx = id_one.0 - x;
            let dy = id_one.1 - y;
            for (nx, ny) in algined_grid.values_mut() {
                *nx += dx;
                *ny += dy;
            }
        }

        // Check if the aligned grid matches the id_two and id_three coordinates
        if let Some(&(x, y)) = algined_grid.get(&2) {
            if x == id_two.0 && y == id_two.1 {
                if let Some(&(x3, y3)) = algined_grid.get(&3) {
                    if x3 == id_three.0 && y3 == id_three.1 {
                        // Found a valid alignment, get the aligned coordinates for the target node
                        let aligned_coordinates = algined_grid.get(&target_node).copied();
                        if let Some((x, y)) = aligned_coordinates {
                            return format!("Aligned coordinates for target node: ({}, {})", x, y);
                        }
                    }
                }
            }
        }
    }

    format!("{}", "Not found")
}
