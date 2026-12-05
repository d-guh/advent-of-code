// Day 4: Perilous Pier, Part 2
// Basic solution
// Time complexity: O(n^2)
// Space complexity: O(n)
// Where n is the number of barcodes

// Notes: This one will take longer in practice since there's such a long barcode

use std::fs;

const FILE_PATH: &str = "../.input";
const _COLORS: [u8; 6] = [b'r', b'o', b'y', b'g', b'b', b'v'];
const WILDCARD: u8 = b'?';
const UNSET: u8 = b'_';

fn min_instructions(barcode: &[u8]) -> usize {
    //let display: String = barcode.iter().map(|&byte| byte as char).collect();  // DEBUG USE ONLY
    //println!("DEBUG: Starting barcode: {display}");
    for k in 1..=barcode.len() {  // k represents the length of the pattern
        let mut instructions: Vec<u8> = vec![UNSET; k];
        let mut works: bool = true;

        for (i, &ch) in barcode.iter().enumerate() {
            if ch == WILDCARD {
                continue;
            }

            let slot = &mut instructions[i % k];  // Represents repeating instructions, saves a lot of time, if we re-checked the entire sequence, we'd be n^3

            if *slot == UNSET {
                *slot = ch;
                //let display: String = instructions.iter().map(|&byte| byte as char).collect();  // DEBUG USE ONLY
                //println!("DEBUG: Updated instructions: {} ({})", display, instructions.len());
            } else if *slot != ch {
                //let display: String = instructions.iter().map(|&byte| byte as char).collect();  // DEBUG USE ONLY
                //println!("DEBUG: Failed instructions: {} ({})", display, instructions.len());
                works = false;
                break;
            }
        }

        if works {
            //let display: String = instructions.iter().map(|&byte| byte as char).collect();  // DEBUG USE ONLY
            //println!("DEBUG: Found instructions: {} ({})", display, instructions.len());
            return k;
        }
    }

    unreachable!()  // Any non-empty barcode will be valid with its full length
}

fn main() {
    let big_barcode: Vec<u8> = fs::read_to_string(FILE_PATH)
    .expect("Unable to read file")
    .chars()
    .filter(|c| *c != '\n')  // Be careful with CRLF here!
    .map(|c| c as u8)
    .collect();

    // We treat all strings as bytes (u8/ASCII) so we can access them by index
    let answer: usize = min_instructions(&big_barcode);

    println!("Answer: {}", answer);
}
