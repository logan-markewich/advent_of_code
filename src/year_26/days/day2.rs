use std::collections::HashMap;
use std::fs::read_to_string;

/*
Converts chars to a number representation to enable math
*/
fn to_code(c: char) -> Option<i32> {
    match c {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

/*
Reads a program from a file and converts it into our mapped code.
*/
fn read_program(file_path: &str) -> String {
    read_to_string(file_path).expect("Could not read file")
}

fn distance(a: i32, b: i32, code_len: i32) -> i32 {
    if a == b {
        code_len
    } else if b > a {
        b - a
    } else {
        b - a + code_len
    }
}

/*
Greedily picks the next farthest code from the remaining codes.
*/
fn next_greedy(remaining: &HashMap<i32, i32>, cur_pos: i32) -> Option<i32> {
    remaining
        .iter()
        .max_by_key(|&(pos, &_)| distance(cur_pos, *pos, 6))
        .map(|(&pos, _)| pos)
}

pub fn solve(input_file: &str) -> String {
    let program = read_program(input_file);
    let codes = program.chars().filter_map(to_code).collect::<Vec<i32>>();

    /* --- PART 1 SOLUTION ---

    let code_len = 6;
    let mut total_dist = 0;
    let mut cur_pos = 0;
    for &next_pos in &codes {
      if cur_pos == next_pos {
        total_dist += code_len;
      } else if next_pos > cur_pos {
        total_dist += next_pos - cur_pos;
      } else {
        total_dist += next_pos - cur_pos + code_len;
      }

      cur_pos = next_pos;
    }

    total_dist.to_string()
    */

    let mut cur_pos = 0;
    let mut remaining = HashMap::new();
    for &code in &codes {
        *remaining.entry(code).or_insert(0) += 1;
    }

    let mut final_program = Vec::new();
    final_program.push(cur_pos);
    *remaining.entry(cur_pos).or_insert(0) -= 1;
    if remaining[&cur_pos] == 0 {
        remaining.remove(&cur_pos);
    }

    while !remaining.is_empty() {
        if let Some(next_pos) = next_greedy(&remaining, cur_pos) {
            final_program.push(next_pos);
            *remaining.entry(next_pos).or_insert(0) -= 1;
            if remaining[&next_pos] == 0 {
                remaining.remove(&next_pos);
            }
        }
    }

    let code_len = 6;
    let mut total_dist = 0;
    for &next_pos in &final_program {
        if cur_pos == next_pos {
            total_dist += code_len;
        } else if next_pos > cur_pos {
            total_dist += next_pos - cur_pos;
        } else {
            total_dist += next_pos - cur_pos + code_len;
        }

        cur_pos = next_pos;
    }

    format!(
        "{}, {}",
        total_dist,
        final_program
            .iter()
            .map(|&code| match code {
                0 => 'r',
                1 => 'o',
                2 => 'y',
                3 => 'g',
                4 => 'b',
                5 => 'v',
                _ => '?',
            })
            .collect::<String>()
    )
}
