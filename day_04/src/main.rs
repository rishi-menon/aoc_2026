use core::panic;
use std::{fs, println};


const RED : i32      = 0b000001;
const ORANGE : i32   = 0b000010;
const YELLOW : i32   = 0b000100;
const GREEN : i32    = 0b001000;
const BLUE : i32     = 0b010000;
const VIOLET : i32   = 0b100000;
const ALL: i32       = 0b111111;

fn check_window_size(line_enc: &Vec<i32>, window_size: usize) -> bool {
    let mut res: Vec<i32> = vec![ALL; window_size];
    // println!("----");
    // println!("check_window_size {line_enc:?}, {window_size:?}");
    // println!("res: {:?}", res);
    for i in 0..line_enc.len() {
        res[i % window_size] = res[i % window_size] & line_enc[i];
    }

    for j in res {
        if j == 0 {
            return false;
        }
    }

    return true;
}
fn get_shortest(line: &str) -> i32 {
    // let line = line.chars();
    // let c = &line[0..3];
    // let c2 = &line[0..3];
    // println!("{}, {}", c, c2);

    let mut line_enc = Vec::new();
    for c in line.chars() {
        let r = match c {
            'r' => RED,
            'o' => ORANGE,
            'y' => YELLOW,
            'g' => GREEN,
            'b' => BLUE,
            'v' => VIOLET,
            '?' => ALL,
            _ => panic!("Weird char"),
        };
        line_enc.push(r);
    }

    for window_size in 1..line.len() {
        if check_window_size(&line_enc, window_size) {
            return window_size as i32;
        }
    }

    return line.len() as i32;
}
fn main() {
    // println!("Hello, world!");

    let file_path = "src/input.txt";

    let mut total = 0;
    for line in fs::read_to_string(file_path).expect("Should have been able to read the file").lines() {
        let result = get_shortest(line);
        println!("{} --> {}", line, result);
        total += result;
    }

    println!("{}", total);
}
