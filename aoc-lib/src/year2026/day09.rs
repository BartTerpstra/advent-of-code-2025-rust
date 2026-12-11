use std::thread::ScopedJoinHandle;
use crate::utils;
use anyhow::Result;
use crate::year2026::day09::Connection::{CLOSED, OPEN, UNKNOWN};
use crate::year2026::day09::Direction::{DOWN, LEFT, RIGHT, UP};

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 9)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 9 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

#[derive(Clone, PartialEq, Debug)]
enum Connection{
    OPEN,
    CLOSED,
    UNKNOWN,
}
#[derive(Clone, Debug)]
struct Tile{
    left:Connection,
    right:Connection,
    up:Connection,
    down:Connection,
}

fn as_character(tile:&Tile)->char{
    match tile.left {
        Connection::OPEN => {
            match tile.right {
                Connection::OPEN => '═',
                _ => {
                    match tile.up {
                        Connection::OPEN => '╝',
                        _ => {
                            match tile.down {
                                Connection::OPEN => '╗',
                                _ => '#',
                            }
                        }
                    }
                }
            }
        }
        Connection::CLOSED => {
            match tile.right{
                Connection::OPEN => {
                    match tile.up {
                        Connection::OPEN => '╚',
                        _ => {match tile.down{
                            Connection::OPEN => '╔',
                            _ => '&',
                        }}
                    }
                }
                _ => {match tile.up{
                    Connection::OPEN => '║',
                    _ => '#',
                }}
            }
        }
        Connection::UNKNOWN => '.'
    }
}
fn price(c:char)->usize{
    match c {
        '#' => 0,
        '.' => 0,
        '║' => 2,
        '═' => 3,
        '╔' => 5,
        '╗' => 7,
        '╚' => 11,
        '╝' => 13,
        _ => usize::MAX
    }
}

//JL7F#
fn to_tile(c:char)->Tile{
    match c {
        '.' => Tile{left: UNKNOWN, right: UNKNOWN, up: UNKNOWN, down: UNKNOWN },
        '#' => Tile{left: CLOSED, right: CLOSED, up: CLOSED, down: CLOSED },
        'J' => Tile{left: OPEN, right: CLOSED, up: OPEN, down: CLOSED },
        'L' => Tile{left: CLOSED, right: OPEN, up: OPEN, down: CLOSED },
        '7' => Tile{left: OPEN, right: CLOSED, up: CLOSED, down: OPEN },
        'F' => Tile{left: CLOSED, right: OPEN, up: CLOSED, down: OPEN },
        '-' => Tile{left: OPEN, right: OPEN, up: CLOSED, down: CLOSED },
        '|' => Tile{left: CLOSED, right: CLOSED, up: OPEN, down: OPEN },
        _ => Tile{left: UNKNOWN, right: CLOSED, up: OPEN, down: UNKNOWN }, //should never appear
    }
}

fn print(grid:&Grid){
    for line in grid {
        for tile in line {
            print!("{}", as_character(&tile))
        }
        println!();
    }
}

type Grid =Vec<Vec<Tile>>;

#[derive(Clone, Copy)]
enum Direction{
    LEFT,
    RIGHT,
    UP,
    DOWN
}

fn sum_neighbours(y:usize,x:usize,grid:&Grid, type_of: Connection)->(u8,bool,bool,bool,bool){
    //assert y and x are always 1 away from the lowest and highest indexes
    //assert standard graphics convention (0,0 is top left)

    let left = grid[y][x-1].right == type_of;
    let right = grid[y][x+1].left == type_of;
    let up = grid[y-1][x].down == type_of;
    let down = grid[y+1][x].up == type_of;

    let sum =left as u8+right as u8+up as u8+down as u8;
    (sum,left,right,up,down)
}

fn inverse(type_of:&Connection)->Connection{
    if *type_of == UNKNOWN {return  UNKNOWN}
    if *type_of == OPEN{
        CLOSED
    }else {
        OPEN
    }
}

fn neighbours_to_tile(neighbours_lrud:(bool,bool,bool,bool), type_of:Connection) -> Tile{
    let left = if neighbours_lrud.0 {type_of.clone()}else{inverse(&type_of)};
    let right = if neighbours_lrud.1 {type_of.clone()}else{inverse(&type_of)};
    let up = if neighbours_lrud.2 {type_of.clone()}else{inverse(&type_of)};
    let down = if neighbours_lrud.3 {type_of.clone()}else{inverse(&type_of)};

    Tile{
        left,
        right,
        up,
        down,
    }
}

fn calculate_cost(grid: &Grid)->usize{
    let mut sum = 0;
    for y in 1..grid.len()-1 {
        for x in 1..grid[y].len() - 1 {
            let pos_factor = 1 + (y-1) + ((x-1)*1000);
            let tile_val = price(as_character(&grid[y][x]));
            sum += pos_factor*tile_val;
        }
    }
    sum
}

fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    // seems straight forward enough.
    // create grid, apply reduction rules intil nothing was changed.

    //grid is surrounded by # for easier evaluation

    let lines = _input.trim().lines();
    let mut circuitboard: Grid = Vec::with_capacity(100);
    let width = 142; //todo fix cheated
    let upper_row = vec![to_tile('#');width];
    let bottom_row = upper_row.clone();

    circuitboard.push(upper_row);
    for line in lines {
        let mut new_row = Vec::with_capacity(line.trim().len());
        new_row.push(to_tile('#'));
        for char in line.trim().chars() {
            new_row.push(to_tile(char));
        }
        new_row.push(to_tile('#'));
        circuitboard.push(new_row);
    }
    circuitboard.push(bottom_row);

    print(&circuitboard);

    let mut added_detail = true;
    while added_detail{
        added_detail = false;
        for y in 1..circuitboard.len()-1{
            for x in 1..circuitboard[y].len()-1{
                //any unknown == '.'
                if circuitboard[y][x].right == UNKNOWN{
                    //TODO flatten and clean up
                    let open = sum_neighbours(y,x,&circuitboard, OPEN);
                    if (open.0 == 2){
                        circuitboard[y][x] = neighbours_to_tile((open.1,open.2,open.3,open.4), OPEN);
                        added_detail = true;
                    }
                    let closed = sum_neighbours(y,x,&circuitboard, CLOSED);
                    let unknown = sum_neighbours(y,x,&circuitboard, UNKNOWN);
                    if closed.0 == 2 && (unknown.0+open.0) == 2{
                        circuitboard[y][x] = neighbours_to_tile((closed.1,closed.2,closed.3,closed.4), CLOSED);
                        added_detail = true;
                    }
                }
            }
        }
    }

    print(&circuitboard);

    //price
    let sum = calculate_cost(&circuitboard);

    //then when done, do the multiplication.
    Ok(sum)
}

fn total_available_area(grid: &Grid) -> usize{
    let mut sum = 0;
    for line in grid {
        for x in line {
            let char = as_character(x);
            sum+= match char {
                '#' =>0,
                _=>1
            }
        }
    }
    sum
}
fn space_left(grid: &Grid) -> usize{
    let mut sum = 0;
    for line in grid {
        for x in line {
            let char = as_character(x);
            sum+= match char {
                '.' =>1,
                _=>0
            }
        }
    }
    sum
}

fn inverse_direction(direction: Direction)->Direction{
    match direction {
        LEFT => {RIGHT}
        RIGHT => {LEFT}
        UP => {DOWN}
        DOWN => {UP}
    }
}
fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {

    //some intutitive answers come to how you would do this yourself, such as:
    // focus on linking to the smallest pieces first to larger pieces.
    // solve as many local quadrants with only 1 answer.
    //focus on chokepoints.

    //some constraints:
    //you can't open into closed, or close something open
    //you always have 2-3 choices (otherwise do standard induction).

    //heuristics:
    //solving locally is probably faster, because just iterating all the answers takes too long.
    //prefer straight lengths
    //bend into the first pipe you cross
    //prefer bending back towards yourself/the direction your exited once you bend

    //strategy 1:
    //take a continuous area of unknowns and see how many answers there are (atleast 2).
    //then, fire a bolt down all 4 paths in increasing lengths tit-for-tat.
    //if one of them loops, try again (defined as: bolt pipe and return pipe were connected through local cluster)
    //if the bolt length becomes the length of the circuit and it completes, you are done.

    //initial area is chosen as first to stumble upon through exhaustive search, the rest are then done through depth-first,
    // which will only ever if all solutions fail, because if we did things right it is a circle.
    //if all solutions fail, it will have to unwind all solutions until a problem that still had solutions left answers differently.
    //which means we are repeating work going back down, but since the problem is small, it might be fine for now.

    let lines = _input.trim().lines();
    let mut circuitboard: Grid = Vec::with_capacity(100);
    let width = 142; //todo fix cheated
    let upper_row = vec![to_tile('#');width];
    let bottom_row = upper_row.clone();

    circuitboard.push(upper_row);
    for line in lines {
        let mut new_row = Vec::with_capacity(line.trim().len());
        new_row.push(to_tile('#'));
        for char in line.trim().chars() {
            new_row.push(to_tile(char));
        }
        new_row.push(to_tile('#'));
        circuitboard.push(new_row);
    }
    circuitboard.push(bottom_row);

    print(&circuitboard);

    let mut added_detail = true;
    while added_detail{
        added_detail = false;
        for y in 1..circuitboard.len()-1{
            for x in 1..circuitboard[y].len()-1{
                //any unknown == '.'
                if circuitboard[y][x].right == UNKNOWN{
                    //TODO flatten and clean up
                    let open = sum_neighbours(y,x,&circuitboard, OPEN);
                    if (open.0 == 2){
                        circuitboard[y][x] = neighbours_to_tile((open.1,open.2,open.3,open.4), OPEN);
                        added_detail = true;
                    }
                    let closed = sum_neighbours(y,x,&circuitboard, CLOSED);
                    let unknown = sum_neighbours(y,x,&circuitboard, UNKNOWN);
                    if closed.0 == 2 && (unknown.0+open.0) == 2{
                        circuitboard[y][x] = neighbours_to_tile((closed.1,closed.2,closed.3,closed.4), CLOSED);
                        added_detail = true;
                    }
                }
            }
        }
    }

    print(&circuitboard);
    let total_available_area= total_available_area(&circuitboard);
    println!("total area:{}, to go:{} ",total_available_area , space_left(&circuitboard));
    let root = (1,1);//manual, but easy search

    //naive solution
    let mut came_from = DOWN;
    let mut current = root.clone();
    let mut length = 1;
    while true{
        let step = step(&circuitboard, came_from, current);
        current = (step.1,step.2);
        //if current is .
            //init area
            //find contigious
            //load as solvable area?
            //save as solutions.
       // else
            //step

            break;
    }

    //price
    let sum = calculate_cost(&circuitboard);

    //then when done, do the multiplication.
    Ok(sum)
}

fn step(grid: &Grid, came_from: Direction, at: (i32, i32)) -> (Direction,i32, i32) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    const EXAMPLE2: &str= "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "290521");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "2663193");
    }
    #[test]
    fn test_part2_1() {
        let result = solve_part2(EXAMPLE2).unwrap();
        assert_eq!(result.to_string(), "662985");
    }
}
