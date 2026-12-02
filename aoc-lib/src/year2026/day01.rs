use std::cmp::Reverse;
use std::collections::HashMap;
use std::str::FromStr;
use crate::utils;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 1)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 1 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    //assert sane data
    let ids:Vec<u16> = _input.trim().lines().map(|x|->u16{u16::from_str(x).unwrap()}).collect();
    //assert max lines = u16 size
    let mut frequency_map: HashMap<u16, u16> = HashMap::new();
    for id in ids{
        *frequency_map.entry(id).or_insert(0) += 1;
    }

    //assert min 3 different ids
    let max1= *frequency_map.iter().max_by(|x, y| x.1.cmp(y.1)).unwrap().0;
    frequency_map.remove(&max1);
    let max2= *frequency_map.iter().max_by(|x, y| x.1.cmp(y.1)).unwrap().0;
    frequency_map.remove(&max2);
    let max3= *frequency_map.iter().max_by(|x, y| x.1.cmp(y.1)).unwrap().0;
    frequency_map.remove(&max3);

    println!("{}, {}, {}", max1, max2, max3);
    let top_3:u64 = max1 as u64 *max2 as u64 *max3 as u64;
    Ok(top_3)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    //assert sane data
    let ids:Vec<u16> = _input.trim().lines().map(|x|->u16{u16::from_str(x).unwrap()}).collect();
    //assert max lines = u16 size
    let mut frequency_map: HashMap<u16, u16> = HashMap::new();
    for id in ids{
        *frequency_map.entry(id).or_insert(0) += 1;
    }

    //assert min 3 different ids
    let max1= *frequency_map.iter().max_by(|x, y| y.1.cmp(x.1)).unwrap().0;
    frequency_map.remove(&max1);
    let max2= *frequency_map.iter().max_by(|x, y| y.1.cmp(x.1)).unwrap().0;
    frequency_map.remove(&max2);
    let max3= *frequency_map.iter().max_by(|x, y| y.1.cmp(x.1)).unwrap().0;
    frequency_map.remove(&max3);

    println!("{}, {}, {}", max1, max2, max3);
    let bottom_3:u64 = max1 as u64 *max2 as u64 *max3 as u64;
    Ok(bottom_3)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "186276");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "193050");
    }
}
