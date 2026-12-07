use std::collections::HashSet;
use std::vec;
use crate::utils;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 4)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 4 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    // constraint solving with character repetition, smells like there should be a very clever traditional compsci answer here.
    let barcodes: Vec<_> = _input.trim().lines().collect();

    //naive solution:
    //for every non-? character, create constraint "[A] must appear at index [B]"
    //if no constraints, answer is 1, ship it.
    //if 1 constraint, answer is 1, ship it.
    //floor is equal to character kinds (if you want to skip some)
    //for floor..MAX, check if length can be achieved.
    //every constraint can only be satisfied 1 way given the length, calculate what the constraint needs.
    //desired index % length = constraint index.
    //if all unique, satisfied, ship it
    //if not, continue.

    let mut answer = 0;
    for barcode in barcodes {
        let mut constraints: Vec<(char, usize)> = Vec::with_capacity(10);
        let mut characters = HashSet::new();
        let mut index = 0;
        for char in barcode.chars() {
            index+=1;
            if char == '?' {continue}
            constraints.push((char,index));
            characters.insert(char);
        }

        if constraints.len() < 2 {answer+=1; continue}
        for solution_length in characters.len()..=barcode.len(){
            let  mut candidate = vec!['?';solution_length];
            let mut can_be_satisfied = true;
            for x in &constraints {
                let desire = x.1 % solution_length;
                if (candidate[desire] == x.0) {continue}
                if candidate[desire] == '?' {
                    candidate[desire] = x.0;
                }else{
                    can_be_satisfied = false;
                    break;
                }
            }
            if can_be_satisfied{
                println!("{:?}", candidate);
                answer+=solution_length;
                break;
            }
        }
    }
    Ok(answer)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    // doing naive is just good fun

    let barcode = _input.trim().replace('\n', "");

    let mut answer = 0;
        let mut constraints: Vec<(char, usize)> = Vec::with_capacity(10);
        let mut characters = HashSet::new();
        let mut index = 0;
        for char in barcode.chars() {
            index+=1;
            if char == '?' {continue}
            constraints.push((char,index));
            characters.insert(char);
        }

        for solution_length in characters.len()..=barcode.len(){
            let  mut candidate = vec!['?';solution_length];
            let mut can_be_satisfied = true;
            for x in &constraints {
                let desire = x.1 % solution_length;
                if (candidate[desire] == x.0) {continue}
                if candidate[desire] == '?' {
                    candidate[desire] = x.0;
                }else{
                    can_be_satisfied = false;
                    break;
                }
            }
            if can_be_satisfied {
                println!("{:?}", candidate);
                answer += solution_length;
                break;
            }
    }
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "o??v???y";
    const EXAMPLE2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "5");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE2).unwrap();
        assert_eq!(result.to_string(), "16");
    }
}
