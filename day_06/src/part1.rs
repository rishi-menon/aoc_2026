use std::{collections::{HashMap, HashSet, VecDeque}, fs, println};
use itertools::Itertools;


fn find_length(matrix: &HashMap<i32, HashSet<i32>>, corner_points: &Vec<i32>) -> i32 {
    let mut queue = VecDeque::new();
    queue.push_back( (corner_points[0], 0) );

    let mut dists = Vec::new();
    let mut set_seen = HashSet::new();

    while !queue.is_empty() {
        let (cur_node, dist) = queue.pop_front().unwrap();
        if set_seen.contains(&cur_node) {
            continue;
        }
        set_seen.insert(cur_node);
        if corner_points.contains(&cur_node) && dist > 0 {
            dists.push(dist);
        }
        for adj in matrix[&cur_node].iter() {
            queue.push_back((*adj, dist+1));
        }
    }
    
    let side_length = *dists.iter().min().unwrap() + 1;
    
    println!("dists: {:?}, side_len: {}", dists, side_length);
    side_length
}

fn bfs(matrix: &HashMap<i32, HashSet<i32>>, start: i32, target_dist: i32) -> HashSet<i32> {
    let mut return_set = HashSet::new();
    let mut seen_set = HashSet::new();
    
    let mut queue = VecDeque::new();
    queue.push_back( (start, 0) );

    while !queue.is_empty() {
        let (cur_node, dist) = queue.pop_front().unwrap();
        if seen_set.contains(&cur_node) {
            continue;
        }
        
        // println!("{} ({})", cur_node, dist);
        
        if dist == target_dist {
            return_set.insert(cur_node);
        }
        else if dist > target_dist+1 {
            break;
        }

        seen_set.insert(cur_node);
        for x in matrix[&cur_node].iter() {
            // println!("{} --> {}", cur_node, x);
            queue.push_back((*x, dist+1));
        }
    }

    return_set
}

fn main() {
    // println!("Hello, world!");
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
    let side_length = find_length(&matrix, &corner_points);
    
    // BFS
    let mut list_hash_sets = Vec::new();
    for corner_point in corner_points {
        let hash_set = bfs(&matrix, corner_point, side_length-1);
        println!("{} --> {:?}", corner_point, hash_set);
        list_hash_sets.push(hash_set);
        // break
    }

    let mut middle_point = list_hash_sets[0].clone();
    for i in 1..list_hash_sets.len() {
        middle_point = middle_point.intersection(&list_hash_sets[i]).cloned().collect();
    }
    
    println!("Middle point: {:?}", middle_point);

}
