// Day 2: Fulminating Farmland, Part 1
// Basic solution
// Time complexity: O(n)
// Space complexity: O(1)
// Where n is the number of input waypoints.

use std::fs;

const FILE_PATH: &str = "../.input";
const START: char = 'r';
const NUM_POS: u8 = 6;

// This is basically O(1), HashMap makes more sense if there are many types of waypoints
fn position(ch: char) -> Option<u8> {
    match ch {  // These values are relative, 0-5 behaves the same as 1-6
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn main() {
    let contents: String = fs::read_to_string(FILE_PATH).expect("Unable to read file");

    // This allows for multiple sets of instructions, one set per line, and also handles stripping newlines etc.
    for instruction in contents.lines() {
        let mut answer: u64 = 0;
        let mut current_position = position(START).expect("Invalid start waypoint");

        for waypoint in instruction.chars() {
            let next_position = position(waypoint).expect("Invalid waypoint");

            // Prevents underflow while wrapping around, clockwise (forward) distance only
            // The -1 ensures that moving to the same waypoint as the current position wraps around, and +1 corrects the real position afterwards
            // This can also be done as an if block, but this may be more efficient (if the compiler doesn't optimize it out anyways)
            let distance = (next_position + NUM_POS - current_position - 1) % NUM_POS + 1;
            answer += u64::from(distance);

            //println!("DEBUG: {current_position} -> {next_position} ({distance})");

            current_position = next_position;
        }
        println!("Answer: {}", answer);
    }
}
