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

fn remove_edge(graph: &mut HashMap<i32, Vec<i32>>, a: i32, b: i32) {
    if let Some(neighbors) = graph.get_mut(&a) {
        neighbors.retain(|&x| x != b);
    }

    if let Some(neighbors) = graph.get_mut(&b) {
        neighbors.retain(|&x| x != a);
    }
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
    Ok(())
}