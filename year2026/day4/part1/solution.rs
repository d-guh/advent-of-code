// Day 4: Perilous Pier, Part 1
// Basic solution
// Time complexity: O(n^2)
// Space complexity: O(n)
// Where n is the number of barcodes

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
                //println!("DEBUG: Failed instructions : {} ({})", display, instructions.len());
                works = false;
                break;
            }
        }

        if works {
            //let display: String = instructions.iter().map(|&byte| byte as char).collect();  // DEBUG USE ONLY
            //println!("DEBUG: Found instructions  : {} ({})", display, instructions.len());
            return k;
        }
    }

    unreachable!()  // Any non-empty barcode will be valid with its full length
}

fn main() {
    let contents: String = fs::read_to_string(FILE_PATH).expect("Unable to read file");

    // We treat all strings as bytes (u8/ASCII) so we can access them by index
    let answer: usize = contents
        .lines()
        .map(|barcode| min_instructions(barcode.as_bytes()))
        .sum();

    println!("Answer: {}", answer);
}


// Original attempt, "works", but not with wildcards
// NOTE: Works in theory, python version of this worked, but you can't index Strings in Rust (duh)
// Scrapped and made better version above after deliberating this one anyways
/*
    for barcode in contents.lines() {
        let mut instructions: String = String::new();
        let barcode_length: usize = barcode.chars().count();
        println!("DEBUG: Starting barcode: {barcode}");
        for ch in barcode.chars() {
            instructions.push(ch);
            let mut i: usize = 0;
            let mut found: bool = false;
            let instructions_length: usize = instructions.chars().count();
            println!("DEBUG: Trying instructions: {instructions} ({instructions_length})");
            while i < barcode_length {
                if barcode[i] == WILDCARD {
                    i += 1;
                    continue;
                }
                if barcode[i] != instructions[i % instructions_length] {
                    break;
                }
                if i == barcode_length - 1 {
                    found = true;
                    break;
                }
                i += 1;
            }
            if found == true {
                println!("DEBUG: Found instructions: {instructions} ({instructions_length})");
                answer += instructions_length as u64;
                break;
            }
        }
    }
*/
