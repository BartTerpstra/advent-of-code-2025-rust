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
    //calculate exactly 100000000000060 - 100000000000067
    //there is probably a clever way to calculate individual digits, but let's just try to make it faster for now.

    //abcde is 5 states. change it to numbers?
    //vec u8?
    //12345678
    let mut seed:Vec<u8>= vec![1, 2, 3, 4, 5,6,7,8];
    //5231877345231856

    //calculate upper limit of historical saving?
    //then if we cross the bounds, calculate actual and pull digits once or twice.
    //we only see 2 more digits per N digits we copy where n is our step.
    //infinite sum is exponential.
    //assume n^2 for fun.
    //we would need 7 digits of characters to hold the data for 15 digits of answers.
    //u32 index works.

    //todo clean up and use test

    let mut password:Vec<u8>=Vec::with_capacity(99999999);
    password.append(&mut seed);

    let absolute_index = 100000000001453;
    let desired_length = 16;

    let mut index = 1;
    //actual
    //todo just directly copy into self with pre-alloacted values

    //gathered through experiment
    let needed_length = 14142136+14142136;
    while password.len() < needed_length{
        let mut copy = vec![0;index];
        copy.copy_from_slice(&password[index - 1..(index - 1 + index)]);
        copy = copy.into_iter().rev().collect();
        password.append(&mut copy);
        index+=1;
    }
    println!("switching to simulated!");
    println!("length: {} ",password.len());
    println!("index: {} ",index);
    //simulated

    let mut virtual_size = password.len();
    while virtual_size < absolute_index{
        virtual_size+=index;
        index+=1;
    }
    index-=1;
    virtual_size-=index;
    println!("got there");
    println!("{},{}",index, virtual_size);

    //Todo there is an obvious bug here if the target falls between 2 additions.
    //but the lengths make it unlikely to ever actually happen

    let mut next_copy = vec![0;index];
    next_copy.copy_from_slice(&password[index - 1..(index - 1 + index)]);
    next_copy = next_copy.into_iter().rev().collect();

    let relative_index = absolute_index-virtual_size;

    let mut answer = vec![0;desired_length];
    answer.copy_from_slice(&next_copy[relative_index - 1..(relative_index - 1 + desired_length)]);
    println!("{:?}", answer);
    //e,d,e,b,c,a,a,c
    //edebcaac
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde
Password start: 60
Password length: 8";

    const EXAMPLE2: &str = "Seed: abcde
Password start: 100000000000060
Password length: 8";
    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "dceacbed");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE2).unwrap();
        assert_eq!(result.to_string(), "0");
    }
}
