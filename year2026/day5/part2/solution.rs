// Day 5: Rhythmic Factory, Part 2
// Basic solution
// Time complexity: O(n*u)
// Space complexity: O(u)
// Where n is the number of buttons and u is the number of reachable unique states

use std::fs;
use std::collections::{HashSet, VecDeque};

const FILE_PATH: &str = "../.input";
const EMPTY: &str = "0";

#[derive(Debug)]
enum Button {
    Append(String),
    Multiply(i128),
    Divide(i128),
    Replace(String, String),
    Octal,
    Backspace,
}

fn parse_button(token: &str) -> Button {
    let inner = token
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))  // I love iterators!!!
        .expect("button should be enclosed in brackets");

    match inner {
        "oct" => Button::Octal,
        "bksp" => Button::Backspace,
        s if s.starts_with('*') => {
            Button::Multiply(s[1..].parse::<i128>().expect("invalid multiplier"))
        }
        s if s.starts_with('/') => {  // Not checking for div by 0, so be careful with input
            Button::Divide(s[1..].parse::<i128>().expect("invalid divisor"))
        }
        s if s.contains("->") => {
            let (from, to) = s.split_once("->").expect("invalid replacement");
            Button::Replace(from.to_string(), to.to_string())
        }
        s => Button::Append(s.to_string()),
    }
}

// I originally made separate functions for each button, but that sucked (also was pre-enum, idk what I was cooking)
// I was also originally mutating a single String in-place for the "display" but that was also buns
fn press(display: &str, button: &Button) -> String {
    let new_display = match button {
        Button::Append(digits) => {
            if display == EMPTY {  // If empty, replace 0 instead of appending
                digits.clone()
            } else {
                format!("{display}{digits}")
            }
        }
        Button::Multiply(factor) => {
            (display.parse::<i128>().unwrap() * factor).to_string()
        }
        Button::Divide(divisor) => {
            (display.parse::<i128>().unwrap() / divisor).to_string()
        }
        Button::Replace(from, to) => {
            display.replace(from, to)
        }
        Button::Octal => {
            format!("{:o}", display.parse::<i128>().unwrap())
        }
        Button::Backspace => {
            if display.len() <= 1 {
                EMPTY.to_string()
            } else {
                display[..display.len() - 1].to_string()
            }
        }
    };

    // New safety feature
    if new_display.len() > 4 {
        display.to_string()
    } else {
        new_display
    }
}

fn main() {
    let contents: String = fs::read_to_string(FILE_PATH).expect("Unable to read file");

    let buttons: Vec<Button> = contents
        .split_whitespace()
        .map(parse_button)
        .collect();

    let mut reachable: HashSet<String> = HashSet::from([EMPTY.to_string()]);  // HashSet to ignore duplicates
    let mut displays_queue = VecDeque::from([EMPTY.to_string()]);  // VecDeque is a solid improvement here since double sided, and we pop_front

    // Better BFS solution
    while let Some(display) = displays_queue.pop_front() {  // Repeats until no more reachable states rather than a button limit
        for button in &buttons {
            let next = press(&display, button);

            if reachable.insert(next.clone()) {  // Only traverse/expand routes once
                displays_queue.push_back(next);
            }
        }
    }

    //println!("DEBUG: reachable: {reachable:?}");

    let answer: i128 = reachable
    .iter()
    .map(|value| value.parse::<i128>().unwrap())
    .sum();

    println!("Answer: {}", answer);
}
