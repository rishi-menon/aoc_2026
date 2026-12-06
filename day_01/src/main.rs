use std::{collections::HashMap, fs, println};
use std::collections::BinaryHeap;
fn main() {
    let file_path = "src/input2.txt";
    let mut nums = Vec::new();
    for line in fs::read_to_string(file_path).expect("Should have been able to read the file").lines() {
        nums.push ( line.parse::<i32>().expect("Expected number") )
    }

    let mut count_map: HashMap<i32, i32> = HashMap::new();

    for n in nums.iter() {
        let e = count_map.entry(*n).or_insert(0);
        *e += 1;
    }

    let mut heap = BinaryHeap::new();
    
    for (key, value) in count_map.iter() {
        heap.push((-value, key));
    }
    let (_, n1) = heap.pop().unwrap();
    let (_, n2) = heap.pop().unwrap();
    let (_, n3) = heap.pop().unwrap();
    
    println!("{:?}, {:?}, {:?}", n1, n2, n3);
    println!("{:?}", n1 * n2 * n3);

}
