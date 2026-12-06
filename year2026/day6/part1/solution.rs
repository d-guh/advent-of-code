// Day 6: Obscured Airfield, Part 1
// Basic solution
// Time complexity: O(n^2)
// Space complexity: O(n+u)
// Where n is the number of lights, and u is the number of unique connections

// Notes: Using BFS again similar to day5, makes sense since our input seems relatively sparse
// Notes: The major difference is we run BFS once per light, so O(n(n+u)), which becomes O(n^2) since u is O(n)

use std::fs;
use std::collections::{HashMap, VecDeque};

const FILE_PATH: &str = "../.input";

fn main() {
    let contents: String = fs::read_to_string(FILE_PATH).expect("Unable to read file");

    // Using adjacency list, I briefly considered an adjacency matrix but that would waste a bunch of memory since our input is sparse
    // also we are essentially already given the adjacency list as our input (note only in one-direction though, we add to both IDs to represent undirected later)
    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();

    for line in contents.lines() {
        let (from, connections) = line.split_once('-').expect("Unable to parse input");
        let from: u32 = from.parse::<u32>().expect("Invalid light ID");  // You could use string IDs too

        // This would be necessary if we had lights with no connections
        //graph.entry(from).or_default();

        for connection in connections.split(',') {
            let to: u32 = connection.parse::<u32>().expect("Invalid connection ID");

            // Undirected
            graph.entry(from).or_default().push(to);
            graph.entry(to).or_default().push(from);
        }
    }

    // This originally used u32::MAX and usize::MAX, but i think Option does a better job representing nothing/worst case
    let mut best: Option<(u32, usize)> = None;

    // BFS for each starting point/light
    for &start in graph.keys() {
        let mut distances: HashMap<u32, usize> = HashMap::new();
        let mut queue: VecDeque<u32> = VecDeque::new();

        distances.insert(start, 0);  // Distance from self is 0
        queue.push_back(start);  // Start at self for BFS

        // BFS for the current light
        // Repeats until no more reachable states/lights from this light (not just adjacent!)
        while let Some(current) = queue.pop_front() {
            let next_distance = distances[&current] + 1;  // Adjacent lights are 1 distance apart

            // Checks all adjacent lights for the current light
            for &connection in &graph[&current] {
                // Only traverse/expand routes once
                // lol, there may be a better way to check vacant
                if let std::collections::hash_map::Entry::Vacant(entry) = distances.entry(connection) {
                    entry.insert(next_distance);
                    queue.push_back(connection);
                }
            }
        }

        // This shouldn't happen but, ya know
        //if distances.len() != graph.len() {
        //    panic!("graph is disconnected");
        //}

        // Current light's maximum shortest-path distance (farthest light)
        let farthest_distance = *distances.values().max().unwrap();

        // Keep light with smallest maximum distance (center)
        if best.map_or(true, |(_best_id, best_distance)| farthest_distance < best_distance) {
            best = Some((start, farthest_distance))
        }
    }

    let (id, distance) = best.unwrap();
    println!("Answer: Middle light: {id} (max distance: {distance})");
}
