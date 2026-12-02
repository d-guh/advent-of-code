// Day 1: Dusty Shed, Part 2
// Basic solution
// Time complexity: O(n + u log u)
// Space complexity: O(u)
// Where n is the number of IDs and u is the number of distinct IDs

// Notes: This is ok for this puzzle, the u log u is from sorting the ids HashMap.
// Notes: A normal vec could be a better approach here, especially with the small number/size of IDs (you could do fixed-size for additional improvements!)
// Notes: Further optimizations could be made even within this solution, like not building the full sorted_ids Vec

use std::fs;
use std::collections::HashMap;

const FILE_PATH: &str = "../.input";
const GET_COUNT: usize = 3;

fn main() {
    let contents: String = fs::read_to_string(FILE_PATH).expect("Unable to read file");

    let mut ids: HashMap<u32, u32> = HashMap::new();  // HashMap for unordered insert
    // NOTE: HashMap may be slower/unnecessary here, use Vec<(u32, u32)>?
    // NOTE: I forgot Rust tuples aren't immutable... (I may use a struct anyways for readability)

    for line in contents.lines() {
        let id = line.parse::<u32>().expect("Error while parsing");  // Convert line string to u32 
        ids.entry(id).and_modify(|count| *count += 1).or_insert(1);  // Either creates new key:value or increments value
    }

    let mut sorted_ids: Vec<(&u32, &u32)> = ids.iter().collect();  // Convert HashMap to Vec
    sorted_ids.sort_unstable_by(|a, b| a.1.cmp(&b.1));  // Sort (by value) in descending order

    let answer: u64 = sorted_ids
        .iter()
        .take(GET_COUNT)  // Gets first 3 key:value pairs
        .map(|(id, _count)| u64::from(**id))  //  Gets first 3 keys (ids) and casts to u64 just in case
        .product();  // Multiplies the keys (ids) to get the answer

    //println!("DEBUG: {:?}", ids);
    //println!("DEBUG: {:?}", sorted_ids);
    println!("Answer: {}", answer);
}
