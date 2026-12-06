// Day 3: Foggy Forest, Part 1
// Basic solution
// Time complexity: O(n * u * min(n, u))
// Space complexity: O(n * u)
// Where n is the number of rows, and u is the number of columns

// Notes: Since our input will be square, this is essentially n^3
// Notes: This solution is bad (optimization wise), I'm almost certain there's a mathematical solution (involving dot product?) that I can't recall at the moment
// Notes: There's also a bunch of technical (non-logical/algorithm) optimizations like improving the reader, doing SIMD, binary array instead of char, etc.

use std::fs;

const FILE_PATH: &str = "../.input";
const TREE: char = '#';
const _GROUND: char = '.';

fn main() {
    let contents: String = fs::read_to_string(FILE_PATH).expect("Unable to read file");

    let mut forest:Vec<Vec<char>> = Vec::new();

    for line in contents.lines() {
        let mut row: Vec<char> = Vec::new();
        for ch in line.chars() {
            row.push(ch);
        }
        forest.push(row);
    }

    //println!("DEBUG: {forest:?}");

    let height: usize = forest.len();
    let width: usize = forest[0].len();
    let mut answer: u64 = 0;

    //println!("DEBUG: Forest is {width}x{height}");

    for (i, row) in forest.iter().enumerate() {
        for (j, tile) in row.iter().enumerate() {
            if *tile == TREE {
                //println!("DEBUG: init forest[{i}][{j}] == {tile}");
                let mut diag_i = i+1;
                let mut diag_j = j+1;
                while diag_i < height && diag_j < width {
                    if forest[diag_i][diag_j] == TREE {  // Diagonal contains tree
                        //println!("DEBUG: diag forest[{diag_i}][{diag_j}] == {}", forest[diag_i][diag_j]);
                        if forest[i][diag_j] == TREE {
                            //println!("DEBUG: top-corner forest[{i}][{diag_j}] == {}", forest[i][diag_j]);
                            if forest[diag_i][j] == TREE {
                            //println!("DEBUG: bot-corner forest[{diag_i}][{j}] == {}", forest[diag_i][j]);
                                answer += 1;
                            }
                        }
                    }
                    diag_i += 1;
                    diag_j += 1;
                }
            }
        }
    }

    println!("Answer: {}", answer);
}
