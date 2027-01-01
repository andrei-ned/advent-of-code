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

fn extract_input() -> (String, i64, i64) {
    let lines = read_lines();
    let seed = extract_second_part_from_line(&lines[0]);
    let start = extract_second_part_from_line(&lines[1]).parse().unwrap();
    let length = extract_second_part_from_line(&lines[2]).parse().unwrap();
    (seed,start,length)
}

fn find_pw_char(str: &String, idx: i64) -> char {
    let l = str.len() as i64;
    if idx < l {
        return str.chars().nth(idx.try_into().unwrap()).expect("Couldn't cast i64 into string index??");
    }
    let x = idx-l;
    let step_idx;
    if x == 0 {
        step_idx = 0;
    } else {
        step_idx = ((-1.0 + ((1 + 8 * x) as f64).sqrt()) / 2.0).floor() as i64;
    }
    let step_start = l + (step_idx*step_idx + step_idx) / 2;
    let offset = idx - step_start;
    let offset_reverse = step_idx - offset;
    let target = step_idx + offset_reverse;
    //println!("step_idx = {:?}, step_start = {step_start:?}, target = {target:?}", step_idx);
    return find_pw_char(str, target);
}

fn get_password(str: &String, start: i64, length: i64) -> String {
    let mut pw: String = "".to_string();
    for k in start..start+length {
        let ch = find_pw_char(str, k);
        pw.push(ch);
    }
    return pw;
}

fn main() -> Result<(), Error> {
    let (seed, start, length) = extract_input();
    println!("seed: {:?}, start: {:?}, len: {:?}", seed, start, length);

    // --- commented out first part 1 attempt ---
    // let target_len = (start+length).try_into().unwrap();
    // let mut extended_seed = seed.clone();
    // let mut i = 0;
    // while extended_seed.len() < target_len {
    //     //println!("#== Step {:?} ==#", i+1);
    //     let substr = extended_seed
    //         .get(i..i + i + 1)
    //         .unwrap()
    //         .chars()
    //         .rev()
    //         .collect::<String>();
    //     //println!("substring: {:?}", substr);
    //     extended_seed += &substr;
    //     //println!("{:?}", extended_seed);
    //     i += 1;
    // }

    // let password = extended_seed.get(start-1..start-1 + length);
    // println!("password = {:?}", password);

    // part 2
    let real_start: i64 = start + 100000000000000;

    let pass1 = get_password(&seed, start-1, length);
    println!("Part one: {pass1:?}");
    let pass2 = get_password(&seed, real_start-1, length);
    println!("Part two: {pass2:?}");

    // for x in 0..50 {
    //     let test = find_pw_char(&seed, x);
    //     println!("test{x}={:?}", test);
    // }
    Ok(())
}