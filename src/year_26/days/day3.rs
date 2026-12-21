use std::collections::HashSet;
use std::fs::read_to_string;

/*
Reads a tree map from a file.

Records the X/Y coordinates of each tree encountered.

Top-left is (0, 0), with X increasing to the right and Y increasing downward.
*/
fn read_map(file_path: &str) -> Vec<Vec<char>> {
    let contents = read_to_string(file_path).expect("Could not read file");
    let mut map = Vec::new();

    for (y_pos, line) in contents.lines().enumerate() {
        map.push(Vec::new());
        for ch in line.chars() {
            map[y_pos].push(ch);
        }
    }

    map
}

/*
Reads a tree map from a file.

Records the X/Y coordinates of each tree encountered.

Top-left is (0, 0), with X increasing to the right and Y increasing downward.
*/
fn read_map_coords(file_path: &str) -> HashSet<(i32, i32)> {
    let contents = read_to_string(file_path).expect("Could not read file");
    let mut coords = HashSet::new();

    for (y_pos, line) in contents.lines().enumerate() {
        for (x_pos, ch) in line.chars().enumerate() {
            if ch == '#' {
                coords.insert((x_pos as i32, y_pos as i32));
            }
        }
    }

    coords
}

pub fn solve(input_file: &str) -> String {
    /*
    Approximate approach: iterate over the map

    At every tree, check if there is a tree to the right. If there is, we also know
    the coordinates to the next to trees (if the exist).

    For example:
      (1, 1) has a tree, so we can right and see (3, 1) has a tree as well.
      From there, we know that only (1, 3) and (3, 3) can form a square with the previous trees.
     */

    /*
    --- PART 1 ---
    let map = read_map(input_file);

    let mut num_squares = 0;
    for (y_pos, row) in map.iter().enumerate() {
        if y_pos + 1 >= map.len() {
            continue;
        }

        let mut possible_squares = Vec::new();
        for (x_pos, &ch) in row.iter().enumerate() {
            if ch == '#' {
                for &(prev_x, prev_y) in &possible_squares {
                    // Check if a square can be formed with the previous tree
                    let y_row_idx = prev_y + x_pos - prev_x;
                    if y_row_idx >= map.len() {
                        continue;
                    }

                    println!("Checking square with top-left ({}, {}), top-right ({}, {}), bottom-left ({}, {}), bottom-right ({}, {})", prev_x, prev_y, x_pos, y_pos, prev_x, y_row_idx, x_pos, y_row_idx);
                    let y_row: &Vec<char> = &map[y_row_idx];
                    let coord_bottom_left = y_row[prev_x];
                    let coord_bottom_right = y_row[x_pos];

                    if coord_bottom_left == '#' && coord_bottom_right == '#' {
                        num_squares += 1;
                    }
                }
            }
            if ch == '#' {
                possible_squares.push((x_pos, y_pos));
            }
        }
    }
    */

    let coords = read_map_coords(input_file);

    let mut num_squares = 0;
    for (x1, y1) in &coords {
        for (x2, y2) in &coords {
            if x1 == x2 && y1 == y2 {
                continue;
            }

            let dx = x2 - x1;
            let dy = y2 - y1;

            // Check if the other two corners of the square exist
            if coords.contains(&(x2 - dy, y2 + dx)) && coords.contains(&(x1 - dy, y1 + dx)) {
                num_squares += 1;
            }
        }
    }

    // Instead of keeping track of all squares, we over-counted by 4
    num_squares /= 4;

    format!("{}", num_squares)
}
