use core::panic;
use std::{collections::HashMap, fs, ops::Index, println};

fn main() {
    println!("Hello, world!");
    let file_path = "src/input.txt";
    // let file_path = "src/input_main.txt";
    
    let line = fs::read_to_string(file_path).expect("Should have been able to read the file");
    // println!("{:?}", a.chars().nth(0));

    let mut cur_pos = 0;
    let mut total_dist = 0;

    for char in line.chars() {
        let new_pos = match char {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Should never happen")
        };
        println!("char: {}, {}", char, new_pos);
        
        let dist = (new_pos - cur_pos + 6) % 6;
        if dist == 0 {
            total_dist += 6;
        }
        else {
            total_dist += dist;
            
        }

        cur_pos = new_pos;
    }
    println!("Total dist: {}", total_dist);
}
