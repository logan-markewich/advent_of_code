use std::fs::read_to_string;
use std::collections::HashMap;


/*
Reads a list of IDs from a file.

Each line in the file has a format like:
57
57
55
*/
fn read_ids(file_path: &str) -> HashMap<String, i32> {
    let contents = read_to_string(file_path).expect("Could not read file");
    let mut counts = HashMap::new();    
    
    for line in contents.lines() {
        let cur_count = counts.entry(line.to_string()).or_insert(0);
        *cur_count += 1;
    }

    counts
}

pub fn solve(input_file: &str) -> String {
    let counts = read_ids(input_file);
    let mut sorted_counts: Vec<_> = counts.iter().collect();
    sorted_counts.sort_by(|a, b| a.1.cmp(b.1));

    let top_3: Vec<_> = sorted_counts.into_iter().take(3).collect(); 
    println!("{:?}", top_3);
    let total: i32 = top_3
      .into_iter()
      .map(|(val, _)| val.parse::<i32>())
      .product::<Result<i32, _>>()
      .expect("non-numeric ID");
    
    format!("{:?}", total)
}
