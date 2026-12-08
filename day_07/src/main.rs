
use core::panic;
use std::{collections::{HashMap, HashSet, hash_map::Entry}, fs, matches, println};
use itertools::Itertools;

use crate::Node::{Between, Relative};

// struct Node {
//     rel_x: i32,
//     rel_y: i32,
//     ref_node: Option<String>,
// }
#[derive(Debug, Clone)]
enum Node {
    Known(i32, i32),
    Relative(i32, i32, String),
    Between(String, String),
    Extrapolate(String, String),
}

fn do_step(map_nodes: HashMap<String, Vec<Node>>) -> HashMap<String, Vec<Node>> {
    let mut new_map: HashMap<String, Vec<Node>> = HashMap::new();

    let mut known_nodes = HashMap::new();

    for (cur_node, list_equations) in map_nodes.iter() {
        let known_node: Option<Node> = list_equations
            .iter()
            .find( |&x| matches!(x, Node::Known(_, _)) )
            .cloned();
        
        if let Some(n) = known_node {
            known_nodes.insert(cur_node.to_string(), n);
        }
    }

    println!("Known nodes: {:?}", known_nodes);

    for (cur_node, list_equations) in map_nodes.iter() {
        
        
        // println!("Processing node: {}", cur_node);
        
        let known_node: Option<Node> = list_equations
            .iter()
            .find( |&x| matches!(x, Node::Known(_, _)) )
            .cloned();

        let ne = new_map.entry(cur_node.to_string()).or_insert(Vec::new());
        
        if let Some(n) = known_node {
            ne.push(n);
            continue;
        }



    }

    return new_map;
}

