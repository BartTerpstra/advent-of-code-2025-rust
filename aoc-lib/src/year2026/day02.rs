use std::collections::HashMap;
use crate::utils;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 2)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 2 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

fn distance_with_mod(landscape: &Vec<char>, mut index:usize, target:char)->(usize,u8){
    //assert target exists in landscape

    //walk forwards until target is found
    let mut travel = 0;
    loop {
        index += 1;
        travel += 1;
        if index >= landscape.len() {
            index = 0;
        }
        if landscape[index] == target {
            return (index, travel);
        }
    }
}
fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    let landscape:Vec<char> = "roygbv".chars().collect();
    let program: Vec<char> = _input.trim().chars().collect();
    let mut total_distance:u128 = 0;
    let mut index = 0;
    for target in program {
        let step = distance_with_mod(&landscape,index,target);
        index = step.0;
        total_distance+=step.1 as u128
    }
    Ok(total_distance)
}

fn distance(len: usize, start:usize, end:usize) -> u8{
    if start == end {return len as u8;}
    if start < end {return (end-start) as u8;}
    if start > end {return (len as i8 - (start as i8 - end as i8)) as u8 }
    0
}
fn max_distance_with_mod(landscape: &Vec<char>, supply: &HashMap<char, u16>, mut index:usize)->(char,u8, usize){
    //assert target exists in landscape

    let start = index;
    //walk backwards, as to find the first char that still has supply
    loop {
        if *supply.get(&landscape[index]).unwrap() > 0 {
            return (landscape[index], distance(landscape.len(), start, index), index);
        }

        if index == 0 {
            index = landscape.len()-1;
        }else {
            index -= 1;
        }
    }
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    let landscape:Vec<char> = "roygbv".chars().collect();
    let mut index = 0; //start on red

    //get instructions as frequency map, because we get to pull from them at our discretion
    let mut supply:HashMap<char, u16> = HashMap::new();
    let mut instructions_to_go = _input.trim().len();
    let mut answer:Vec<char> = Vec::with_capacity(instructions_to_go);
    let mut total_distance :u128 = 0;

    for x in landscape.clone() {
        supply.insert(x,0);
    }

    for x in _input.trim().chars() {
        *supply.entry(x).or_insert(0) += 1;
    }

    while instructions_to_go>0 {
        let next = max_distance_with_mod(&landscape,&supply,index);
        println!("{:?}", next);
        total_distance += next.1 as u128;
        index = next.2;
        answer.push(next.0);
        *supply.get_mut(&next.0).unwrap()-=1;
        instructions_to_go-=1;
    }

    println!("answer: {:?}", answer);
    println!("supply: {:?}", supply);
    Ok(total_distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "obbvb";
    const EXAMPLE2: &str = "roygbvroygbvroygbv";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "16");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE2).unwrap();
        assert_eq!(result.to_string(), "103");
    }
}
