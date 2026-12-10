use core::panic;
use std::{collections::HashSet, fs, print, println};

const NONE_DIR: u8       = 0b000000;
const UP: u8             = 0b000001;
const DOWN: u8           = 0b000010;
const LEFT: u8           = 0b000100;
const RIGHT: u8          = 0b001000;

const ALL_DIR: u8 = UP | DOWN | LEFT | RIGHT;



// Composites
const C1: u8 = UP | DOWN;      // '|'
const C2: u8 = LEFT | RIGHT;   // '-'
const C3: u8 = DOWN | RIGHT;   // 'F'
const C4: u8 = DOWN | LEFT;    // '7'
const C5: u8 = UP | RIGHT;     // 'L'
const C6: u8 = UP | LEFT;      // 'J'


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Tile {
    known_states: u8,
    possible_states: u8,
}
type Grid = Vec<Vec<Tile>>;

impl Tile {
    fn new(known_states: u8, possible_states: u8) -> Self {
        Self { known_states, possible_states }
    }

    fn get_char(&self) -> char {
        let c = match self.known_states {
            C1 => '|',
            C2 => '-',
            C3 => 'F',
            C4 => '7',
            C5 => 'L',
            C6 => 'J',
            _ => {
                if self.known_states == NONE_DIR && self.possible_states == NONE_DIR {
                    '#'
                }
                else if self.known_states == NONE_DIR && self.possible_states == ALL_DIR {
                    '.'
                }
                else {
                    '?'
                }
            },
        };
        c
    }
}




fn print_grid(grid: &Grid) {
    for r in grid.iter() {
        for c in r {
            print!("{}", c.get_char());
        }
        println!("");
    }
}


fn calculate_timing(grid: &Grid) -> i64 {
    // println!("");
    let mut timing: i64 = 0;
    for (py, row) in grid.iter().enumerate() {
        for (px, tile) in row.iter().enumerate() {
            let base_cost: i64 = 
            if tile.possible_states == NONE_DIR {
                let _cost = match tile.known_states {
                    C1 => 2, // '|'
                    C2 => 3, // '-'
                    C3 => 5, // 'F'
                    C4 => 7, // '7'
                    C5 => 11, // 'L'
                    C6 => 13, // 'J'
                    NONE_DIR => 0,
                    _ => panic!("Should never happen"),
                };
                _cost
            }
            else if tile.possible_states == ALL_DIR && tile.known_states == NONE_DIR {
                0
            }
            else {
                0
                // panic!("{}, {}, ({:?})", px, py, tile)
            };

            let position_factor = 1 + 1000 * (px as i64) + 1 * (py as i64);
            // println!("{} x {}", base_cost, position_factor);
            timing += base_cost * position_factor;
        }
    }
    timing
}


fn get_opposite_direction(state: u8) -> u8 {
    match state {
        RIGHT => LEFT,
        LEFT => RIGHT,
        UP => DOWN,
        DOWN => UP,
        _ => panic!("Should not happen"),
    }
}
fn get_direction_vec(state: u8) -> (i32, i32) {
    match state {
        RIGHT => (1, 0),
        LEFT => (-1, 0),
        UP => (0, -1),
        DOWN => (0, 1),
        _ => panic!("Should not happen"),
    }
}

fn process_tile(grid: &Grid, px: i32, py: i32) -> Result<Tile, ()> {
    let ny = grid.len() as i32;
    let nx = grid[0].len() as i32;

    let tile = grid[py as usize][px as usize];
    // println!("tile: {} ({} x {})", get_char(tile), px, py);
    
    // Nothing to infer about this tile
    if tile.possible_states == NONE_DIR {
        return Ok(tile)
    }
    
    let mut new_known_states = tile.known_states;
    let mut new_possible_states = tile.possible_states;

    for (dx, dy, direction) in [
        (0, -1, UP),
        (1, 0, RIGHT),
        (0, 1, DOWN),
        (-1, 0, LEFT),
    ] {
        let adj_tile = {
            if 
                0 <= (px + dx) && 
                (px + dx) < nx &&
                0 <= (py + dy) && 
                (py + dy) < ny
            {
                
                grid[(py+dy) as usize][(px+dx) as usize].clone()
            }
            else {
                // Same as an obstruction tile
                Tile::new(NONE_DIR, NONE_DIR)
            }
        };

        // println!("adj_tile: {} ({:?})", adj_tile.get_char(), adj_tile);

        if adj_tile.known_states & get_opposite_direction(direction) != NONE_DIR {
            new_known_states |= direction;
            new_possible_states &= !direction;
        }
        else if adj_tile.possible_states & get_opposite_direction(direction) == NONE_DIR {
            new_known_states &= !direction;
            new_possible_states &= !direction;
        }        

    }

    // println!("\nrishi {}, {}", new_known_states, new_possible_states);

    if new_known_states.count_ones() + new_possible_states.count_ones() == 2 {
        assert!( (new_known_states | new_possible_states).count_ones() == 2 );
        return Ok(Tile::new(new_known_states | new_possible_states, NONE_DIR));
    }
    else if new_known_states.count_ones() == 2 {
        return Ok(Tile::new(new_known_states, NONE_DIR));
    }

    // Check for contradictions
    if 
        new_known_states.count_ones() > 2 ||
        (new_known_states.count_ones() < 2 && new_known_states.count_ones() + new_possible_states.count_ones() < 2)
    {
        return Err(());
    }

    // No inference
    // return tile;
    return Ok(Tile::new(new_known_states, new_possible_states));

}

