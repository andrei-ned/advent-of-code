use std::fs::File;
use std::io::{BufRead, BufReader, Error, ErrorKind, Read};
use std::cmp::{Reverse};

fn read<R: Read>(io: R) -> Result<Vec<i32>, Error> {
    let br = BufReader::new(io);
    br.lines()
        .map(|line| line.and_then(|v| v.parse().map_err(|e| Error::new(ErrorKind::InvalidData, e))))
        .collect()
}

fn main() -> Result<(), Error> {

    let vec = read(File::open("input.txt")?)?;
    let mut array: [i32; 1000] = [0; 1000];

    for i in 0..vec.len() {
        let elem = vec[i];
        array[elem as usize] += 1;
        //println!("{elem:?}");
    }
    //println!("array = {array:?}");

    let mut top3: Vec<(usize, i32)> = Vec::new();
    let mut bot3: Vec<(usize, i32)> = Vec::new();

    for i in 0..array.len() {
        if array[i] == 0 {
            continue;
        }
        if top3.len() < 3 {
            top3.push((i, array[i]));
            bot3.push((i, array[i]));
            top3.sort_by_key(|pair| pair.1);
            bot3.sort_by_key(|pair| Reverse(pair.1));
            continue;
        }
        //println!("{} > {}", array[]);
        if array[i] > top3[0].1 {
            top3[0] = (i, array[i]);
            top3.sort_by_key(|pair| pair.1);
        }
        if array[i] < bot3[0].1 {
            bot3[0] = (i, array[i]);
            bot3.sort_by_key(|pair| Reverse(pair.1));
        }
    }
    println!("top3 = {top3:?}");
    println!("bot3 = {bot3:?}");
    let id_mult1 = top3[0].0 * top3[1].0 * top3[2].0;
    let id_mult2 = bot3[0].0 * bot3[1].0 * bot3[2].0;
    println!("part 1 solution = {id_mult1}");
    println!("part 2 solution = {id_mult2}");
    Ok(())
}