use core::panic;
use std::{collections::HashMap, fs, ops::Index, println};

fn main() {
    // part1();
    part2();
}

fn apply(cur_pos: i32, letter: char) -> (i32, i32) {
    let new_pos = match letter {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Should never happen")
    };
    let mut dist = (new_pos - cur_pos + 6) % 6;
    if dist == 0 {
        dist = 6;
    };
    (new_pos, dist)
}
fn part2() {
    // let file_path = "src/input.txt";
    let file_path = "src/input_main.txt";
    let line = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let mut num_map = HashMap::new();
    for char in line.chars() {
        let x = num_map.entry(char).or_insert(0);
        *x += 1;
    }

    println!("{:?}", num_map);

    // red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)
    let mut cur_pos = 0;
    let mut total_dist = 0;

    for letter in [ 'r', 'v', 'b', 'g', 'y', 'o' ] {
        let letter_count = *num_map.get(&letter).unwrap_or(&0);
        if letter_count >= 1 {
            let (new_pos, dist) = apply(cur_pos, letter);
            cur_pos = new_pos;
            total_dist += dist;
            total_dist += (letter_count-1) * 6;
            println!("{} x {} --> {}", letter, letter_count, dist + (letter_count-1) * 6);
        }
    }

    println!("Total dist: {}", total_dist);

}

fn part1() {
    let file_path = "src/input.txt";
    // let file_path = "src/input_main.txt";
    
    let line = fs::read_to_string(file_path).expect("Should have been able to read the file");
    // println!("{:?}", a.chars().nth(0));

    let mut cur_pos = 0;
    let mut total_dist = 0;

    for letter in line.chars() {
        let (new_pos, dist) = apply(cur_pos, letter);
        cur_pos = new_pos;
        total_dist += dist;
    }
    println!("Total dist: {}", total_dist);
}
