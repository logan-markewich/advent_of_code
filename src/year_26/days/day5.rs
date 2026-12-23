use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

use cached::macros::cached;
use itertools::Itertools;

#[derive(Clone, Debug, Hash, Eq, PartialEq)]
enum ButtonType {
    Append,
    Multiply,
    Divide,
    Swap,
    Octal,
    Backspace,
}

#[derive(Clone, Debug, Hash, Eq, PartialEq)]
struct Button {
    button_type: ButtonType,
    label: String,
}

impl Button {
    fn new(raw_button: &str) -> Self {
        let cleaned_raw = raw_button.trim().trim_matches(&['[', ']']);

        if cleaned_raw.contains("bksp") {
            Button {
                button_type: ButtonType::Backspace,
                label: cleaned_raw.to_string(),
            }
        } else if cleaned_raw.contains("oct") {
            Button {
                button_type: ButtonType::Octal,
                label: cleaned_raw.to_string(),
            }
        } else if cleaned_raw.contains("->") {
            Button {
                button_type: ButtonType::Swap,
                label: cleaned_raw.to_string(),
            }
        } else if cleaned_raw.contains("*") {
            Button {
                button_type: ButtonType::Multiply,
                label: cleaned_raw.to_string(),
            }
        } else if cleaned_raw.contains("/") {
            Button {
                button_type: ButtonType::Divide,
                label: cleaned_raw.to_string(),
            }
        } else {
            Button {
                button_type: ButtonType::Append,
                label: cleaned_raw.to_string(),
            }
        }
    }

    fn from_list(raw_buttons: &str) -> Vec<Self> {
        raw_buttons.split(" ").map(|raw| Button::new(raw)).collect()
    }
}

/*
Reads a list of available buttons from a file.
*/
fn read_buttons(file_path: &str) -> Vec<Button> {
    read_to_string(file_path)
        .expect("Could not read file")
        .split(" ")
        .map(|raw| Button::new(raw))
        .collect()
}

#[cached(max_size = 100_000, ttl_secs = 60)]
fn press_button(button: &Button, current_value: &str) -> String {
    match button.button_type {
        ButtonType::Append => {
            if current_value == "0" {
                format!("{}", button.label)
            } else if current_value.len() >= 4 {
                current_value.to_string()
            } else {
                format!("{}{}", current_value, button.label)
            }
        }
        ButtonType::Multiply => {
            let current_num = current_value.parse::<i64>().unwrap_or(0);
            let factor = button
                .label
                .strip_prefix('*')
                .unwrap_or(&button.label)
                .parse::<i64>()
                .unwrap_or(1);
            let new_value = (current_num * factor).to_string();

            if new_value.len() > 4 {
                current_value.to_string()
            } else {
                new_value
            }
        }
        ButtonType::Divide => {
            let current_num = current_value.parse::<i64>().unwrap_or(0);
            let divisor = button
                .label
                .strip_prefix('/')
                .unwrap_or(&button.label)
                .parse::<i64>()
                .unwrap_or(1);
            (current_num / divisor).to_string()
        }
        ButtonType::Swap => {
            let (target, replacement) = button
                .label
                .split_once("->")
                .expect("swap button label must contain '->'");
            current_value.replace(target, replacement)
        }
        ButtonType::Octal => {
            let current_num = current_value.parse::<i64>().unwrap_or(0);
            let new_value = format!("{:o}", current_num);
            if new_value.len() > 4 {
                current_value.to_string()
            } else {
                new_value
            }
        }
        ButtonType::Backspace => {
            let mut chars: Vec<char> = current_value.chars().collect();
            chars.pop();
            if chars.is_empty() {
                chars.push('0');
            }
            chars.into_iter().collect()
        }
    }
}

pub fn solve(input_file: &str) -> String {
    let buttons = read_buttons(input_file);
    let mut numbers = HashSet::new();

    // Get all numbers producible with all combinations of button presses
    for combination in std::iter::repeat_n(buttons.iter(), 3).multi_cartesian_product() {
        let mut current_value = String::from("0");
        let mut combination_str = String::new();
        for &button in &combination {
            current_value = press_button(button, &current_value);
            combination_str.push_str(&button.label);
            combination_str.push_str(", ");
            numbers.insert(current_value.to_string());
        }
    }

    let total = numbers
        .iter()
        .map(|number| {
            number
                .parse::<i64>()
                .expect("button sequence produced a non-numeric value")
        })
        .sum::<i64>();

    let _part_1 = format!("{:?}", total);

    // PART 2 -- instead of combinations, we need to keep track of reachability through trees?
    // For any starting position, any other button can be pressed.
    // This means for every reachable display state, we need all additional button presses
    // For every new state, we continue
    // Repeat states terminate?
    let mut reachable_states = HashSet::new();
    reachable_states.insert(String::from("0"));

    let mut new_states = HashSet::new();
    loop {
        for state in &reachable_states {
            for button in &buttons {
                let new_state = press_button(button, state);
                new_states.insert(new_state);
            }
        }
        if new_states.is_subset(&reachable_states) {
            break;
        }
        reachable_states.extend(new_states.drain());
    }

    format!(
        "{:?}",
        reachable_states
            .iter()
            .map(|number| {
                number
                    .parse::<i64>()
                    .expect("reachable state is not numeric")
            })
            .sum::<i64>()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_button_press() {
        let test_combinations = HashMap::from([
            ("1", "[9] [oct] [bksp]"),
            ("2", "[9] [/2] [/2]"),
            ("4", "[9] [/2]"),
            ("5", "[9] [oct] [/2]"),
            ("8", "[9] [*9] [bksp]"),
            ("9", "[9]"),
            ("11", "[9] [oct]"),
            ("13", "[9] [oct] [oct]"),
            ("36", "[9] [/2] [*9]"),
            ("40", "[9] [*9] [/2]"),
            ("49", "[9] [9] [/2]"),
            ("81", "[9] [*9]"),
            ("89", "[9] [*9] [1->9]"),
            ("99", "[9] [9]"),
            ("119", "[9] [oct] [9]"),
            ("121", "[9] [*9] [oct]"),
            ("143", "[9] [9] [oct]"),
            ("729", "[9] [*9] [*9]"),
            ("819", "[9] [*9] [9]"),
            ("891", "[9] [9] [*9]"),
            ("999", "[9] [9] [9]"),
        ]);

        for (expected, sequence) in test_combinations {
            let mut current_value = String::from("0");
            let buttons = Button::from_list(sequence);
            for button in &buttons {
                current_value = press_button(button, &current_value);
            }
            assert_eq!(current_value, expected);
        }
    }
}
