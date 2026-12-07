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

    //naive solution:
    //for every non-? character, create constraint "[A] must appear at index [B]"
    //if no constraints, answer is 1, ship it.
    //if 1 constraint, answer is 1, ship it.
    //floor is equal to character kinds
    //for floor..MAX, check if length can be achieved.
    //every constraint can only be satisfied 1 way given the length, calculate what the constraint needs.
    //desired index % length = constraint index.
    //if all unique, satisfied, ship it
    //if not, continue.

    // TODO: Implement part 1
    Ok(0)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    // TODO: Implement part 2
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "0");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "0");
    }
}
