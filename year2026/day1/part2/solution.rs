// Day 1: Dusty Shed, Part 2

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
        let id = line.parse::<u32>().expect(&format!("Error while parsing line '{line}'"));  // Convert line string to u32 
        // NOTE: also slower/unnecessary, you only need to convert the 3 you perform product() on
        ids.entry(id).and_modify(|count| *count += 1).or_insert(1);  // Either creates new key or increments value
    }

    let mut ids_vec: Vec<(&u32, &u32)> = ids.iter().collect();  // Convert HashMap to Vec
    ids_vec.sort_by(|a, b| a.1.cmp(&b.1));  // Sort (by value) in descending order

    let answer: u64 = ids_vec.iter().take(GET_COUNT).map(|(id, _count)| u64::from(**id)).product();  // Gets first 3 key:value pairs, multiplies the key(ids) to get the solution
    // NOTE: Formatting?

    //println!("DEBUG: {:?}", ids);
    //println!("DEBUG: {:?}", ids_vec);
    println!("Answer: {}", answer);  // 39373224
}
