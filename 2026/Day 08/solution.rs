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

fn extract_second_part_from_line(line: &String) -> String {
    let mut split = line.split(": ");
    split.next();
    let x = split.next().unwrap();
    x.to_string()
}

fn extract_input() -> (String, usize, usize) {
    let lines = read_lines();
    let seed = extract_second_part_from_line(&lines[0]);
    let start = extract_second_part_from_line(&lines[1]).parse().unwrap();
    let length = extract_second_part_from_line(&lines[2]).parse().unwrap();
    (seed,start,length)
}

fn main() -> Result<(), Error> {
    let (seed, start, length) = extract_input();
    println!("seed: {:?}, start: {:?}, len: {:?}", seed, start, length);

    let target_len = (start+length).try_into().unwrap();
    let mut extended_seed = seed;
    let mut i = 0;
    while extended_seed.len() < target_len {
        println!("#== Step {:?} ==#", i+1);
        let substr = extended_seed
            .get(i..i + i + 1)
            .unwrap()
            .chars()
            .rev()
            .collect::<String>();
        println!("substring: {:?}", substr);
        extended_seed += &substr;
        println!("{:?}", extended_seed);
        i += 1;
    }

    let password = extended_seed.get(start-1..start-1 + length);
    println!("password = {:?}", password);
    Ok(())
}