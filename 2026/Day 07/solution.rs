use std::fs;
use std::io::Error;
use std::collections::{HashMap, HashSet};

struct ScopeExit<F: FnOnce()> {
    f: Option<F>,
}

impl<F: FnOnce()> ScopeExit<F> {
    fn new(f: F) -> Self {
        Self { f: Some(f) }
    }
}

impl<F: FnOnce()> Drop for ScopeExit<F> {
    fn drop(&mut self) {
        if let Some(f) = self.f.take() {
            f();
        }
    }
}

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
    mut coords: &mut HashMap<String, (i32, i32)>,
    between: &HashMap<String, Vec<(String, String)>>,
    from: &HashMap<String, Vec<(i32, i32, String)>>,
    mut explored: &mut HashSet<String>,
) -> Option<(i32, i32)> {
    let _guard = ScopeExit::new(|| {
        //println!("Leaving scope!");
    });
    explored.insert(location.clone());
    //println!("resolving {:?}", location);
    if coords.contains_key(&location) {
        return Some(coords[&location]);
    }
    if between.contains_key(&location) {
        for (loc1,loc2) in &between[&location] {
            if explored.contains(loc1) || explored.contains(loc2) {
                //println!("skipping explored in between {loc1:?} or {loc2:?}");
                continue;
            }
            let Some((x1,y1)) = resolve_coord(loc1.to_string(), &mut coords, &between, &from, &mut explored)
            else { continue; };
            let Some((x2,y2)) = resolve_coord(loc2.to_string(), &mut coords, &between, &from, &mut explored)
            else { continue; };
            let (x_res,y_res) = ((x1+x2)/2,(y1+y2)/2);
            coords.insert(location, (x_res,y_res));
            return Some((x_res,y_res));
        }
    }
    if from.contains_key(&location) {
        for (x_offset,y_offset,from_loc) in &from[&location] {
            if explored.contains(from_loc) {
                //println!("skipping explored from {from_loc:?}");
                continue;
            }
            let Some((x,y)) = resolve_coord(from_loc.to_string(), &mut coords, &between, &from, &mut explored)
            else { continue; };
            let (x_res,y_res) = (x+x_offset,y+y_offset);
            coords.insert(location, (x_res,y_res));
            return Some((x_res,y_res));
        }
    }

    //explored.insert(location.clone());
    //println!("inserting explored value {location:?} {:?}", explored.contains(&location));
    // reverse from
    for (loc,vec) in from {
        if explored.contains(loc) {
            //println!("Skipping explored location {loc:?} (reverse from)");
            continue;
        }
        for (x_offset,y_offset,from_loc) in vec {
            if location == *from_loc {
                //println!("from loc iteration: {from_loc:?}, {location:?}");
                // if explored.contains(from_loc) && *from_loc != location {
                //     println!("Skipping explored location {loc:?}");
                //     continue;
                // }
                //println!("found reverse from: {} is {},{} from {}", loc, x_offset, y_offset, from_loc);
                //println!("{:?}", explored);
                let Some((x,y)) = resolve_coord(loc.to_string(), &mut coords, &between, &from, &mut explored)
                else { continue; };
                let (x_res,y_res) = (x-x_offset,y-y_offset);
                coords.insert(location, (x_res,y_res));
                return Some((x_res,y_res));
            }
        }
}
    // reverse between
    // HVHQ is between RFVNSW and HR
    for (loc,vec) in between {
        if explored.contains(loc) {
            //println!("Skipping explored location {loc:?} (reverse between)");
            continue;
        }
        for (loc1, loc2) in vec {
            // x_mid = (x1+x2)/2
            // x2 = 2*x_mid + x1
            let (x1,y1): (i32,i32);
            if *loc1 == location && !explored.contains(loc2) {
                //println!("found reverse between: {} is between {},{}", loc, loc1, loc2);
                let Some((a,b)) = resolve_coord(loc2.to_string(), &mut coords, &between, &from, &mut explored)
                else { continue; };
                (x1,y1) = (a,b);
            } else if *loc2 == location && !explored.contains(loc1) {
                //println!("found reverse between: {} is between {},{}", loc, loc1, loc2);
                let Some((a,b)) = resolve_coord(loc1.to_string(), &mut coords, &between, &from, &mut explored)
                else { continue; };
                (x1,y1) = (a,b);
            } else {
                continue;
            }
            let Some((x_mid,y_mid)) = resolve_coord(loc.to_string(), &mut coords, &between, &from, &mut explored)
            else { continue; };
            let (x_res,y_res) = (2*x_mid+x1,2*y_mid+y1);
            coords.insert(location, (x_res,y_res));
            return Some((x_res,y_res));
        }
    }
    //println!("Did not find {:?} in any hash map", location);
    None
}


