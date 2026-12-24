mod year_25;
mod year_26;

use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        eprintln!("Usage: {} <year> <day> <input_file>", args[0]);
        return;
    }

    let year = &args[1];
    let day = &args[2];
    let input_file = &args[3];

    if year == "25" {
        match day.as_str() {
            "day1" => println!("{}", year_25::days::day1::solve(input_file)),
            "day2" => println!("{}", year_25::days::day2::solve(input_file)),
            "day3" => println!("{}", year_25::days::day3::solve(input_file)),
            "day4" => println!("{}", year_25::days::day4::solve(input_file)),
            "day5" => println!("{}", year_25::days::day5::solve(input_file)),
            _ => eprintln!("Unknown day {} in year {}", day, year),
        }
    } else if year == "26" {
        match day.as_str() {
            "day1" => println!("{}", year_26::days::day1::solve(input_file)),
            "day2" => println!("{}", year_26::days::day2::solve(input_file)),
            "day3" => println!("{}", year_26::days::day3::solve(input_file)),
            "day4" => println!("{}", year_26::days::day4::solve(input_file)),
            "day5" => println!("{}", year_26::days::day5::solve(input_file)),
            "day6" => println!("{}", year_26::days::day6::solve(input_file)),
            _ => eprintln!("Unknown day {} in year {}", day, year),
        }
    } else {
        eprintln!("unknown year: {}", year)
    }
}
