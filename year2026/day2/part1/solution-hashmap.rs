// Day 2: Fulminating Farmland, Part 1
// Hashmap solution
// Time complexity: O(n + u)
// Space complexity: O(u)
// Where n is the number of input waypoints and u is the number of unique waypoints

// Notes: u is constant, in this case u = 6, so its more like:
// Time complexity: O(n)
// Space complexity: O(1)
// From the main solution, but there is also additional overhead for building the HashMap, though it is more flexible

use std::fs;
use std::collections::HashMap;

const FILE_PATH: &str = "../.input";
const START: char = 'r';

fn main() {
    let waypoints: &str = "roygbv";
    let num_pos: usize = waypoints.chars().count();

    // Accessing this is avg O(1), but you'll only see real benefits if there are many types of waypoints
    let positions: HashMap<char, usize> = waypoints
        .chars()
        .enumerate()
        .map(|(index, ch)| (ch, index))
        .collect();

    let contents: String = fs::read_to_string(FILE_PATH).expect("Unable to read file");

    // This allows for multiple sets of instructions, one set per line, and also handles stripping newlines etc.
    for instruction in contents.lines() {
        let mut answer: u64 = 0;
        let mut current_position = *positions.get(&START).expect("Invalid start waypoint");

        for waypoint in instruction.chars() {
            let next_position = *positions.get(&waypoint).expect("Invalid waypoint");

            // Prevents underflow while wrapping around, clockwise (forward) distance only
            // The -1 ensures that moving to the same waypoint as the current position wraps around, and +1 corrects the real position afterwards
            // This can also be done as an if block, but this may be more efficient (if the compiler doesn't optimize it out anyways)
            let distance = (next_position + num_pos - current_position - 1) % num_pos + 1;
            answer += distance as u64;

            //println!("DEBUG: {current_position} -> {next_position} ({distance})");

            current_position = next_position;
        }
        println!("Answer: {}", answer);
    }
}
