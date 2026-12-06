use std::fs;
use std::io::Error;
use std::convert::TryInto;

fn read_lines() -> Vec<String> {
    let contents = fs::read_to_string("input.txt")
        .expect("Failed to read file");

    let lines: Vec<String> = contents
        .lines()
        .map(String::from)
        .collect();

    lines
}

fn solve_barcode(barcode_str: &String) -> i32 {
    let barcode = barcode_str.as_bytes();
    for pattern_len in 1..barcode.len() {
        let mut pattern: Vec<u8> = vec![b'?'; pattern_len];
        let mut found = true;
        for i in 0..barcode.len() {
            let pattern_i = i % pattern_len;
            if barcode[i] == b'?' {
                continue;
            }
            if pattern[pattern_i] == b'?' {
                pattern[pattern_i] = barcode[i];
                continue;
            }
            if pattern[pattern_i] != barcode[i] {
                found = false;
                break;
            }
        }
        if found {
            return pattern_len.try_into().unwrap()
        }
    }
    barcode.len().try_into().unwrap()
}

fn main() -> Result<(), Error> {
    let barcodes = read_lines();
    let mut sum = 0;
    for barcode in &barcodes {
        sum += solve_barcode(barcode);
    }
    println!("part one: {sum}");

    let input = fs::read_to_string("input.txt")
        .expect("Failed to read file");
    let full_barcode = input.replace(['\n', '\r'], "");
    println!("part two: {}", solve_barcode(&full_barcode));
    Ok(())
}