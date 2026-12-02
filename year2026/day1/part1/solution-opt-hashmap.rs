// Day 1: Dusty Shed, Part 1
// HashMap "optimized" solution
// Time complexity: O(n + u log u)
// Space complexity: O(u)
// Where n is the number of IDs and u is the number of distinct IDs

// Notes: This was about as expected, close to the best you can get "In Theory"?
// Notes: This is more versatile than the fixed-indexing one, and would win over other solutions when the indexes are large/sparse
// Notes: I'm sure there's more optimization to be had

use std::fs;
use std::collections::HashMap;

const FILE_PATH: &str = "../.input";
const GET_COUNT: usize = 3;

fn main() {
    let contents: String = fs::read_to_string(FILE_PATH).expect("Unable to read file");

    let mut counts: HashMap<usize, usize> = HashMap::new();

    for line in contents.lines() {
        let id: usize = line.parse().expect("Invalid ID");
        *counts.entry(id).or_default() += 1;
    }

    let mut ranked: Vec<(usize, usize)> = counts
    .into_iter()
    .collect();

    ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1));

    let answer: u64 = ranked
        .iter()
        .take(GET_COUNT)
        .map(|&(id, _count)| id as u64)
        .product();

    //println!("DEBUG: {:?}", counts);
    //println!("DEBUG: {:?}", ranked);
    println!("Answer: {}", answer);
}
