use core::panic;
use std::{collections::{HashMap, HashSet, VecDeque}, fs, println};
use itertools::Itertools;

fn main() {
    let file_path = "src/input.txt";
    
    let lines: Vec<String> = fs::read_to_string(file_path).expect("Should have been able to read the file").lines().map(|x| x.to_string()).collect();


    let (_, seed) = lines[0].split_once(("Seed: ")).unwrap();
    let (_, start) = lines[1].split_once(("Password start: ")).unwrap();
    let (_, target_len) = lines[2].split_once(("Password length: ")).unwrap();

    let mut seed = seed.to_string();
    let start = start.parse::<i32>().unwrap();
    let target_len = target_len.parse::<i32>().unwrap();

    println!("{}", seed);
    println!("{}", start);
    println!("{}", target_len);

    for i in 0.. {
        if seed.len() as i32 >= (start + target_len) {
            break
        }
        println!("-- Step: {}, seed: {}", i, seed);
        let sub = &seed[i..=2*i];
        let rev_string: String = sub.chars().rev().collect();
        // println!("Sub: {}", rev_string);
        
        seed += &rev_string;
    }
    
    println!("");
    println!("Password: {}", &seed[(start-1) as usize..(start+target_len-1) as usize]);
    ()

    // Adjaceny matrix
    // for line in fs::read_to_string(file_path).expect("Should have been able to read the file").lines() {
    //     println!("{}", line);
    // }
}
