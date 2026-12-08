use core::panic;
use std::{collections::{HashMap, HashSet, VecDeque}, fs, println};
use itertools::Itertools;


fn find_length(matrix: &HashMap<i32, HashSet<i32>>, corner_points: &Vec<i32>) -> (i32, i32, i32, i32, i32) {
    let mut queue = VecDeque::new();
    queue.push_back( (corner_points[0], 0) );

    let mut dists: HashMap<i32, i32> = HashMap::new();
    let mut set_seen = HashSet::new();

    while !queue.is_empty() {
        let (cur_node, dist) = queue.pop_front().unwrap();
        if set_seen.contains(&cur_node) {
            continue;
        }
        set_seen.insert(cur_node);
        if corner_points.contains(&cur_node) && dist > 0 {
            dists.insert(cur_node, dist);
        }
        for adj in matrix[&cur_node].iter() {
            queue.push_back((*adj, dist+1));
        }
    }
    
    let side_length = *dists.values().min().unwrap() + 1;
    
    let mut adj_points = Vec::new();
    let mut opp_point = None;
    for (k, v) in dists.iter() {
        if *v == side_length-1 {
            adj_points.push((*k));
        }
        else {
            opp_point = Some(*k);
        }
    }
    let opp_point = opp_point.unwrap();

    let (corner_a, corner_b, corner_c, corner_d) = (corner_points[0], adj_points[0], opp_point, adj_points[1]);
    println!("corners: {}, {}, {}, {}", corner_a, corner_b, corner_c, corner_d);
    println!("side_len: {}", side_length);
    
    (side_length, corner_a, corner_b, corner_c, corner_d)
}

fn compute_index(matrix: &HashMap<i32, HashSet<i32>>, start: i32) -> HashMap<i32, i32> {
    let mut map = HashMap::new();

    let mut queue = VecDeque::new();
    queue.push_back( (start, 0) );
    let mut set_seen = HashSet::new();

    while !queue.is_empty() {
        let (cur_node, dist) = queue.pop_front().unwrap();
        if set_seen.contains(&cur_node) {
            continue;
        }
        set_seen.insert(cur_node);
        
        map.insert(cur_node, dist);

        for adj in matrix[&cur_node].iter() {
            queue.push_back((*adj, dist+1));
        }
    }

    return map;
}

fn main() {
    let file_path = "src/input.txt";
    
    let mut matrix = HashMap::new();

    // Adjaceny matrix
    for line in fs::read_to_string(file_path).expect("Should have been able to read the file").lines() {
        let (str_start, str_rem) = line.split("-").collect_tuple().unwrap();
        let start = str_start.parse::<i32>().unwrap();
        let remaining: Vec<i32> = str_rem.split(',').map(|x| x.parse::<i32>().unwrap()).collect();

        // println!("{} --> {:?}", start, remaining);
        if !matrix.contains_key(&start) {
            matrix.insert(start, HashSet::new());
        }

        for r in remaining {
            let s = matrix.entry(start).or_insert(HashSet::new());
            s.insert(r);
            
            let s = matrix.entry(r).or_insert(HashSet::new());
            s.insert(start);
        }
    }

    // Identify corner points
    let mut corner_points = Vec::new();
    for (i, values) in matrix.iter() {
        // println!("{} --> {:?}", i, values);
        if values.len() == 2 {
            corner_points.push(*i);
        }
    }
    println!("Corner points: {:?}", corner_points);
    assert!(corner_points.len() == 4);

    // Find the length of the square
    let (side_length, corner_a, corner_b, corner_c, corner_d) = find_length(&matrix, &corner_points);
    
    let map_index_a = compute_index(&matrix, corner_a);
    let map_index_b = compute_index(&matrix, corner_b);
    // let map_index_c = compute_index(&matrix, corner_c);
    // let map_index_d = compute_index(&matrix, corner_d);

    // Compute indices
    let mut map_index_rel = HashMap::new();
    for (&k, &a) in map_index_a.iter() {
        let b = map_index_b[&k];
        let i = (a + b + 1 - side_length) / 2;
        let j = a - i;
        map_index_rel.insert(k, (i, j));
    }

    // Convert relative coordinates to abs
    // println!("Point 1: {:?}", map_index_rel[&1]);
    // println!("Point 2: {:?}", map_index_rel[&2]);
    // println!("Point 3: {:?}", map_index_rel[&3]);

    let (x1, y1) = map_index_rel[&1];
    let (x2, y2) = map_index_rel[&3];
    
    let (xf, yf) = map_index_rel[&2026];
    
    let (mut xf_abs, mut yf_abs) = (0,0);


    // Point 1: 47,30
    // Point 3: 56,35
    if (x2 - x1).abs() == 56 - 47 {
        xf_abs = 47 + (xf - x1) * (x2 - x1).signum();
        yf_abs = 30 + (yf - y1) * (y2 - y1).signum();
    }
    else if (x2 - x1).abs() == 35 - 30 {
        yf_abs = 30 + (xf - x1) * (x2 - x1).signum();
        xf_abs = 47 + (yf - y1) * (y2 - y1).signum();
    }
    else {
        panic!("Unexpected");
    }

    println!("");
    // println!("Point 2026 relative: {:?}", map_index_rel[&2026]);
    println!("Point 2026 absolute: {}, {}", xf_abs, yf_abs);


}
