use std::fs;
use std::io::Error;
use std::collections::hash_map::{HashMap, Entry};

fn map_inc(map: &mut HashMap<char, i32>, k: char) {
    *map.entry(k).or_default() += 1;
}

fn map_dec(map: &mut HashMap<u64, usize>, k: u64) {
    if let Entry::Occupied(entry) = map.entry(k).and_modify(|x| *x = x.saturating_sub(1)) {
        if *entry.get() == 0 {
            entry.remove();
        }
    }
}

fn main() -> Result<(), Error> {
    let path = fs::read_to_string("input.txt")
        .expect("Should have been able to read the file");

    //println!("input = {path:?}");

    let pattern = "roygbv";
    let field = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5),
    ]);
    let mut instruction_counts = HashMap::new();
    
    // --- Part 1 ---
    let mut current_pos = 'r';
    let mut total_dist = 0;
    for c in path.chars() {
        map_inc(&mut instruction_counts, c); // set up part 2
        let idx_curr = field.get(&current_pos).ok_or("Oops").unwrap();
        let idx_next = field.get(&c).ok_or("Oops").unwrap();
        let dist;
        let diff = idx_next - idx_curr;
        if diff > 0 {
            dist = diff;
        } else {
            dist = 6 + diff;
        }
        total_dist += dist;
        //println!("{current_pos} to {c} = {dist:?}");

        current_pos = c;
    }
    // ------

    println!("part 1 = {total_dist:?}");

    // --- Part 2 ---
    //println!("{instruction_counts:?}");
    current_pos = 'r';
    total_dist = 0;
    let mut stepsLeft = path.len();
    while stepsLeft > 0 {
        // pick the best option and add to total_dist
        // TODO
        stepsLeft = stepsLeft - 1;
    }

    println!("part 2 = {total_dist:?}");
    // ------

    Ok(())
}