fn main() -> Result<(), Error> {
    let lines = read_lines();
    let mut coords: HashMap<String, (i32, i32)> = HashMap::new();
    let mut between: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let mut from: HashMap<String, Vec<(i32, i32, String)>> = HashMap::new();
    let mut all_locations: HashSet<String> = HashSet::new();

    for line in lines {
        //println!("{line}");
        let mut split = line.split(" ");
        let location = split.next().unwrap().to_string();
        all_locations.insert(location.clone());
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
                all_locations.insert(loc1.to_string());
                all_locations.insert(loc2.to_string());
                //between.insert(location, (loc1.to_string(), loc2.to_string()));
                between.entry(location).or_default().push((loc1.to_string(), loc2.to_string()));
                //println!("between {:?} and {:?}", loc1, loc2);
            },
            x => {
                let coord = extract_coord(x.to_string());
                let (x,y) = coord;
                split.next(); // "from"
                let loc = split.next().unwrap();
                all_locations.insert(loc.to_string());
                //from.insert(location, (x,y,loc.to_string()));
                from.entry(location.clone()).or_default().push((x,y,loc.to_string()));
                // reverse:
                from.entry(loc.to_string()).or_default().push((-x,-y,location.to_string()));
                //println!("{coord:?} from {loc:?}");
            }
        }
    }

    //println!("initial coords = {:?}", coords);
    //println!("initial betweens = {:?}", between);
    //println!("initial froms = {:?}", from);

    let shovel_coord = resolve_coord("SHOVEL".to_string(), &mut coords, &between, &from, &mut HashSet::new());
    println!("SHOVEL is at {:?}", shovel_coord);

    // add some more entries to from if betweens look the same
    for (m1,vec1) in &between {
        for (a1, b1) in vec1 {
            for (m2,vec2) in &between {
                for (a2, b2) in vec2 {
                    if        m1 == m2 && a1 == a2 && b1 != b2 {
                        println!("found out {} and {} are the same", b1, b2);
                        from.entry(b1.to_string()).or_default().push((0,0,b2.to_string()));
                        from.entry(b2.to_string()).or_default().push((0,0,b1.to_string()));
                    } else if m1 == m2 && a1 != a2 && b1 == b2 {
                        println!("found out {} and {} are the same", a1, a2);
                        from.entry(a1.to_string()).or_default().push((0,0,a2.to_string()));
                        from.entry(a2.to_string()).or_default().push((0,0,a1.to_string()));
                    } else if m1 != m2 && a1 == a2 && b1 == b2 {
                        println!("found out {} and {} are the same", m1, m2);
                        from.entry(m1.to_string()).or_default().push((0,0,m2.to_string()));
                        from.entry(m2.to_string()).or_default().push((0,0,m1.to_string()));
                    } else {
                        // WHAT ARE WE MISSING??
                        //
                        // if from.contains_key(a1) && from.contains_key(b1) {
                        //     for (dx1,dy1,from_loc1) in &from[a1] {
                        //         if from_loc1 == a2 {
                        //             println!("ACTUALLY 1");
                        //             for (dx2,dy2,from_loc2) in &from[b1] {
                        //                 if from_loc2 == a2 {
                        //                     println!("ACTUALLY 2");
                        //                 }
                        //             }
                        //         }
                        //     }
                        // }
                    }
                }
            } 
        }
    }
    // let from_clone = from.clone();
    // for (a,vec) in &from_clone {
    //     for (dx1,dy1,b) in &from_clone[a] {
    //         for (dx2,dy2,c) in &from_clone[a] {
    //             if b == c {
    //                 continue;
    //             }
    //             if dx1 == dx2 && dy1 == dy2 {
    //                 println!("b ({:?}) and c ({:?}) are the same", b, c);
    //                 from.entry(b.to_string()).or_default().push((0,0,c.to_string()));
    //                 from.entry(c.to_string()).or_default().push((0,0,b.to_string()));
    //             }
    //         }
    //     }
    // }

    //while coords.keys().len() < all_locations.len() {
    for _i in 0..2 {
        println!("Iterating over all locations, we have coords for {:?}/{:?} of them", 
            coords.keys().len(),
            all_locations.len()
        );
        for location in &all_locations {
            if !coords.contains_key(&location.clone()) {
                println!("Searching coord for {:?}", location);
                let res = resolve_coord(location.clone(), &mut coords, &between, &from, &mut HashSet::new());
                if res.is_some() {
                    println!("resolved {location:?} = {res:?}");
                }
            }
        }
    }

    let x_coord = resolve_coord("X".to_string(), &mut coords, &between, &from, &mut HashSet::new());
    println!("X is at {:?}", x_coord);

    // This is incomplete for part 2
    // I am losing my sanity
    // should probably solve a big ass system of equations instead

    Ok(())
}