fn process_grid_once(grid: &Grid) -> Result<Grid, ()> {
    let mut new_grid = Grid::new();
    for (py, row) in grid.iter().enumerate() {
        let mut new_row = Vec::new();
        for (px, tile) in row.iter().enumerate() {
            let new_tile = process_tile(grid, px as i32, py as i32)?;
            new_row.push(new_tile)
        }
        new_grid.push(new_row);
    }
    Ok(new_grid)
}

fn check_continuous_path_single(grid: &Grid, starting_node: (i32, i32)) -> Result<(bool, HashSet<(i32, i32)>), ()> {
    let starting_tile = grid[starting_node.1 as usize][starting_node.0 as usize];
    assert!(starting_tile.possible_states == NONE_DIR && starting_tile.known_states != NONE_DIR);

    let mut cur_node = starting_node;
    let mut incoming_dir = {
        let mut res = None;
        for dir in [UP, RIGHT, DOWN, LEFT] {
            if grid[cur_node.1 as usize][cur_node.0 as usize].known_states & dir != NONE_DIR {
                res = Some(dir);
                break
            }
        }
        res.unwrap()
    };
    let mut loop_length = 0;
    let mut visited = HashSet::new();

    loop {
        visited.insert(cur_node);
        let (px, py) = cur_node;
        let tile = grid[py as usize][px as usize];
        
        if tile.possible_states != NONE_DIR {
            // Not solved yet
            return Ok((false, visited));
        }

        let next_direction = tile.known_states & !incoming_dir;
        if next_direction.count_ones() > 1 {
            // Contradiction
            return Err(());
        }
        else if next_direction.count_ones() < 1 {
            // Contradiction
            return Err(());
        }
        
        let (dx, dy) = get_direction_vec(next_direction);
        cur_node = (px + dx, py + dy);
        incoming_dir = get_opposite_direction(next_direction);
        loop_length += 1;

        if cur_node == starting_node {
            break;
        }
    }

    // Count number of elements that are not an obstruction
    let expected_length = grid.iter().flatten().filter(|x| {
        // Remove all obstructions
        if x.possible_states == NONE_DIR && x.known_states == NONE_DIR { false } else { true }
    }).count();
    
    // println!("loop length: {}, expected_len: {}", loop_length, expected_length);
    if loop_length == expected_length {
        Ok((true, visited))
    }
    else {
        // Contradiction
        return Err(());
    }
}

fn check_continuous_path(grid: &Grid, changed_indices: &HashSet<(i32, i32)>) -> Result<bool, ()> {
    // grid is partially solved. Dont assume its fully solved
    // Return true if there is a continuous path
    // Return false if not enough info
    // Return Err if we run into a contradiction

    // let starting_node = (0i32, 0i32);
    // let starting_node = 
    let cols = grid[0].len();
    let mut starting_nodes: HashSet<_> = grid.iter().flatten().enumerate().filter_map(|(n, tile)| {
        let py = n / cols;
        let px = n % cols;

        if tile.possible_states == NONE_DIR && tile.known_states != NONE_DIR {
            Some((px as i32, py as i32))
        }
        else {
            None
        }
    }).collect();

    if !changed_indices.is_empty() {
        // Only consider the changed indices
        starting_nodes.retain(|x| changed_indices.contains(x));
    }
    while !starting_nodes.is_empty() {
        let candidate = starting_nodes.iter().next().unwrap();
        let (is_valid, visited) = check_continuous_path_single(grid, *candidate)?;
        if is_valid {
            return Ok(true);
        }
        
        // Remove all nodes
        for x in visited.iter() {
            starting_nodes.remove(x);
        }
    }
    return Ok(false);
}

fn get_changed_indices(grid: &Grid, new_grid: &Grid) -> HashSet<(i32, i32)> {
    let mut ret = HashSet::new();

    for (py, row) in grid.iter().enumerate() {
        for (px, tile) in row.iter().enumerate() {
            if tile.clone() != new_grid[py][px].clone() {
                ret.insert((px as i32, py as i32));
            }
        }
    }

    ret
}

