// Day 1: Dusty Shed, Part 1
// Direct-indexed vector "optimized" solution
// Time complexity: O(n + u log u)
// Space complexity: O(u + 1,000)
// Where n is the number of IDs and u is the number of distinct IDs

// Notes: In practice this may be faster than the HashMaps since it avoids lookups, but the theoretical is about the same due to filtering/sorting
// Notes: I'm sure there's more optimization to be had

use std::fs;

const FILE_PATH: &str = "../.input";
const GET_COUNT: usize = 3;

fn main() {
    let contents: String = fs::read_to_string(FILE_PATH).expect("Unable to read file");

    let mut counts = vec![0usize; 1_000];

    for line in contents.lines() {
        let id: usize = line.parse::<usize>().expect("Invalid ID");
        counts[id] += 1;
    }

    let mut ranked: Vec<(usize, usize)> = counts
        .into_iter()
        .enumerate()
        .filter(|&(_id, count)| count > 0)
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
