// Day 5: Rhythmic Factory, Part 1
// Basic solution
// Time complexity: O(n^3)
// Space complexity: O(u)
// Where n is the number of buttons and u is the number of reachable unique states

// Notes: This current implementation doesn't do anything smart for the button combinations, so its quite slow

use std::fs;
use std::collections::HashSet;

const FILE_PATH: &str = "../.input";
//const BUTTON_SYMBOLS: [&str, 6] = ["", "*", "/", "->", "oct", "bksp"];
//const NUM_PRESSES: usize = 3;
const EMPTY: &str = "0";

#[derive(Debug)]
enum Button {
    Append(String),
    Multiply(i64),
    Divide(i64),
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
            Button::Multiply(s[1..].parse::<i64>().expect("invalid multiplier"))
        }
        s if s.starts_with('/') => {  // Not checking for div by 0, so be careful with input
            Button::Divide(s[1..].parse::<i64>().expect("invalid divisor"))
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
    match button {
        Button::Append(digits) => {
            if display == EMPTY {  // If empty, replace 0 instead of appending
                digits.clone()
            } else {
                format!("{display}{digits}")
            }
        }
        Button::Multiply(factor) => {
            (display.parse::<i64>().unwrap() * factor).to_string()
        }
        Button::Divide(divisor) => {
            (display.parse::<i64>().unwrap() / divisor).to_string()
        }
        Button::Replace(from, to) => {
            display.replace(from, to)
        }
        Button::Octal => {
            format!("{:o}", display.parse::<i64>().unwrap())
        }
        Button::Backspace => {
            if display.len() <= 1 {
                EMPTY.to_string()
            } else {
                display[..display.len() - 1].to_string()
            }
        }
    }
}

fn main() {
    let contents: String = fs::read_to_string(FILE_PATH).expect("Unable to read file");

    let buttons: Vec<Button> = contents
        .split_whitespace()
        .map(parse_button)
        .collect();

    let mut reachable: HashSet<String> = HashSet::from([EMPTY.to_string()]);  // HashSet to ignore duplicates

    // THIS IS VERY SLOW
    // O(n^3) !!!
    // I think the correct approach is to use BFS for the resulting states rather than going through all the buttons?
    for b1 in &buttons {
        let display1 = press(EMPTY, b1);
        reachable.insert(display1.clone());
        for b2 in &buttons {
            let display2 = press(&display1, b2);
            reachable.insert(display2.clone());
            for b3 in &buttons {
                let display3 = press(&display2, b3);
                reachable.insert(display3.clone());
            }
        }
    }

    //println!("DEBUG: reachable: {reachable:?}");

    let answer: i64 = reachable
    .iter()
    .map(|value| value.parse::<i64>().unwrap())
    .sum();

    println!("Answer: {}", answer);
}
