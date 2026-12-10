use core::panic;
use std::{fs, print, println};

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
    let mut timing: i64 = 0;
    for (py, row) in grid.iter().enumerate() {
        for (px, tile) in row.iter().enumerate() {
            let base_cost = match tile.known_states {
                C1 => 2, // '|'
                C2 => 3, // '-'
                C3 => 5, // 'F'
                C4 => 7, // '7'
                C5 => 11, // 'L'
                C6 => 13, // 'J'
                _ => {
                    if tile.known_states == NONE_DIR && tile.possible_states == NONE_DIR {
                        0
                    }
                    else if tile.known_states == NONE_DIR && tile.possible_states == ALL_DIR {
                        // In a solved grid we should not have any possible states
                        panic!("Cannot calculate cost since tile should've been solved. Received state '.'");
                    }
                    else {
                        panic!("Cannot calculate cost since tile should've been solved. Received {} and {}", tile.known_states, tile.possible_states);
                    }
                }
            };
            let position_factor = 1 + 1000 * (px as i64) + 1 * (py as i64);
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

fn process_tile(grid: &Grid, px: i32, py: i32) -> Tile {
    let ny = grid.len() as i32;
    let nx = grid[0].len() as i32;

    let tile = grid[py as usize][px as usize];
    // println!("tile: {} ({} x {})", get_char(tile), px, py);
    
    // Nothing to infer about this tile
    if tile.possible_states == NONE_DIR {
        return tile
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

        // println!("adj_tile: {}", get_char(adj_tile));

        if adj_tile.known_states & get_opposite_direction(direction) != NONE_DIR {
            new_known_states |= direction;
            new_possible_states &= !direction;
        }
        if adj_tile.possible_states & get_opposite_direction(direction) == NONE_DIR {
            new_known_states &= !direction;
            new_possible_states &= !direction;
        }        

    }

    // TODO: Handle contradiction here
    if new_possible_states.count_ones() == 2 {
        return Tile::new(new_possible_states, NONE_DIR);
    }
    if new_known_states.count_ones() == 2 {
        return Tile::new(new_known_states, NONE_DIR);
    }
    // No inferance
    return tile
}

fn process_grid_once(grid: &Grid) -> Grid {
    let mut new_grid = Grid::new();
    for (py, row) in grid.iter().enumerate() {
        let mut new_row = Vec::new();
        for (px, tile) in row.iter().enumerate() {
            new_row.push( process_tile(grid, px as i32, py as i32) )
        }
        new_grid.push(new_row);
    }
    new_grid
}

fn process_grid_deterministic(grid: &Grid) -> Grid {
    let mut grid = grid.clone();
    for i in 0..100000 {
        println!("");
        println!("");
        println!("--- Step: {}", i);
        let new_grid = process_grid_once(&grid);
        
        print_grid(&new_grid);
        if grid == new_grid {
            break;
        }
        grid = new_grid;
    }
    // assert!(grid == process_grid(&grid));
    panic!("Potentially detected infinite loop... This should never happen");
}

fn main() {
    println!("Hello, world!");
    
    let file_path = "src/input.txt";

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


    let new_grid = process_grid_deterministic(&grid);

    // let new_tile = process_tile(&grid, 1, 0);
    // println!("tile: {}, new_tile: {}", get_char(grid[0][1]), get_char(new_tile));

    // for i in 0..1000 {
    //     println!("");
    //     println!("");
    //     println!("--- Step: {}", i);
    //     let new_grid = process_grid(&grid);
        
    //     print_grid(&new_grid);
    //     if grid == new_grid {
    //         break;
    //     }
    //     grid = new_grid;
    // }
    // assert!(grid == process_grid(&grid));

    // let timing = calculate_timing(&grid);
    // println!("");
    // println!("Time to print grid: {}", timing);

}
