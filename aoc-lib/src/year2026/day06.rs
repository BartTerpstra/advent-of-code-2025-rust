use std::collections::HashSet;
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

#[derive(Debug)]
struct Node {
    id: u32,
    connected:Vec<u32>
}
impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
impl Eq for Node{
}

impl Hash for Node{
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

const BLANK: Vec<u32> = Vec::new();
fn as_nodes<'a>(input: &str) -> HashSet<Node> {
    let lines = input.lines();
    let mut result: HashSet<Node> = HashSet::with_capacity(input.lines().count());

    for line in lines {
        //assert file format correct
        let mut part = line.split("-");
        let head = part.next().map(u32::from_str).unwrap().unwrap();
        let tail = part.next().unwrap();
        let connect_list: Vec<_> = tail.split(",").map(|x|->u32{u32::from_str(x).unwrap()}).collect();

        for connection in connect_list.clone() {
            let stub = Node{id:connection, connected:BLANK};
            //insert stubs
            let was_inserted = result.insert(stub);
            //println!("i should vary: {}, head:{}",was_inserted,head)
        }

        //insert or complete node
        let mut new_node = Node {id: head, connected:BLANK};
        if result.contains(&new_node){
            let mut existing = result.take(&new_node).unwrap();
            existing.connected = connect_list;
            result.insert(existing);
        }else {
            new_node.connected = connect_list;
            result.insert(new_node);
        }
    }

    result
}
fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    let nodes = as_nodes(_input);
    println!("{:?}", nodes.iter().collect::<Vec<_>>());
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
