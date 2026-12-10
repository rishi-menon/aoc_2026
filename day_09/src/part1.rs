use core::panic;
use std::{fs, print, println};

const UP: i32             = 0b000001;
const DOWN: i32           = 0b000010;
const LEFT: i32           = 0b000100;
const RIGHT: i32          = 0b001000;
const UNKNOWN: i32        = 0b010000;
const OBSTRUCTION: i32    = 0b100000;

// Composites
const C1: i32 = UP | DOWN;      // '|'
const C2: i32 = LEFT | RIGHT;   // '-'
const C3: i32 = DOWN | RIGHT;   // 'F'
const C4: i32 = DOWN | LEFT;    // '7'
const C5: i32 = UP | RIGHT;     // 'L'
const C6: i32 = UP | LEFT;      // 'J'


fn print_grid(grid: &Vec<Vec<i32>>) {
    for r in grid.iter() {
        for c in r {
            print!("{}", get_char(*c));
        }
        println!("");
    }

}
fn get_char(state: i32) -> char {
    let c = match state {
        UNKNOWN => '.',
        OBSTRUCTION => '#',
        C1 => '|',
        C2 => '-',
        C3 => 'F',
        C4 => '7',
        C5 => 'L',
        C6 => 'J',
        _ => panic!("Unknown state {}", state),
    };
    c
}

fn get_opposite_direction(state: i32) -> i32 {
    match state {
        RIGHT => LEFT,
        LEFT => RIGHT,
        UP => DOWN,
        DOWN => UP,
        _ => panic!("Should not happen"),
    }
}

fn process_tile(grid: &Vec<Vec<i32>>, px: i32, py: i32) -> i32 {
    let ny = grid.len() as i32;
    let nx = grid[0].len() as i32;

    let tile = grid[py as usize][px as usize];
    // println!("tile: {} ({} x {})", get_char(tile), px, py);

    if tile != UNKNOWN {
        return tile
    }
    
    let mut unobstructed_shape = 0;
    let mut forced_shape = 0;

    let mut num_obstruction = 0;
    let mut num_force_directions = 0;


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
                grid[(py+dy) as usize][(px+dx) as usize]
            }
            else {
                OBSTRUCTION
            }
        };

        // println!("adj_tile: {}", get_char(adj_tile));


        let obstructed_tile = {
            if adj_tile == OBSTRUCTION {
                true
            }
            else if adj_tile == UNKNOWN {
                false
            }
            else if adj_tile & get_opposite_direction(direction) == 0 {
                true
            }
            else {
                false
            }
        };
        

        if adj_tile != OBSTRUCTION && adj_tile != UNKNOWN && adj_tile & get_opposite_direction(direction) != 0 {
            num_force_directions += 1;
            forced_shape |= direction;
        }

        if obstructed_tile
        {
            num_obstruction += 1;
        }
        else {
            unobstructed_shape |= direction;
        }
    }


    if num_obstruction == 2 {
        return unobstructed_shape & (UP | DOWN | LEFT | RIGHT)
    }
    if num_force_directions == 2 {
        return forced_shape & (UP | DOWN | LEFT | RIGHT);
    }

    // No inferance
    return tile
}

fn process_grid(grid: &Vec<Vec<i32>>) -> Vec<Vec<i32>> {
    let mut new_grid = Vec::new();
    for (py, row) in grid.iter().enumerate() {
        let mut new_row = Vec::new();
        for (px, tile) in row.iter().enumerate() {
            new_row.push( process_tile(grid, px as i32, py as i32) )
        }
        new_grid.push(new_row);
    }

    new_grid
}

fn calculate_timing(grid: &Vec<Vec<i32>>) -> i64 {
    println!("");
    let mut timing: i64 = 0;
    for (py, row) in grid.iter().enumerate() {
        for (px, tile) in row.iter().enumerate() {
            let base_cost = match *tile {
                C1 => 2, // '|'
                C2 => 3, // '-'
                C3 => 5, // 'F'
                C4 => 7, // '7'
                C5 => 11, // 'L'
                C6 => 13, // 'J'
                (UNKNOWN | OBSTRUCTION) => 0,
                _ => panic!("Unknown cost for tile: {tile}"),
            };
            let position_factor = 1 + 1000 * (px as i64) + 1 * (py as i64);
            println!("{} x {}", base_cost, position_factor);
            timing += base_cost * position_factor;
        }
    }
    timing
}

fn main() {
    println!("Hello, world!");
    
    let file_path = "src/input.txt";

    let mut grid = Vec::new();
    for line in fs::read_to_string(file_path).expect("Should have been able to read the file").lines() {
        let row: Vec<i32> = line.chars().map(|x| {
            match x {
                '.' => UNKNOWN,
                '#' => OBSTRUCTION,
                '|' => UP | DOWN,
                '-' => LEFT | RIGHT,
                'F' => DOWN | RIGHT,
                '7' => DOWN | LEFT,
                'L' => UP | RIGHT,
                'J' => UP | LEFT,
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


    // let new_tile = process_tile(&grid, 1, 0);
    // println!("tile: {}, new_tile: {}", get_char(grid[0][1]), get_char(new_tile));

    for i in 0..1000 {
        println!("");
        println!("");
        println!("--- Step: {}", i);
        let new_grid = process_grid(&grid);
        
        print_grid(&new_grid);
        if grid == new_grid {
            break;
        }
        grid = new_grid;
    }
    assert!(grid == process_grid(&grid));

    let timing = calculate_timing(&grid);
    println!("");
    println!("Time to print grid: {}", timing);

}
