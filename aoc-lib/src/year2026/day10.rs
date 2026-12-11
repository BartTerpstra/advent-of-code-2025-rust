use crate::utils;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 10)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 10 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    // TODO: Implement part 1
    //split empty line
    //save chunk as lines.
    //on second line, get indexes on (here)#@.
    //split chunks on indexes as char arrays.
    //restore walls.

    //todo parallel processing
    //.map(solve)
    //fold(*)

    //assume there is only 1 path/brute force is fine (otherwise, dijkstra)
    //fn solve
    //accumulate answer in array
    //depth first search for S, using direction to disallow moving backwards?
    //if dead end, Do not add move, return MAX.
    //if s, do add move, return answer.len().

    //todo parallel recursion
    //for every other neighbour, branch with shallow copy of path.

    //return answer.len()

    Ok(0)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    // TODO: Implement part 2
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "48384");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "0");
    }
}
