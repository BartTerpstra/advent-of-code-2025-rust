use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::str::FromStr;
use crate::utils;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 6)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 6 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

type graph = HashMap<u32,HashSet<u32>>;

fn as_nodes<'a>(input: &str) -> graph{
    let lines = input.lines();
    let mut result: graph = HashMap::with_capacity(input.lines().count());

    for line in lines {
        //assert file format correct
        let mut part = line.split("-");
        let head = part.next().map(u32::from_str).unwrap().unwrap();
        let tail = part.next().unwrap();
        let connect_list: HashSet<u32> = tail.split(",").map(|x| ->u32{u32::from_str(x).unwrap()}).collect();

        for connected_to in &connect_list {
            if result.contains_key(connected_to){
                result.get_mut(connected_to).unwrap().insert(head);
            }else{
                let mut set = HashSet::new();
                set.insert(head);
                result.insert(*connected_to, set);
            }
        }

        if result.contains_key(&head) {
           let connected =  result.get_mut(&head).unwrap();
            for new_connection in connect_list {
                connected.insert(new_connection);
            }
        }else{
            result.insert(head, connect_list);
        }
        println!("{:?}", result)
    }

    result
}
fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    let graph = as_nodes(_input);

    println!("{:?}", graph);
    //convert to grid (opt 1):
    // complete
    // sort by count.
    // for 1, find all connections.
    // 2 shortest is edges.
    // start turning into a grid by doing a space filling walk between the two edges
    // starting from the corner.


    Ok(0)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    // TODO: Implement part 2
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "6");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "0");
    }
}