fn main() {
    // println!("Hello, world!");

    let file_path = "src/input.txt";
    
    let mut map_nodes: HashMap<String, Vec<Node>> = HashMap::new();

    for cur_line in fs::read_to_string(file_path).expect("Should have been able to read the file").lines() {
        // println!("--- {}", line);
        let (node, remaining) = cur_line.split(" is").collect_tuple().unwrap();
        // println!("--- {}, {}", node, remaining);

        if remaining.contains("between") {
            let (_, remaining) = remaining.split_once("between ").unwrap();
            let (x, y) = remaining.split_once(" and ").unwrap();
            // println!("{} {}", x, y);

            let e = map_nodes.entry(node.to_string()).or_insert(Vec::new());
            e.push( Node::Between(x.to_string(), y.to_string()) );

            // Insert the 2 extrapolates
            let e = map_nodes.entry(x.to_string()).or_insert(Vec::new());
            e.push( Node::Extrapolate(y.to_string(), node.to_string()) );

            let e = map_nodes.entry(y.to_string()).or_insert(Vec::new());
            e.push( Node::Extrapolate(x.to_string(), node.to_string()) );

        }
        else if remaining.contains("at") {
            let (_, remaining) = remaining.split_once("at ").unwrap();
            let (x, y) = remaining.split(",").collect_tuple().unwrap();
            let x = x.parse::<i32>().unwrap();
            let y = y.parse::<i32>().unwrap();
            // println!("{}, {}", x, y);
            
            let e = map_nodes.entry(node.to_string()).or_insert(Vec::new());
            e.push( Node::Known(x, y) );
        }
        else {
            // println!("{}, {}", remaining, "");
            let (remaining, node_rel) = remaining.split_once(" from ").unwrap();
            let (x, y) = remaining.split(",").collect_tuple().unwrap();
            let x = x.trim().parse::<i32>().unwrap();
            let y = y.trim().parse::<i32>().unwrap();
            // println!("{}, {}, ({})", x, y, node_rel);
            let e = map_nodes.entry(node.to_string()).or_insert(Vec::new());
            e.push( Node::Relative(x, y, node_rel.to_string()) );
            
            let e = map_nodes.entry(node_rel.to_string()).or_insert(Vec::new());
            e.push( Node::Relative(-x, -y, node.to_string()) );
        }
    }

    println!("Printing nodes");

    for (x, y) in map_nodes.iter() {
        println!("{} --> {:?}", x, y);
    }
    // println!("{:?}", map_nodes);
    println!("Length: {:?}", map_nodes.len());
    println!("");
    println!("Starting now");

    while true {
        println!("-- Step");
        map_nodes = do_step(map_nodes);
        break;
    }

        // if let Node::Known(x, y) = map_nodes.get("SHOVEL").unwrap() {
        //     println!("Found shovel at: {x}, {y}");
        //     break;
        // }
        // if let Node::Known(x, y) = map_nodes.get("X").unwrap() {
        //     println!("Found shovel at: {x}, {y}");
        //     break;
        // }

        // let known_nodes: HashSet<String> = map_nodes.iter().filter(|(_, x)| matches!(x, Node::Known(_, _) )).map(|(x,y)| x.to_string()).collect();
        // let unknown_nodes: Vec<(String, Node)> = map_nodes
        //     .iter()
        //     .filter(|(_, x)| matches!(x, Node::Between(_, _) | Node::Relative(_, _, _) ))
        //     .map(|(x, y)| (x.clone(), y.clone()))
        //     .collect();
        // println!("{:?}", known_nodes);

        // println!("-- Step: number of unknown_nodes {}", unknown_nodes.len());

        
    //     for (cur_node, node) in map_nodes.iter() {
    //         match node {
    //             Node::Relative(rel_x, rel_y, str_rel_node) => {
    //                 // if ! known_nodes.contains(str_rel_node) {
    //                 //     continue;
    //                 // }
    //                 // println!("Processing node {}: using relative node {}", cur_node, str_rel_node);
    //                 let rel_node = match map_nodes.get(&str_rel_node) {
    //                     Some(x) => x.clone(),
    //                     None => continue,
    //                 };
                    
    //                 match rel_node {
    //                     Node::Known(x, y) => {
    //                         map_nodes.insert(cur_node.to_string(), Node::Known(x + rel_x, y + rel_y));
    //                     }
    //                     _ => continue
    //                 }

    //             },
    //             Node::Between(node_a, node_b) => {
    //                 let node_a = match map_nodes.get(&node_a) {
    //                     Some(x) => x.clone(),
    //                     None => continue,
    //                 };
    //                 let node_b = match map_nodes.get(&node_b) {
    //                     Some(x) => x.clone(),
    //                     None => continue,
    //                 };

    //                 if let (Node::Known(x1, y1), Node::Known(x2, y2)) = (node_a, node_b) {
    //                     map_nodes.insert(cur_node.to_string(), Node::Known((x1+x2) / 2, (y1 + y2) / 2));
    //                 }
    //                 else {
    //                     continue;
    //                 }
    //             }
    //             Node::Extrapolate(node_a, node_b) => {
    //                 let node_a = match map_nodes.get(&node_a) {
    //                     Some(x) => x.clone(),
    //                     None => continue,
    //                 };
    //                 let node_b = match map_nodes.get(&node_b) {
    //                     Some(x) => x.clone(),
    //                     None => continue,
    //                 };

    //                 if let (Node::Known(x1, y1), Node::Known(x2, y2)) = (node_a, node_b) {
    //                     let dx = x2 - x1;
    //                     let dy = y2 - y1;

    //                     map_nodes.insert(cur_node.to_string(), Node::Known( x2 + dx, y2 + dy));
    //                 }
    //                 else {
    //                     continue;
    //                 }
    //             }
    //             _ => {}
    //         }
    //     }
    // }

    // while true {
    //     break;
    //     if let Node::Known(x, y) = map_nodes.get("SHOVEL").unwrap() {
    //         println!("Found shovel at: {x}, {y}");
    //         break;
    //     }
    //     // if let Node::Known(x, y) = map_nodes.get("X").unwrap() {
    //     //     println!("Found shovel at: {x}, {y}");
    //     //     break;
    //     // }

    //     // let known_nodes: HashSet<String> = map_nodes.iter().filter(|(_, x)| matches!(x, Node::Known(_, _) )).map(|(x,y)| x.to_string()).collect();
    //     let unknown_nodes: Vec<(String, Node)> = map_nodes
    //         .iter()
    //         .filter(|(_, x)| matches!(x, Node::Between(_, _) | Node::Relative(_, _, _) ))
    //         .map(|(x, y)| (x.clone(), y.clone()))
    //         .collect();
    //     // println!("{:?}", known_nodes);

    //     println!("-- Step: number of unknown_nodes {}", unknown_nodes.len());

    //     for (cur_node, node) in unknown_nodes {
    //         match node {
    //             Node::Relative(rel_x, rel_y, str_rel_node) => {
    //                 // if ! known_nodes.contains(str_rel_node) {
    //                 //     continue;
    //                 // }
    //                 // println!("Processing node {}: using relative node {}", cur_node, str_rel_node);
    //                 let rel_node = match map_nodes.get(&str_rel_node) {
    //                     Some(x) => x.clone(),
    //                     None => continue,
    //                 };
                    
    //                 match rel_node {
    //                     Node::Known(x, y) => {
    //                         map_nodes.insert(cur_node.to_string(), Node::Known(x + rel_x, y + rel_y));
    //                     }
    //                     _ => continue
    //                 }

    //             },
    //             Node::Between(node_a, node_b) => {
    //                 let node_a = match map_nodes.get(&node_a) {
    //                     Some(x) => x.clone(),
    //                     None => continue,
    //                 };
    //                 let node_b = match map_nodes.get(&node_b) {
    //                     Some(x) => x.clone(),
    //                     None => continue,
    //                 };

    //                 if let (Node::Known(x1, y1), Node::Known(x2, y2)) = (node_a, node_b) {
    //                     map_nodes.insert(cur_node.to_string(), Node::Known((x1+x2) / 2, (y1 + y2) / 2));
    //                 }
    //                 else {
    //                     continue;
    //                 }
    //             }
    //             Node::Extrapolate(node_a, node_b) => {
    //                 let node_a = match map_nodes.get(&node_a) {
    //                     Some(x) => x.clone(),
    //                     None => continue,
    //                 };
    //                 let node_b = match map_nodes.get(&node_b) {
    //                     Some(x) => x.clone(),
    //                     None => continue,
    //                 };

    //                 if let (Node::Known(x1, y1), Node::Known(x2, y2)) = (node_a, node_b) {
    //                     let dx = x2 - x1;
    //                     let dy = y2 - y1;

    //                     map_nodes.insert(cur_node.to_string(), Node::Known( x2 + dx, y2 + dy));
    //                 }
    //                 else {
    //                     continue;
    //                 }
    //             }
    //             _ => {}
    //         }
    //     }
    // }

}
