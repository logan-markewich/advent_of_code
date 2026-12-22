use std::collections::HashSet;
use std::fs::read_to_string;

/*
Reads a list of barcodes from a file.

rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
*/
fn read_ids(file_path: &str) -> Vec<String> {
    let contents = read_to_string(file_path).expect("Could not read file");

    contents.lines().map(|line| line.to_string()).collect()
}

fn solve_barcode(barcode: &[u8]) -> u32 {
    let unique_barcodes: HashSet<u8> = barcode.iter().copied().filter(|c| *c != b'?').collect();
    let unique_count = unique_barcodes.len() as u32;

    // Iterate over windows of the barcode to find the smallest repeating window
    // that solves the barcode (remember that windows get cut off at the end!)
    let mut instruction_length = unique_count;
    if instruction_length == 0 {
        instruction_length = 1;
    }

    while instruction_length <= barcode.len() as u32 {
        let mut initial_pattern = barcode[0..instruction_length as usize].to_vec();
        let mut all_matches = true;
        // println!("Initial pattern: {}", initial_pattern);

        for cursor_pos in
            (instruction_length..barcode.len() as u32).step_by(instruction_length as usize)
        {
            // check if the current window matches the starting pattern
            for i in 0..initial_pattern.len() {
                let c = initial_pattern[i];
                let current_char = *barcode.get((cursor_pos as usize) + i).unwrap_or(&b'?');
                if current_char != b'?' && c != b'?' && current_char != c {
                    all_matches = false;
                    break;
                }
                if c == b'?' {
                    initial_pattern[i] = current_char;
                }
            }
        }

        if all_matches {
            return instruction_length;
        }

        instruction_length += 1;
    }

    // No smaller repeating pattern found, return the full barcode length
    barcode.len() as u32
}

pub fn solve(input_file: &str) -> String {
    let barcodes = read_ids(input_file);

    let mut total_instruction_length = 0;
    for barcode in barcodes {
        total_instruction_length += solve_barcode(barcode.as_bytes());
    }

    let _part_1 = format!("{:?}", total_instruction_length);

    // PART 2 -- no tweaks needed besides single line barcode, I guess rust is fast
    let barcodes = read_ids(input_file);
    let barcode = barcodes.join("");

    let total_instruction_length = solve_barcode(barcode.as_bytes());

    format!("{:?}", total_instruction_length)
}
