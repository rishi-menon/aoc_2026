use core::panic;
use std::{collections::HashSet, fs, println};

fn main() {
    // println!("Hello, world!");
    let file_path = "src/input.txt";

    let mut points: Vec<(i32, i32)> = Vec::new();
    let mut points_set = HashSet::new();

    let mut num_y = 0;
    let mut num_x = 0;
    for (y, line) in fs::read_to_string(file_path).expect("Should have been able to read the file").lines().enumerate() {
        // println!("{}", line);
        num_y += 1;
        num_x = line.len() as i32;
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                points.push((x as i32, y as i32));
                points_set.insert((x as i32, y as i32));
            }
        }
    }
    println!("grid {} x {}", num_x, num_y);
    println!("{:?}", points);

    let mut counter = 0;
    for i in 0..points.len() {
        for j in 0..points.len() {
            if i == j {
                continue;
            }

            let (x1, y1) = points[i];
            let (x2, y2) = points[j];

            let x3 = (x1 + x2 + y1 - y2) as f32 / 2f32;
            let y3 = (y1 + y2 + x2 - x1) as f32 / 2f32;

            let x4 = (x1 + x2 - (y1 - y2)) as f32 / 2f32;
            let y4 = (y1 + y2 - (x2 - x1)) as f32 / 2f32;
            
            if
                0f32 <= x3 && x3 <= num_x as f32 &&
                0f32 <= y3 && y3 <= num_y as f32 &&
                0f32 <= x4 && x4 <= num_x as f32 &&
                0f32 <= y4 && y4 <= num_y as f32 &&
                x3.fract() == 0.0 && y3.fract() == 0.0 && x4.fract() == 0.0 && y4.fract() == 0.0 &&
                points_set.contains(&(x3 as i32, y3 as i32)) && points_set.contains(&(x4 as i32, y4 as i32))
            {
                // For part 1
                // if x3 == x1 as f32 || x3 == x2 as f32 || y3 == y1 as f32 || y3 == y2 as f32  {
                //     println!("Found axis square: ({}, {}), ({}, {}), ({}, {}), ({}, {})", x1, y1, x2, y2, x3, y3, x4, y4);
                //     counter += 1;
                // }

                // For part 2
                counter += 1;
            }

        }
    }

    println!("Num squares: {}", counter);
    counter /= 4;
    println!("Num squares: {}", counter);
}
