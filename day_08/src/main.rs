use core::panic;
use std::{collections::{HashMap, HashSet, VecDeque}, fs, print, println};
use itertools::Itertools;

fn find_ij(x: i64) -> (i64, i64) {
    let mut i = None;
    {
        for c in 0.. {
            let lower_bound: i64 = c * (c+1) / 2;
            let upper_bound: i64 = (c+1) * (c+2) / 2;
            // println!("lb: {}, ub: {}, x: {}", lower_bound, upper_bound, x);
            if lower_bound <= x && x < upper_bound {
                i = Some(c);
                break;
            }
        }
    }
    let i = i.unwrap();
    let j = x - i * (i+1) / 2;
    // println!("find_ij: {} --> {}, {}", x, i, j);
    (i, j)
}

fn reduce_index(index: i64, len_seed: i64) -> i64 {
    if index < len_seed {
        return index;
    }
    let (i, j) = find_ij(index - len_seed);
    let new_index = 2 * i - j;
    return reduce_index(new_index, len_seed);
}

fn main() {
    // let file_path = "src/input.txt";
    let file_path = "src/input_main.txt";
    
    let lines: Vec<String> = fs::read_to_string(file_path).expect("Should have been able to read the file").lines().map(|x| x.to_string()).collect();


    let (_, seed) = lines[0].split_once(("Seed: ")).unwrap();
    let (_, start) = lines[1].split_once(("Password start: ")).unwrap();
    let (_, target_len) = lines[2].split_once(("Password length: ")).unwrap();

    let seed = seed.to_string();

    // Weird off by one error. Not sure why this is happening
    let start = start.parse::<i64>().unwrap() + 100000000000000i64 - 1;
    let target_len = target_len.parse::<i64>().unwrap();

    for i in 0..10 {
        for j in 0..=i {
            print!("{:<5}", 2*i-j);
        }
        println!("");
    }

    println!("{}", seed);
    println!("{}", start);
    println!("{}", target_len);
    println!("");

    let mut password = Vec::new();
    for index in start..start+target_len {
        let reduced_index = reduce_index(index, seed.len() as i64);
        let char = seed.as_bytes().get(reduced_index as usize).unwrap();
        password.push(*char);
    }

    let password = String::from_utf8(password).unwrap();
    println!("Password: {}", password);

}
