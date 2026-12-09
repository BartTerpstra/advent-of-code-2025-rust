use std::str::FromStr;
use crate::utils;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 8)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 8 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

fn parse(str:&str)->(&str,usize,usize){
    //assert file is always formatted correctly
    let lines:Vec<_> = str.trim().lines().collect();
    let seed = lines[0].split(" ").skip(1).next().unwrap();
    let start = lines[1].split(" ").skip(2).next().map(usize::from_str).unwrap().unwrap();
    let length = lines[2].split(" ").skip(2).next().map(usize::from_str).unwrap().unwrap();
    (seed, start, length)
}
fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    let setting = parse(_input);

    let mut password:String = setting.0.parse()?;
    let mut index = 1;//var n
    while password.len() < setting.1+setting.2{
        let copy = &password[index-1..(index-1+index)];
        password = password.chars().chain(copy.chars().rev()).collect();
        index+=1;
        println!("{}", password)
    }

    //TODO this is a crime. but I don't understand how to do it nicer rn
    let mut answer:String = "yo".parse()?;
    password[setting.1-1..(setting.1-1+setting.2)].clone_into(&mut answer);
    Ok(answer)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    // TODO: Implement part 2
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "dceacbed");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "0");
    }
}
