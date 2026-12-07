use std::collections::HashSet;
use std::str::FromStr;
use crate::utils;
use anyhow::Result;
use colored::Colorize;

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 5)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 5 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

type instruction = fn(u128)->u128;

fn append(x:u128, number: &str) ->u128{
    let string = u128::to_string(&x);
    let append = string+number;
    u128::from_str(append.as_str()).unwrap()
}

fn replace(x:u128, from: &str, to:&str) ->u128{
    let string = u128::to_string(&x);
    let repl = string.replace(&from, &to);
    u128::from_str(repl.as_str()).unwrap()
}
fn backspace(x:u128)->u128{
    let string = u128::to_string(&x);
    let back = &string[0..string.len()-1];
    if back.len() == 0 {return 0}
    u128::from_str(&back).unwrap()
}

fn oct(x:u128)->u128{
    let string = format!("{x:o}");
    let oct = u128::from_str(&*string).unwrap();
    oct
}


//[1->9] [*7] [oct] [0->9] [3] [bksp] [*9] [/2] [6]

/**the following contains a joke about closure capture and should not be taken seriously**/
fn as_instructions(text:&str)->Vec<instruction>{
    let mut instructions = Vec::with_capacity(10);
    let button_text = text.trim().split(" ");
    for x in button_text {
        if x == "[bksp]" { instructions.push(backspace as fn(u128) -> u128);continue}
        if x == "[oct]" { instructions.push(oct as fn(u128) -> u128);continue }
        if x.len() == 6 {
            let from = &x[1..=1];
            let to = &x[4..=4];
            if to == from { instructions.push(|x| -> u128{ x }) ;continue}
            instructions.push(
            match from {
                "0" => match to {
                    "1" => |x: u128| -> u128{ replace(x, "0", "1")},
                    "2" => |x: u128| -> u128{ replace(x, "0", "2")},
                    "3" => |x: u128| -> u128{ replace(x, "0", "3")},
                    "4" => |x: u128| -> u128{ replace(x, "0", "4")},
                    "5" => |x: u128| -> u128{ replace(x, "0", "5")},
                    "6" => |x: u128| -> u128{ replace(x, "0", "6")},
                    "7" => |x: u128| -> u128{ replace(x, "0", "7")},
                    "8" => |x: u128| -> u128{ replace(x, "0", "8")},
                    _ => |x: u128| -> u128{ replace(x, "0", "9")},
                },
                "1" => match to {
                    "0" => |x: u128| -> u128{ replace(x, "1", "0")},
                    "2" => |x: u128| -> u128{ replace(x, "1", "2")},
                    "3" => |x: u128| -> u128{ replace(x, "1", "3")},
                    "4" => |x: u128| -> u128{ replace(x, "1", "4")},
                    "5" => |x: u128| -> u128{ replace(x, "1", "5")},
                    "6" => |x: u128| -> u128{ replace(x, "1", "6")},
                    "7" => |x: u128| -> u128{ replace(x, "1", "7")},
                    "8" => |x: u128| -> u128{ replace(x, "1", "8")},
                    _ => |x: u128| -> u128{ replace(x, "1", "9")},
                },
                "2" => match to {
                    "0" => |x: u128| -> u128{ replace(x, "2", "0")},
                    "1" => |x: u128| -> u128{ replace(x, "2", "1")},
                    "3" => |x: u128| -> u128{ replace(x, "2", "3")},
                    "4" => |x: u128| -> u128{ replace(x, "2", "4")},
                    "5" => |x: u128| -> u128{ replace(x, "2", "5")},
                    "6" => |x: u128| -> u128{ replace(x, "2", "6")},
                    "7" => |x: u128| -> u128{ replace(x, "2", "7")},
                    "8" => |x: u128| -> u128{ replace(x, "2", "8")},
                    _ => |x: u128| -> u128{ replace(x, "2", "9")},
                },
                "3" => match to {
                    "0" => |x: u128| -> u128{ replace(x, "3", "0")},
                    "1" => |x: u128| -> u128{ replace(x, "3", "1")},
                    "2" => |x: u128| -> u128{ replace(x, "3", "2")},
                    "4" => |x: u128| -> u128{ replace(x, "3", "4")},
                    "5" => |x: u128| -> u128{ replace(x, "3", "5")},
                    "6" => |x: u128| -> u128{ replace(x, "3", "6")},
                    "7" => |x: u128| -> u128{ replace(x, "3", "7")},
                    "8" => |x: u128| -> u128{ replace(x, "3", "8")},
                    _ => |x: u128| -> u128{ replace(x, "3", "9")},
                },
                "4" => match to {
                    "0" => |x: u128| -> u128{ replace(x, "4", "0")},
                    "1" => |x: u128| -> u128{ replace(x, "4", "1")},
                    "2" => |x: u128| -> u128{ replace(x, "4", "2")},
                    "3" => |x: u128| -> u128{ replace(x, "4", "3")},
                    "5" => |x: u128| -> u128{ replace(x, "4", "5")},
                    "6" => |x: u128| -> u128{ replace(x, "4", "6")},
                    "7" => |x: u128| -> u128{ replace(x, "4", "7")},
                    "8" => |x: u128| -> u128{ replace(x, "4", "8")},
                    _ => |x: u128| -> u128{ replace(x, "4", "9")},
                },
                "5" => match to {
                    "0" => |x: u128| -> u128{ replace(x, "5", "0")},
                    "1" => |x: u128| -> u128{ replace(x, "5", "1")},
                    "2" => |x: u128| -> u128{ replace(x, "5", "2")},
                    "3" => |x: u128| -> u128{ replace(x, "5", "3")},
                    "4" => |x: u128| -> u128{ replace(x, "5", "4")},
                    "6" => |x: u128| -> u128{ replace(x, "5", "6")},
                    "7" => |x: u128| -> u128{ replace(x, "5", "7")},
                    "8" => |x: u128| -> u128{ replace(x, "5", "8")},
                    _ => |x: u128| -> u128{ replace(x, "5", "9")},
                },
                "6" => match to {
                    "0" => |x: u128| -> u128{ replace(x, "6", "0")},
                    "1" => |x: u128| -> u128{ replace(x, "6", "1")},
                    "2" => |x: u128| -> u128{ replace(x, "6", "2")},
                    "3" => |x: u128| -> u128{ replace(x, "6", "3")},
                    "4" => |x: u128| -> u128{ replace(x, "6", "4")},
                    "5" => |x: u128| -> u128{ replace(x, "6", "5")},
                    "7" => |x: u128| -> u128{ replace(x, "6", "7")},
                    "8" => |x: u128| -> u128{ replace(x, "6", "8")},
                    _ => |x: u128| -> u128{ replace(x, "6", "9")},
                },
                "7" => match to {
                    "0" => |x: u128| -> u128{ replace(x, "7", "0")},
                    "1" => |x: u128| -> u128{ replace(x, "7", "1")},
                    "2" => |x: u128| -> u128{ replace(x, "7", "2")},
                    "3" => |x: u128| -> u128{ replace(x, "7", "3")},
                    "4" => |x: u128| -> u128{ replace(x, "7", "4")},
                    "5" => |x: u128| -> u128{ replace(x, "7", "5")},
                    "6" => |x: u128| -> u128{ replace(x, "7", "6")},
                    "8" => |x: u128| -> u128{ replace(x, "7", "8")},
                    _ => |x: u128| -> u128{ replace(x, "7", "9")},
                },
                "8" => match to {
                    "0" => |x: u128| -> u128{ replace(x, "8", "0")},
                    "1" => |x: u128| -> u128{ replace(x, "8", "1")},
                    "2" => |x: u128| -> u128{ replace(x, "8", "2")},
                    "3" => |x: u128| -> u128{ replace(x, "8", "3")},
                    "4" => |x: u128| -> u128{ replace(x, "8", "4")},
                    "5" => |x: u128| -> u128{ replace(x, "8", "5")},
                    "6" => |x: u128| -> u128{ replace(x, "8", "6")},
                    "7" => |x: u128| -> u128{ replace(x, "8", "7")},
                    _ => |x: u128| -> u128{ replace(x, "8", "9")},
                },
                _ => match to {
                    "0" => |x: u128| -> u128{ replace(x, "9", "0")},
                    "1" => |x: u128| -> u128{ replace(x, "9", "1")},
                    "2" => |x: u128| -> u128{ replace(x, "9", "2")},
                    "3" => |x: u128| -> u128{ replace(x, "9", "3")},
                    "4" => |x: u128| -> u128{ replace(x, "9", "4")},
                    "5" => |x: u128| -> u128{ replace(x, "9", "5")},
                    "6" => |x: u128| -> u128{ replace(x, "9", "6")},
                    "7" => |x: u128| -> u128{ replace(x, "9", "7")},
                    _ => |x: u128| -> u128{ replace(x, "9", "8")},
                },
            });
            continue;
        }
        if x.len() == 3{
            let num = &x[1..=1];
            instructions.push(
              match num{
                  "1" => |x:u128|->u128{append(x, "1")},
                  "2" => |x:u128|->u128{append(x, "2")},
                  "3" => |x:u128|->u128{append(x, "3")},
                  "4" => |x:u128|->u128{append(x, "4")},
                  "5" => |x:u128|->u128{append(x, "5")},
                  "6" => |x:u128|->u128{append(x, "6")},
                  "7" => |x:u128|->u128{append(x, "7")},
                  "8" => |x:u128|->u128{append(x, "8")},
                  _ => |x:u128|->u128{append(x, "9")},
              }
            );
            continue;
        }
        let symbol = x.chars().nth(1).unwrap();
        let value = u128::from_str(&x[2..=2]).unwrap();
        if symbol == '*' {
            instructions.push(
            match value {
                0 => |x: u128| -> u128{ x * 0 },
                1 => |x: u128| -> u128{ x * 1 },
                2 => |x: u128| -> u128{ x * 2 },
                3 => |x: u128| -> u128{ x * 3 },
                4 => |x: u128| -> u128{ x * 4 },
                5 => |x: u128| -> u128{ x * 5 },
                6 => |x: u128| -> u128{ x * 6 },
                7 => |x: u128| -> u128{ x * 7 },
                8 => |x: u128| -> u128{ x * 8 },
                _ => |x: u128| -> u128{ x * 9 },
            });
        } else if symbol == '/' {
            instructions.push( match value {
                1 => |x: u128| -> u128{ x / 1 },
                2 => |x: u128| -> u128{ x / 2 },
                3 => |x: u128| -> u128{ x / 3 },
                4 => |x: u128| -> u128{ x / 4 },
                5 => |x: u128| -> u128{ x / 5 },
                6 => |x: u128| -> u128{ x / 6 },
                7 => |x: u128| -> u128{ x / 7 },
                8 => |x: u128| -> u128{ x / 8 },
                _ => |x: u128| -> u128{x/ 9},
            });
        }
    }
    instructions
}
fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    let instructions = as_instructions(_input);
    //naive:
    //for every instruction
    //do, add
    //for every instruction
    //do add
    //for every instruction
    //do add
    //count

    //depth first exploration with max depth 3 into a hashset of size ~9!
    let approxmaxsize: usize = 362880;
    let mut found: HashSet<u128> = HashSet::with_capacity(approxmaxsize/4);

    for x in &instructions {
        for y in &instructions {
            for z in &instructions {
                let val = z(y(x(0)));
                found.insert(val);
            }
        }
    }

    //7039 is too low
    let sum:u128 = found.iter().sum();
    Ok(sum)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    let instructions = as_instructions(_input);

    //depth first exploration with max depth 3 into a hashset of size ~9!
    let mut found: HashSet<u128> = HashSet::with_capacity(10000);

    let mut found_something = true;
    let mut head = [0];
    let mut trail:Vec<u128> = Vec::with_capacity(100);

    trail.push(0);

    while found_something{
        found_something = false;
        let head = trail;
        trail = Vec::with_capacity(100);

        for x in head {
            for instr in &instructions {
                let candidate = instr(x);
                if candidate > 9999 {continue} //can not affect display

                if found.insert(candidate){
                    found_something = true;
                    trail.push(candidate);
                }
            }
        }
    }

    let sum:u128 = found.iter().sum();
    Ok(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "4268");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "35332647");
    }
}
