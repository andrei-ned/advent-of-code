use std::fs;
use std::io::Error;
use std::collections::{HashMap, HashSet};

fn read_lines() -> Vec<String> {
    let contents = fs::read_to_string("input.txt")
        .expect("Failed to read file");

    let lines: Vec<String> = contents
        .lines()
        .map(String::from)
        .collect();

    lines
}

fn extract_coord(str: String) -> (i32, i32) {
    let mut split = str.split(",");
    let x = split.next().unwrap().parse::<i32>().unwrap();
    let y = split.next().unwrap().parse::<i32>().unwrap();
    (x,y)
}

fn resolve_coord(
    location: String,
    coords: &HashMap<String, (i32, i32)>,
    between: &HashMap<String, (String, String)>,
    from: &HashMap<String, (i32, i32, String)>,
    mut unknown: &mut HashSet<String>,
) -> (i32, i32) {
    println!("resolving {:?}", location);
    if coords.contains_key(&location) {
        return coords[&location];
    }
    if between.contains_key(&location) {
        let (loc1,loc2) = &between[&location];
        let (x1,y1) = resolve_coord(loc1.to_string(), &coords, &between, &from, &mut unknown);
        let (x2,y2) = resolve_coord(loc2.to_string(), &coords, &between, &from, &mut unknown);
        let (x_res,y_res) = ((x1+x2)/2,(y1+y2)/2);
        return (x_res,y_res);
    }
    if from.contains_key(&location) {
        let (x_offset,y_offset,from_loc) = &from[&location];
        let (x,y) = resolve_coord(from_loc.to_string(), &coords, &between, &from, &mut unknown);
        let (x_res,y_res) = (x+x_offset,y+y_offset);
        return (x_res,y_res);
    }

    unknown.insert(location.clone());
    println!("inserting unknown value {location:?} {:?}", unknown.contains(&location));
    // reverse from
    for (loc,(x_offset,y_offset,from_loc)) in from {
        if unknown.contains(from_loc) && *from_loc != location {
            println!("Skipping unknown location {loc:?}");
            continue;
        }
        if location == *from_loc {
            println!("found reverse from: {} is {},{} from {}", loc, x_offset, y_offset, from_loc);
            println!("{:?}", unknown);
            let (x,y) = resolve_coord(loc.to_string(), &coords, &between, &from, &mut unknown);
            let (x_res,y_res) = (x-x_offset,y-y_offset);
            return (x_res,y_res);
        }
    }
    // reverse between
    for (loc,(loc1, loc2)) in between {
        if unknown.contains(loc1) || unknown.contains(loc2) {
            println!("Skipping unknown location {loc:?}");
            continue;
        }
    }
    panic!("Did not find {:?} in any hash map", location);
}


fn main() -> Result<(), Error> {
    let lines = read_lines();
    let mut coords: HashMap<String, (i32, i32)> = HashMap::new();
    let mut between: HashMap<String, (String, String)> = HashMap::new();
    let mut from: HashMap<String, (i32, i32, String)> = HashMap::new();
    for line in lines {
        //println!("{line}");
        let mut split = line.split(" ");
        let location = split.next().unwrap().to_string();
        split.next(); // always "is"
        match split.next().unwrap() {
            "at" => {
                let coord = extract_coord(split.next().unwrap().to_string());
                //println!("at {:?}", coord);
                coords.insert(location, coord);
            },
            "between" => {
                let loc1 = split.next().unwrap();
                split.next(); // "and" 
                let loc2 = split.next().unwrap();
                between.insert(location, (loc1.to_string(), loc2.to_string()));
                //println!("between {:?} and {:?}", loc1, loc2);
            },
            x => {
                let coord = extract_coord(x.to_string());
                let (x,y) = coord;
                split.next(); // "from"
                let loc = split.next().unwrap();
                from.insert(location, (x,y,loc.to_string()));
                //println!("{coord:?} from {loc:?}");
            }
        }
    }

    //println!("initial coords = {:?}", coords);
    //println!("initial betweens = {:?}", between);
    //println!("initial froms = {:?}", from);

    let shovel_coord = resolve_coord("SHOVEL".to_string(), &coords, &between, &from, &mut HashSet::new());
    println!("SHOVEL is at {:?}", shovel_coord);
    let x_coord = resolve_coord("X".to_string(), &coords, &between, &from, &mut HashSet::new());
    println!("X is at {:?}", x_coord);
    Ok(())
}