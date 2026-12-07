use crate::utils;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 3)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 3 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

type Forest = Vec<Vec<bool>>; //[y][x]
fn naive_square_count(forest: &Forest)->u64{
    //assert standard graphics conventions.
    //top left is 0,0. up is north. y is vertical, x is horizontal.

    //naive solution:
    //for every pixel
        //shoot horizontal ray
        //for every pixel, shoot vertical ray.
            //for every pixel, shoot horizontal ray
                //for every pixel, check if it hits origin.
                    //if hit, +1.

    let height = forest.len();
    let width = forest[0].len(); //assert every line in forest is equal length

    let mut count = 0;
    //for every tree
    for y in 0..height{
        for x in 0..width{
            if !forest[y][x] {continue} //if not a tree, skip
            //for every tree in own row east.
            for x2 in (x+1)..width{
                if !forest[y][x2] {continue}
                let length = x2-x;
                //for every tree below a tree that was east
                let y2=y+length;
                if (y2 >= height) {continue};
                if !forest[y2][x2] {continue}
                //given that the 3 different checks did not skip and this succeeds, we found a square
                if forest[y2][x]{
                    count+=1;
                    //println!("{},{},{},{}",y,x,y2,x2);
                }
            }
        }
    }
    count
}

fn naive_tilt_square_count(forest: &Forest)->u64{
    //assert standard graphics conventions.
    //top left is 0,0. up is north. y is vertical, x is horizontal.

    //Attempt #1:
    //redo the naive attempt, but instead of length constraint, use "move" constraint, not unlike a horse move.
    //SW constraint that prevented duplicate in previous problem is transfered in SE with responsibility for angles from the horizon west to the vertical line south, exclusive.
    //exclusivity means: if on the same line exactly, we must be the top pixel.

    let height = forest.len();
    let width = forest[0].len(); //assert every line in forest is equal length

    let mut count = 0;
    //for every tree
    for y in 0..height{
        for x in 0..width{
            if !forest[y][x] {continue} //if not a tree, skip
            //for every tree in a SE quadrant below it, excluding own column (if own column, we can only be complete by a tree behind us)
            for y2 in y..height {
                for x2 in x+1..width {
                    if !forest[y2][x2] { continue }
                    let movement = (y2 - y, x2 - x); //distance traveled y and x

                    if  movement.0 > x{continue;}//out of bounds
                    let west = (y + movement.1, x - movement.0);
                    if west.0 >=height {continue}

                    //the movement from west to south is parallel to north to east.
                    let lowest = (west.0 + movement.0, west.1 + movement.1);
                    if lowest.0 >= height || lowest.1 >= width {continue}//out of bounds

                    if forest[west.0][west.1] && forest[lowest.0][lowest.1] {
                        count += 1;
                        //println!("{},{}-({},{}),({},{}),({},{}),({},{})", movement.0,movement.1, y,x, y2, x2,west.0,west.1,lowest.0,lowest.1);
                    }
                }
            }
        }
    }
    count
}


fn as_forest(input: &str) -> Forest{
    let lines: Vec<_> = input.trim().lines().collect();
    let mut result: Forest = vec![vec![false;lines[0].len()];lines.len()];

    for y in 0..lines.len() {
        let mut line = lines[y].chars();
        for x in 0..lines[y].len(){
            result[y][x] = if line.next().unwrap() == '#' { true }else{ false };
        }
    }

    result
}

fn forest_pretty_print(forest:&Forest) {
    for x in forest {
        for y in x{
            if *y{
                print!("@")
            }else{
                print!(".")
            }
        }
        print!("\n");
    }
}

fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    let forest = as_forest(_input);
    let answer = naive_square_count(&forest);

    //graph theory:
    //for every column, turn pixels into connections with length and orientation.
    //for every row, turn pixels into connections with length and orientation.
    //for every node, check constraint for South-east for any matching length connections starting in top left.
        //if matching, check one of the two if the complementary direction on that node has the same length connection.
            //if true, +1

    Ok(answer)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    let forest = as_forest(_input);
    forest_pretty_print(&forest);
    let answer = naive_tilt_square_count(&forest);

    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: &str = "#####
#####
#####
#####
#####";

    const ONLY_ONE: &str ="#.###
.##.#
##.##
.#.#.
.##.#";

    const FULL_TILT: &str = "#######
#######
#######
#######
#######
#######
#######";

    const ONLY_FIVE: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
//2,1,3,3

    #[test]
    fn test_part1() {
        let result = solve_part1(FULL).unwrap();
        assert_eq!(result.to_string(), "30");
    }
    #[test]
    fn test_part1_1() {
        let result = solve_part1(ONLY_ONE).unwrap();
        assert_eq!(result.to_string(), "1");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(FULL_TILT).unwrap();
        assert_eq!(result.to_string(), "196");
    }
    #[test]
    fn test_part2_2() {
        let result = solve_part2(ONLY_FIVE).unwrap();
        assert_eq!(result.to_string(), "5");
    }
}
