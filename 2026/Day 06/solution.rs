use std::fs;
use std::io::Error;
use std::collections::{HashMap, HashSet, VecDeque};


fn read_lines() -> Vec<String> {
    let contents = fs::read_to_string("input.txt")
        .expect("Failed to read file");

    let lines: Vec<String> = contents
        .lines()
        .map(String::from)
        .collect();

    lines
}

fn remove_edge(graph: &mut HashMap<i32, Vec<i32>>, a: i32, b: i32) {
    if let Some(neighbors) = graph.get_mut(&a) {
        neighbors.retain(|&x| x != b);
    }

    if let Some(neighbors) = graph.get_mut(&b) {
        neighbors.retain(|&x| x != a);
    }
}

fn calc_distance_to(target: i32, graph: &HashMap<i32, Vec<i32>>) -> HashMap<i32, i32> {
    let mut distances: HashMap<i32, i32> = HashMap::new();
    let mut to_visit: VecDeque<i32> = VecDeque::new();
    to_visit.push_back(target);
    distances.insert(target, 0);
    while let Some(node) = to_visit.pop_front() {
        let dist = distances[&node];
        for neighbour in &graph[&node] {
            if !distances.contains_key(neighbour) {
                distances.insert(*neighbour, dist+1);
                to_visit.push_back(*neighbour);
            }
        }
    }
    distances
}

fn main() -> Result<(), Error> {
    let lines = read_lines();
    let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();
    for line in lines {
        //println!("line: {line}");
        let mut split = line.split("-");
        let node: i32 = split.next().unwrap().parse().unwrap();
        let node_targets = split.next().unwrap();
        //println!("node {node:?} connects to {node_targets}");
        let targets_split = node_targets.split(",");
        for target_str in targets_split {
            let target: i32 = target_str.parse().unwrap();
            //println!("{target:?}");
            graph.entry(node).or_insert(Vec::new()).push(target);
            graph.entry(target).or_insert(Vec::new()).push(node);
        }

    }
    //println!("{graph:?}");
    let original_graph = graph.clone();
    let square_len: i32 = (original_graph.len() as i32).isqrt();
    let mut last_center_node: i32 = 0;
    loop {
        let mut center_nodes_count = 0;
        let mut edge_nodes: HashSet<i32> = HashSet::new();
        for (node, neighbours) in &graph {
            if neighbours.len() < 4 {
                edge_nodes.insert(*node);
            } else {
                //println!("{node:?} is a center node");
                center_nodes_count += 1;
                last_center_node = *node;
            }
        }
        for node in edge_nodes {
            let vec_node = graph.get(&node).unwrap().clone();
            for other in vec_node {
                remove_edge(&mut graph, node, other);
                remove_edge(&mut graph, other, node);
            }
        }
        //println!("{center_nodes_count} center nodes this loop iteration");
        if center_nodes_count == 1 {
            break;
        }
    }
    println!("last center node: {last_center_node:?}");

    let mut coords: HashMap<i32, (i32,i32)> = HashMap::new();
    let (x1, y1) = (47, 30);
    let (x2, y2) = (29, 59);
    let (x3, y3) = (56, 35);
    coords.insert(1, (x1, y1));
    coords.insert(2, (x2, y2));
    coords.insert(3, (x3, y3));
    println!("{:?}", coords);
    let mut q: VecDeque<i32> = VecDeque::new();
    q.push_back(1);
    // while let Some(node) = q.pop_front() {
    //     for neighbour in &original_graph[&node] {
    //         println!("n: {neighbour:?} -> {:?}", original_graph[&neighbour]);
    //         for neighbour2 in &original_graph[&node] {
    //             if neighbour2 == node {
    //                 continue;
    //             }
    //             if neighbour == neighbour2 {

    //             }
    //             println!("n: {neighbour:?} -> {:?}", original_graph[&neighbour]);
    //         }
    //     }
    // }

    let mut distances_to_2026 = calc_distance_to(2026, &original_graph);
    //let mut to_visit: VecDeque<i32> = VecDeque::new();
    // let mut distances_to_2026: HashMap<i32, i32> = HashMap::new();
    // to_visit.push_back(2026);
    // distances_to_2026.insert(2026, 0);
    // while let Some(node) = to_visit.pop_front() {
    //     let dist = distances_to_2026[&node];
    //     for neighbour in &original_graph[&node] {
    //         if !distances_to_2026.contains_key(neighbour) {
    //             distances_to_2026.insert(*neighbour, dist+1);
    //             to_visit.push_back(*neighbour);
    //         }
    //     }
    // }

    
    // x_1, y_1
    // x_2, y_2
    // x_3, y_3
    // x_6, y_6
    
    // |x_1 - x_6| + |y_1 - y_6| = dist_1
    // |x_2 - x_6| + |y_2 - y_6| = dist_2
    // |x_3 - x_6| + |y_3 - y_6| = dist_3
    let dist1 = distances_to_2026[&1];
    let dist2 = distances_to_2026[&2];
    let dist3 = distances_to_2026[&3];
    println!("{:?}", original_graph[&3]);
    //println!("distances to 2026: {:?}", distances_to_2026);
    println!("{:?} {:?} {:?}", dist1, dist2, dist3);
    let mut potential_2026_coords: Vec<(i32,i32)> = Vec::new();
    for x in 0..100 {
        for y in 0..100 {
            let valid =
                (x1 - x).abs() + (y1 - y).abs() == dist1 &&
                (x2 - x).abs() + (y2 - y).abs() == dist2 &&
                (x3 - x).abs() + (y3 - y).abs() == dist3;

            if valid {
                println!("Found: ({x}, {y})");
                potential_2026_coords.push((x,y));
            }
        }
    }
    println!("{:?}", potential_2026_coords);

    let distances_to_1 = calc_distance_to(1, &original_graph);
    let distances_to_2 = calc_distance_to(2, &original_graph);
    let distances_to_3 = calc_distance_to(3, &original_graph);
    println!("1,2,3: {:?}, {:?}, {:?}", distances_to_1[&2026], distances_to_2[&2026], distances_to_3[&2026]);
    for (node, neighbours) in original_graph {
        if distances_to_1[&node] == dist1
        && distances_to_2[&node] == dist2
        && distances_to_3[&node] == dist3 {
            println!("FOUND {:?}, dist {:?}", node, distances_to_2026[&node]);
        }
    }

    // part 2 was a mess ok?
    // figured out the final answer a bit manually, it can only be one of the two variants
    Ok(())
}