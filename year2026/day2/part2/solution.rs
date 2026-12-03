// Day 2: Fulminating Farmland, Part 2
// Basic solution
// Time complexity: O(n)
// Space complexity: O(1)
// Where n is the number of input waypoints.

// Notes: A bit more is going on than part 1, but it still scales linearly
// exact would be O(n * u) where n is input waypoints and u is types of waypoints, since we loop again for each type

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
        let mut counts: [u64; NUM_POS as usize] = [0; NUM_POS as usize];

        // Count input and build array of counts (time to GREED)
        for waypoint in instruction.chars() {
            let pos: u8 = position(waypoint).expect("Invalid waypoint");
            counts[pos as usize] += 1;
        }

        let mut answer: u64 = 0;
        let mut remaining: usize = instruction.chars().count();
        let mut current_position: u8 = position(START).expect("Invalid start waypoint");

        while remaining > 0 {
            let mut best_position: Option<u8> = None;
            let mut best_distance: u8 = 0;

            for candidate in 0..NUM_POS {
                if counts[candidate as usize] == 0 {
                    continue;
                }

                // Prevents underflow while wrapping around, clockwise (forward) distance only
                // The -1 ensures that moving to the same waypoint as the current position wraps around, and +1 corrects the real position afterwards
                // This can also be done as an if block, but this may be more efficient (if the compiler doesn't optimize it out anyways)
                let distance = (candidate + NUM_POS - current_position - 1) % NUM_POS + 1;

                // Greedy, iterate and update to find the best position
                if distance > best_distance {
                    best_distance = distance;
                    best_position = Some(candidate);
                }
            }

            // semi-redundant check for if we did an extra loop (remaining != 0 but no more candidates)
            let next_position = best_position.expect("No remaining waypoints");
            counts[next_position as usize] -= 1;  // Decrease the remaining counts for the waypoint/position we used
            remaining -= 1;  // Decrease total remaining

            answer += u64::from(best_distance);

            //println!("DEBUG: {current_position} -> {next_position} ({best_distance})");

            current_position = next_position;
        }
        println!("Answer: {}", answer);
    }
}
