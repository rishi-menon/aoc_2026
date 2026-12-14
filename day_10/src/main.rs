use std::{collections::{BTreeSet, HashSet, VecDeque}, fs, io::{self, Write}, panic, print, println, thread, time::Duration, vec, write, writeln};
use itertools::Itertools;
use itertools::iproduct;


const ANIMATE: bool = false;

#[derive(Debug, Clone)]
struct Grid {
    // True for obstacle, false for empty space
    map_walls: Vec<Vec<bool>>,
    start_positions: Vec<(i32, i32)>,
    end_positions: Vec<(i32, i32)>,
}
impl Grid {
    fn new(map_walls: Vec<Vec<bool>>, start_positions: Vec<(i32, i32)>, end_positions: Vec<(i32, i32)>) -> Self {
        Self { map_walls, start_positions, end_positions }
    }

    fn print(&self) {
        for (py, row) in self.map_walls.iter().enumerate() {
            for (px, wall) in row.iter().enumerate() {
                let cur_pos = (px as i32, py as i32);
                if self.start_positions.contains(&cur_pos) {
                    print!("@");
                }
                else if self.end_positions.contains(&cur_pos) {
                    print!("S");
                }
                else if *wall == true {
                    print!("#");
                }
                else {
                    print!(" ");
                }
            }
            println!("");
        }
        
    }
}

fn update_grid(map_walls: &Vec<Vec<bool>>, start_positions: &BTreeSet<(i32, i32)>, end_positions: &BTreeSet<(i32, i32)>) {
    let mut out = io::stdout().lock();
    write!(out, "\x1b[2J\x1b[H");
    
    // Print grid
    for (py, row) in map_walls.iter().enumerate() {
        for (px, wall) in row.iter().enumerate() {
            let cur_pos = (px as i32, py as i32);
            if start_positions.contains(&cur_pos) {
                // println!("\x1b[31mThis is red\x1b[0m");
                write!(out, "\x1b[31m@\x1b[0m");
            }
            else if end_positions.contains(&cur_pos) {
                write!(out, "\x1b[32mS\x1b[0m");
            }
            else if *wall == true {
                write!(out, "#");
            }
            else {
                write!(out, " ");
            }
        }
        writeln!(out, "");
    }
    
    out.flush().unwrap();
}

fn bfs(grid: &Grid, animate: bool, debug_target: String) -> (i32, String) {
    let nx = grid.map_walls[0].len() as i32;
    let ny = grid.map_walls.len() as i32;

    let num_start = grid.start_positions.len();

    let mut queue = VecDeque::new();
    let mut seen = HashSet::new();

    let mut pos = BTreeSet::new();
    for p in grid.start_positions.iter() {
        pos.insert(*p);
    }
    
    let mut target = BTreeSet::new();
    for p in grid.end_positions.iter() {
        target.insert(*p);
    }

    queue.push_back((pos, 0, String::new()));

    while !queue.is_empty() {
        let (pts, dist, debug_info) = queue.pop_front().unwrap();
        assert!(pts.len() == num_start);

        if seen.contains(&pts) {
            continue;
        }
        seen.insert(pts.clone());

        if animate {
            if debug_target.starts_with(&debug_info) {
                update_grid(&grid.map_walls, &pts, &target);
                println!("\nDepth: {}", dist);
                thread::sleep(Duration::from_millis(200));
            }
        }

        // println!("\nDepth: {}, {}", dist, debug_info);
        if pts == target {
            return (dist, debug_info)
        }

        // Do the step
        for (dx, dy, index) in [
            (0, -1, 'U'), // up
            (1, 0, 'R'), // right
            (0, 1, 'D'), // down
            (-1, 0, 'L'), // left
        ] {
            let mut new_pts = BTreeSet::new();
            for pt in pts.iter() {
                let new_pt = (pt.0 + dx, pt.1 + dy);
                if grid.map_walls[new_pt.1 as usize][new_pt.0 as usize] {
                    new_pts.insert(pt.clone());
                }
                else {
                    new_pts.insert(new_pt);
                }
            }

            if new_pts.len() != num_start {
                // Robots overlap
                continue;
            }

            let mut d = debug_info.clone();
            d.push(index);
            queue.push_back((new_pts, dist+1, d));
        }

    }

    return (-1, String::new());
}
fn count_grid(grid: &Grid, animate: bool) -> i32 {
    assert_eq!(grid.start_positions.len(), grid.end_positions.len());
    let (result, debug_target) = bfs(grid, false, String::new());

    if animate {
        bfs(grid, true, debug_target);
    }
    return result;
}

fn part2(file_path: &str, animate: bool) -> u64 {

    let mut grids = Vec::new();

    let mut map_obstacle = Vec::new();
    let mut starting_positions = Vec::new();
    let mut ending_positions = Vec::new();
    let mut y_start = 0;
    for (py, line) in fs::read_to_string(file_path).expect("Should have been able to read the file").lines().enumerate() {
        // println!("{}", line);
        if line == "" {
            // println!("empty line");
            grids.push(
                Grid::new(map_obstacle, starting_positions, ending_positions)
            );
            map_obstacle = Vec::new();
            starting_positions = Vec::new();
            ending_positions = Vec::new();
            y_start = py+1;
            continue;
        }

        let mut map_row: Vec<bool> = Vec::new();
        for (px, c) in line.chars().enumerate() {
            let cur_pos = (px as i32, py as i32 - y_start as i32);
            match c {
                '#' => map_row.push(true),
                '.' => map_row.push(false),
                '@' => {
                    map_row.push(false);
                    starting_positions.push(cur_pos);
                }
                'S' => {
                    map_row.push(false);
                    ending_positions.push(cur_pos);
                }
                _ => panic!("Should never happen")
            }
        }
        map_obstacle.push(map_row);
        
    }
    
    if map_obstacle.len() > 0 {
        grids.push(
            Grid::new(map_obstacle, starting_positions, ending_positions)
        );
    }

    let mut tot_grid_count = 1u64;
    for grid in grids.iter() {
        grid.print();

        let count = count_grid(grid, animate);
        println!("grid count: {:?}", count);
        println!("");
        tot_grid_count *= count as u64;
    }
    
    println!("");
    println!("total grid count: {:?}", tot_grid_count);

    tot_grid_count
}
fn main() {
    // let file_path = "src/input_test.txt";
    let file_path = "src/input.txt";
    // let file_path = "src/input_main.txt";
    part2(file_path, ANIMATE);

}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_1() {
        assert_eq!(part2("src/input_test.txt", false), 11424);
    }
}