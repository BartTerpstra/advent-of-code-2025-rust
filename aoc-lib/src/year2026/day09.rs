use crate::utils;
use anyhow::Result;
use crate::year2026::day09::Connection::{CLOSED, OPEN, UNKNOWN};

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 9)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 9 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

enum Connection{
    OPEN,
    CLOSED,
    UNKNOWN,
}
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

fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    // seems straight forward enough.
    // create grid, apply reduction rules intil nothing was changed.
    let lines = _input.trim().lines();
    let mut answer: Vec<Vec<Tile>> = Vec::with_capacity(100);
    for line in lines {
        let mut new_row = Vec::with_capacity(line.len());
        for char in line.chars() {
            new_row.push(to_tile(char));
        }
        answer.push(new_row);
    }
    for x in answer {
        for y in x {
            print!("{}", as_character(&y))
        }
        println!();
    }

    // reduction rule: if either 2 open or 2 closed, set tile.

    //then when done, do the multiplication.
    Ok(0)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    // TODO: Implement part 2
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "...#..
......
F...F.
L..7..
......
...#..";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "290521");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "0");
    }
}
