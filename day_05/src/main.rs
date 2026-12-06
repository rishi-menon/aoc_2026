use std::{collections::{HashSet, VecDeque}, fs, println};

use crate::Buttons::{Append, Divide, Multiply, Transition};

#[derive(Debug)]
enum Buttons {
    Append(i32),
    Multiply(i32),
    Divide(i32),
    Transition(i32, i32),
    Octal,
    Backspace,
}


fn apply_button(cur_state: i32, button: &Buttons) -> i32 {
    match button {
        Buttons::Append(x) => {
            cur_state * 10 + x
        },
        Buttons::Multiply(x) => {
            cur_state * x
        },
        Buttons::Divide(x) => {
            cur_state / x
        },
        Buttons::Transition(a, b) => {
            let res = cur_state.to_string().replace(&a.to_string(), &b.to_string()).parse::<i32>().unwrap();
            res
        },
        Buttons::Octal => {
            let octal_str = format!("{:o}", cur_state);
            octal_str.parse::<i32>().unwrap()
        },
        Buttons::Backspace => {
            cur_state / 10
        }
    }

}

fn main() {
    let file_path = "src/input_main.txt";

    let line = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let mut all_buttons = Vec::new();
    for c in line.split_ascii_whitespace() {
        let c = &c[1..c.len()-1];
        // println!("{}", c);

        if c == "oct" {
            all_buttons.push(Buttons::Octal);
        }
        else if c == "bksp" {
            all_buttons.push(Buttons::Backspace);
        }
        else if c.contains("->") {
            let s: Vec<i32> = c.split("->").map(|x| x.parse::<i32>().expect("i32")).collect();
            assert!(s.len() == 2);
            all_buttons.push(Buttons::Transition(s[0], s[1]));
        }
        else if c.chars().nth(0).unwrap() == '/' {
            let x = c[1..].parse::<i32>().unwrap();
            all_buttons.push(Buttons::Divide(x));
        }
        else if c.chars().nth(0).unwrap() == '*' {
            let x = c[1..].parse::<i32>().unwrap();
            all_buttons.push(Buttons::Multiply(x));
        }
        else {
            let x = c.parse::<i32>().unwrap();
            all_buttons.push(Buttons::Append(x));
        }
    }

    println!("{:?}", all_buttons);

    let mut queue = VecDeque::new();
    let mut nums = HashSet::new();
    queue.push_back( (0, 0) );

    while !queue.is_empty() {
        let (state, depth) = queue.pop_front().unwrap();
        
        if state > 9999 || nums.contains(&state) {
            continue;
        }
        nums.insert(state);

        for button in all_buttons.iter() {
            let new_state = apply_button(state, button);
            queue.push_back((new_state, depth+1));
        }
    }
    
    let mut sum = 0;
    for x in nums {
        println!("{}", x);
        sum += x;
    }
    println!("sum: {}", sum);

}
