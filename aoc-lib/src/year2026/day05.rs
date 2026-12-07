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
    let string = u128::to_string(&x);
    let oct = u128::from_str_radix(&*string, 8).unwrap();
    oct
}


//[1->9] [*7] [oct] [0->9] [3] [bksp] [*9] [/2] [6]

/**the following contains a joke about closure capture and should not be taken seriously**/
fn as_instructions(text:&str)->Vec<instruction>{
    let mut instructions = Vec::with_capacity(10);
    let button_text = text.trim().split(" ");
    for x in button_text {
        if x == "[bksp]" { instructions.push(backspace as fn(u128) -> u128) }
        if x == "[oct]" { instructions.push(oct as fn(u128) -> u128) }
        if x.len() == 6 {
            let from = &x[1..=1];
            let to = &x[4..=4];
            if to == from { instructions.push(|x| -> u128{ x }) }
            match from {
                "1" => match to {
                    "2" => instructions.push(|x: u128| -> u128{ replace(x, "1", "2") }),
                    "3" => instructions.push(|x: u128| -> u128{ replace(x, "1", "3") }),
                    "4" => instructions.push(|x: u128| -> u128{ replace(x, "1", "4") }),
                    "5" => instructions.push(|x: u128| -> u128{ replace(x, "1", "5") }),
                    "6" => instructions.push(|x: u128| -> u128{ replace(x, "1", "6") }),
                    "7" => instructions.push(|x: u128| -> u128{ replace(x, "1", "7") }),
                    "8" => instructions.push(|x: u128| -> u128{ replace(x, "1", "8") }),
                    _ => instructions.push(|x: u128| -> u128{ replace(x, "1", "9") }),
                },
                "2" => match to {
                    "1" => instructions.push(|x: u128| -> u128{ replace(x, "2", "1") }),
                    "3" => instructions.push(|x: u128| -> u128{ replace(x, "2", "3") }),
                    "4" => instructions.push(|x: u128| -> u128{ replace(x, "2", "4") }),
                    "5" => instructions.push(|x: u128| -> u128{ replace(x, "2", "5") }),
                    "6" => instructions.push(|x: u128| -> u128{ replace(x, "2", "6") }),
                    "7" => instructions.push(|x: u128| -> u128{ replace(x, "2", "7") }),
                    "8" => instructions.push(|x: u128| -> u128{ replace(x, "2", "8") }),
                    _ => instructions.push(|x: u128| -> u128{ replace(x, "2", "9") }),
                },
                "3" => match to {
                    "1" => instructions.push(|x: u128| -> u128{ replace(x, "3", "1") }),
                    "2" => instructions.push(|x: u128| -> u128{ replace(x, "3", "2") }),
                    "4" => instructions.push(|x: u128| -> u128{ replace(x, "3", "4") }),
                    "5" => instructions.push(|x: u128| -> u128{ replace(x, "3", "5") }),
                    "6" => instructions.push(|x: u128| -> u128{ replace(x, "3", "6") }),
                    "7" => instructions.push(|x: u128| -> u128{ replace(x, "3", "7") }),
                    "8" => instructions.push(|x: u128| -> u128{ replace(x, "3", "8") }),
                    _ => instructions.push(|x: u128| -> u128{ replace(x, "3", "9") }),
                },
                "4" => match to {
                    "1" => instructions.push(|x: u128| -> u128{ replace(x, "4", "1") }),
                    "2" => instructions.push(|x: u128| -> u128{ replace(x, "4", "2") }),
                    "3" => instructions.push(|x: u128| -> u128{ replace(x, "4", "3") }),
                    "5" => instructions.push(|x: u128| -> u128{ replace(x, "4", "5") }),
                    "6" => instructions.push(|x: u128| -> u128{ replace(x, "4", "6") }),
                    "7" => instructions.push(|x: u128| -> u128{ replace(x, "4", "7") }),
                    "8" => instructions.push(|x: u128| -> u128{ replace(x, "4", "8") }),
                    _ => instructions.push(|x: u128| -> u128{ replace(x, "4", "9") }),
                },
                "5" => match to {
                    "1" => instructions.push(|x: u128| -> u128{ replace(x, "5", "1") }),
                    "2" => instructions.push(|x: u128| -> u128{ replace(x, "5", "2") }),
                    "3" => instructions.push(|x: u128| -> u128{ replace(x, "5", "3") }),
                    "4" => instructions.push(|x: u128| -> u128{ replace(x, "5", "4") }),
                    "6" => instructions.push(|x: u128| -> u128{ replace(x, "5", "6") }),
                    "7" => instructions.push(|x: u128| -> u128{ replace(x, "5", "7") }),
                    "8" => instructions.push(|x: u128| -> u128{ replace(x, "5", "8") }),
                    _ => instructions.push(|x: u128| -> u128{ replace(x, "5", "9") }),
                },
                "6" => match to {
                    "1" => instructions.push(|x: u128| -> u128{ replace(x, "6", "1") }),
                    "2" => instructions.push(|x: u128| -> u128{ replace(x, "6", "2") }),
                    "3" => instructions.push(|x: u128| -> u128{ replace(x, "6", "3") }),
                    "4" => instructions.push(|x: u128| -> u128{ replace(x, "6", "4") }),
                    "5" => instructions.push(|x: u128| -> u128{ replace(x, "6", "5") }),
                    "7" => instructions.push(|x: u128| -> u128{ replace(x, "6", "7") }),
                    "8" => instructions.push(|x: u128| -> u128{ replace(x, "6", "8") }),
                    _ => instructions.push(|x: u128| -> u128{ replace(x, "6", "9") }),
                },
                "7" => match to {
                    "1" => instructions.push(|x: u128| -> u128{ replace(x, "7", "1") }),
                    "2" => instructions.push(|x: u128| -> u128{ replace(x, "7", "2") }),
                    "3" => instructions.push(|x: u128| -> u128{ replace(x, "7", "3") }),
                    "4" => instructions.push(|x: u128| -> u128{ replace(x, "7", "4") }),
                    "5" => instructions.push(|x: u128| -> u128{ replace(x, "7", "5") }),
                    "6" => instructions.push(|x: u128| -> u128{ replace(x, "7", "6") }),
                    "8" => instructions.push(|x: u128| -> u128{ replace(x, "7", "8") }),
                    _ => instructions.push(|x: u128| -> u128{ replace(x, "7", "9") }),
                },
                "8" => match to {
                    "1" => instructions.push(|x: u128| -> u128{ replace(x, "8", "1") }),
                    "2" => instructions.push(|x: u128| -> u128{ replace(x, "8", "2") }),
                    "3" => instructions.push(|x: u128| -> u128{ replace(x, "8", "3") }),
                    "4" => instructions.push(|x: u128| -> u128{ replace(x, "8", "4") }),
                    "5" => instructions.push(|x: u128| -> u128{ replace(x, "8", "5") }),
                    "6" => instructions.push(|x: u128| -> u128{ replace(x, "8", "6") }),
                    "7" => instructions.push(|x: u128| -> u128{ replace(x, "8", "7") }),
                    _ => instructions.push(|x: u128| -> u128{ replace(x, "8", "9") }),
                },
                _ => match to {
                    "1" => instructions.push(|x: u128| -> u128{ replace(x, "9", "1") }),
                    "2" => instructions.push(|x: u128| -> u128{ replace(x, "9", "2") }),
                    "3" => instructions.push(|x: u128| -> u128{ replace(x, "9", "3") }),
                    "4" => instructions.push(|x: u128| -> u128{ replace(x, "9", "4") }),
                    "5" => instructions.push(|x: u128| -> u128{ replace(x, "9", "5") }),
                    "6" => instructions.push(|x: u128| -> u128{ replace(x, "9", "6") }),
                    "7" => instructions.push(|x: u128| -> u128{ replace(x, "9", "7") }),
                    _ => instructions.push(|x: u128| -> u128{ replace(x, "9", "8") }),
                },
            }
        }
        let symbol = x.chars().nth(2).unwrap();
        let value = u128::from_str(&x[3..=3]).unwrap();
        if symbol == '*' {
            match value {
                0 => instructions.push(|x: u128| -> u128{ x * 0 }),
                1 => instructions.push(|x: u128| -> u128{ x * 1 }),
                2 => instructions.push(|x: u128| -> u128{ x * 2 }),
                3 => instructions.push(|x: u128| -> u128{ x * 3 }),
                4 => instructions.push(|x: u128| -> u128{ x * 4 }),
                5 => instructions.push(|x: u128| -> u128{ x * 5 }),
                6 => instructions.push(|x: u128| -> u128{ x * 6 }),
                7 => instructions.push(|x: u128| -> u128{ x * 7 }),
                8 => instructions.push(|x: u128| -> u128{ x * 8 }),
                _ => instructions.push(|x: u128| -> u128{ x * 9 }),
            }
        } else if symbol == '/' {
            match value {
                0 => instructions.push(|x: u128| -> u128{ x / 0 }),
                1 => instructions.push(|x: u128| -> u128{ x / 1 }),
                2 => instructions.push(|x: u128| -> u128{ x / 2 }),
                3 => instructions.push(|x: u128| -> u128{ x / 3 }),
                4 => instructions.push(|x: u128| -> u128{ x / 4 }),
                5 => instructions.push(|x: u128| -> u128{ x / 5 }),
                6 => instructions.push(|x: u128| -> u128{ x / 6 }),
                7 => instructions.push(|x: u128| -> u128{ x / 7 }),
                8 => instructions.push(|x: u128| -> u128{ x / 8 }),
                _ => instructions.push(|x: u128| -> u128{x/ 9}),
            }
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
    let mut found: HashSet<u32> = HashSet::with_capacity(approxmaxsize/4);

    Ok(0)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    // TODO: Implement part 2
    Ok(0)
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
        assert_eq!(result.to_string(), "0");
    }
}
