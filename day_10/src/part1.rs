use std::{collections::{HashSet, VecDeque}, fs, panic, print, println, vec};
use itertools::Itertools;
use itertools::iproduct;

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

fn bfs(grid: &Grid, start_pos: &(i32, i32)) -> Vec<i32> {
    let end_poss = &grid.end_positions;
    let mut dists = vec![-1; end_poss.len()];
    let mut dists_count = 0;

    let nx = grid.map_walls[0].len() as i32;
    let ny = grid.map_walls.len() as i32;

    let mut queue = VecDeque::new();
    let mut seen = HashSet::new();

    queue.push_back((start_pos.0, start_pos.1, 0));
    while !queue.is_empty() {
        let (px, py, dist) = queue.pop_front().unwrap();
        // println!("dist: {}", dist);

        if seen.contains(&(px, py)) {
            continue;
        }
        seen.insert((px, py));

        let index = end_poss.iter().enumerate().find_map(|(index, x)| {
            if *x == (px, py) {
                Some(index as i32)
            }
            else {
                None
            }
        });
        // println!("  found index: {:?}", index);

        if let Some(index) = index {
            dists[index as usize] = dist;
            dists_count += 1;
            if dists_count == end_poss.len() {
                break;
            }
        }


        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
        ] {
            let new_x = px + dx;
            let new_y = py + dy;

            if 
                0 <= new_x && new_x < nx &&
                0 <= new_y && new_y < ny &&
                grid.map_walls[new_y as usize][new_x as usize] == false
            {
                queue.push_back((new_x, new_y, dist+1));
            }
        }
    }

    dists
}

fn count_grid(grid: &Grid) -> i32 {
    assert_eq!(grid.start_positions.len(), grid.end_positions.len());

    let mut all_end_pos = Vec::new();
    let mut all_valid_pos = Vec::new();
    
    for start_pos in grid.start_positions.iter() {
        let result = bfs(grid, start_pos);
        let x: Vec<_> = result.iter().enumerate().filter_map(|(index, x)| {
            if *x == -1 {
                None
            }
            else {
                Some(index)
            }
        }).collect();
        // println!("Finished bfs: {:?}", result);
        // println!("Valid pos: {:?}", x);
        all_valid_pos.push(x);
        all_end_pos.push(result);
    }

    println!("{:?}", all_valid_pos);

    let mut min_dist = i32::MAX;
    for perm in all_valid_pos.iter().multi_cartesian_product() {
        println!("Perm: {:?}", perm);
        
        let mut sum = 0;
        let mut valid = true;

        for (dists, index) in all_end_pos.iter().zip(perm) {
            let d = dists[*index as usize];
            if d == -1 {
                valid = false;
                break
            }
            sum += d;
        }

        if valid {
            min_dist = i32::min(min_dist, sum);
        }
    }

    assert!(min_dist != i32::MAX);
    min_dist
}

fn part1(file_path: &str) -> u64 {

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

        let count = count_grid(grid);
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
    // let file_path = "src/input.txt";
    let file_path = "src/input_main.txt";
    part1(file_path);
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_1() {
        assert_eq!(part1("src/input_test.txt"), 48384u64);
    }
}