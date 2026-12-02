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

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    // TODO: Implement part 2
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "obbvb";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "16");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "0");
    }
}
