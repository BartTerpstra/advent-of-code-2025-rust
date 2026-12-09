use crate::utils;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 9)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 9 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    // seems straight forward enough.
    // create grid, apply reduction rules intil nothing was changed.
    // chars for pretty:
    // ╚,╔,╚,╝,║,═
    // ╣, ╠,╦,╩,╬
    // data:
    // tile:
    // left, right, up, down of type: connection
    // connection:
    // unknown, closed, open
    // fn as_character MATCH

    // reduction rule: if either 2 open or 2 closed, set tile.

    //then when done, do the multiplication.
    Ok(0)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    // TODO: Implement part 2
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "...#..
......
F...F.
L..7..
......
...#..";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "290521");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "0");
    }
}
