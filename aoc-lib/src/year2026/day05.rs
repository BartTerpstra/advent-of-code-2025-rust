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

fn as_instructions(text:&str)->Vec<instruction>{
    let mut instructions = Vec::with_capacity(10);
    let button_text = text.trim().split(" ");
    for x in button_text {
        if x == "[bksp]"{instructions.push(backspace as fn(u128) -> u128)}
        if x == "[oct]"{instructions.push(oct as fn(u128) -> u128)}
        if x.len() == 6{
            let from = &x[1..=1];
            let to = &x[4..=4];
            instructions.push(move |x:u128|->u128{replace(x, from, to)})
        }
        let symbol = x.chars().nth(2).unwrap();
        let value = u128::from_str(&x[3..=3]).unwrap();
        if  symbol == '*'{
            instructions.push(move |x:u128| -> u128{x*value});
        }else if symbol == '/'{
            instructions.push(|x:u128| -> u128{x/value});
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