fn process_grid_deterministic(grid: &Grid) -> Result<Grid, ()> {
    let mut grid = grid.clone();
    for i in 0..1000 {
        // println!("");
        // println!("");
        // println!("--- Step: {}", i);
        let new_grid = process_grid_once(&grid)?;

        let changed_indices = get_changed_indices(&grid, &new_grid);

        // Check if partially solved grid has a small closed loop
        if check_continuous_path(&new_grid, &changed_indices)? {
            return Ok(new_grid);
        }

        if grid == new_grid {
            // println!("Same grid");
            return Ok(new_grid);
        }
        // print_grid(&new_grid);
        grid = new_grid;
    }
    // assert!(grid == process_grid(&grid));
    panic!("Potentially detected infinite loop... This should never happen");
}

fn process_grid_with_assumptions(grid: &Grid, depth: u32) -> Result<Grid, ()> {
    // Run deterministic once at the start
    let mut grid = process_grid_deterministic(&grid)?;
    
    // println!("Assumption grid: ");
    // print_grid(&grid);

    let cols = grid[0].len();
    // Find node with an assumption
    let nodes: Vec<_> = grid.iter().flatten().enumerate().filter_map(|(n, tile)| {
        let py = n / cols;
        let px = n % cols;
        
        if tile.possible_states == NONE_DIR {
            None
        }
        // Only make simple assumptions 
        else if ! (tile.possible_states.count_ones() == 2 && tile.known_states.count_ones() == 1) {
            None
        }
        else {
            Some((px, py, tile))
        }

    }).collect();

    if depth == 0 {
        print_grid(&grid);
    }
    
    if depth < 80 {
        for _ in 0..depth {
            print!(" ");
        }
        println!("-> number of assumptions: {}", nodes.len())
    }

    
    if nodes.len() == 0 {
        // No assumptions
        return Ok(grid);
    }
    let (px, py, _) = nodes[0];
    let old_possible_states = grid[py][px].possible_states;
    // Make an assumption
    for dir in [UP, RIGHT, DOWN, LEFT] {
        if old_possible_states & dir != NONE_DIR {
            // println!("-- Node (Tile known_states: {}, possible_states: {}) at ({}, {}): Making assumption {}", grid[py][px].known_states, old_possible_states, px, py, dir);
            grid[py][px].possible_states = dir;
            if let Ok(g) = process_grid_with_assumptions(&grid, depth+1) {
                return Ok(g);
            }
        }
    }
    // None of the assumptions worked, so return an Err
    return Err(());

}

fn solve_grid(grid: &Grid) -> Grid {
    let mut grid = grid.clone();
    loop {
        let new_grid = process_grid_with_assumptions(&grid, 0).unwrap();
        if grid == new_grid {
            return new_grid;
        }
        grid = new_grid;
    }
}

fn main() {
    // let file_path = "src/input.txt";
    let file_path = "src/input_main.txt";
    solve_file(file_path);
}

fn solve_file(file_path: &str) -> i64 {
    let mut grid = Grid::new();
    for line in fs::read_to_string(file_path).expect("Should have been able to read the file").lines() {
        let row: Vec<Tile> = line.chars().map(|x| {
            match x {
                '.' => Tile::new(NONE_DIR, ALL_DIR),
                '#' => Tile::new(NONE_DIR, NONE_DIR),
                '|' => Tile::new(UP | DOWN, NONE_DIR),
                '-' => Tile::new(LEFT | RIGHT, NONE_DIR),
                'F' => Tile::new(DOWN | RIGHT, NONE_DIR),
                '7' => Tile::new(DOWN | LEFT, NONE_DIR),
                'L' => Tile::new(UP | RIGHT, NONE_DIR),
                'J' => Tile::new(UP | LEFT, NONE_DIR),
                _ => panic!("Should not happen"),
            }
        }).collect();

        grid.push(row);
    }

    let ny = grid.len();
    let nx = grid[0].len();

    println!("Grid {} x {}", ny, nx);
    println!("--- Step: starting");
    print_grid(&grid);
    println!("");
    
    
    // let new_tile = process_tile(&grid, 1, 2);
    // println!("\n{}, ({:?})", new_tile.get_char(), new_tile);    
    // let new_grid = process_grid_deterministic(&grid).unwrap();

    // println!("check_continuous: {:?}", check_continuous_path(&grid));

    let final_grid = solve_grid(&grid);
    
    println!("");
    println!("");
    println!("Final grid:");
    print_grid(&final_grid);

    let timing = calculate_timing(&final_grid);
    println!("");
    println!("Time to print grid: {}", timing);
    timing
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_1() {
        assert_eq!(solve_file("src/input_test_1.txt"), 662985);
    }

    #[test]
    fn grid_2() {
        assert_eq!(solve_file("src/input_test_2.txt"), 2663193);
    }
}