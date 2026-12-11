use std::arch::x86_64::_mm256_mask_expandloadu_epi16;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::str::FromStr;
use crate::utils;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 11)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 11 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

const PI_ITEM_NUMBER: u16 = 2026;

#[derive(Debug)]
struct Rule{
    subtract:bool,
    value:i128,
    is_conditional:bool,
    acc_greater_than:bool,
    gate:i128,
}

fn as_rules(input: &str) -> Vec<Rule> {
    let mut answer = Vec::with_capacity(input.len() / 24);
    let lines = input.trim().lines();
    for line in lines {
        //trim acc = , then split on space
        let words: Vec<&str> = line[6..].split(" ").collect();
        let subtract = words[1] == "-";

        let value = if subtract {
            i128::from_str(words[0]).unwrap()
        } else {
            i128::from_str(words[2]).unwrap()
        };

        let is_conditional = words.len() > 3;
        //OOOOOH, this is very nice.
        let (acc_greater_than, gate) = if is_conditional {
            (words[5] == ">", i128::from_str(words[6]).unwrap())
        } else {
            (false, 0)
        };

        answer.push(Rule {
            subtract,
            value,
            is_conditional,
            acc_greater_than,
            gate,
        })
    }

    answer
}

fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    //remember your rewrite rules kids.
    //acc + x, x + acc
    //-(acc-y), y-acc

    //opt 1: just use i128 and evaluate eagerly and naively see what happen.
    //works
    let mut acc:i128  = PI_ITEM_NUMBER as i128;

    let rules = as_rules(_input);
    for rule in rules {
        if rule.is_conditional{
            if rule.acc_greater_than{
                if !(acc > rule.gate){
                    continue;
                }
            }else{
                if !(acc < rule.gate){
                    continue;
                }
            }
        }

        if rule.subtract{
            acc = rule.value - acc;
        }else{
            acc+=rule.value;
        }
    }
    //opt 2: keep the digits loose and cancel out and lazy evaluate.


    Ok(acc)
}

fn solve_reverse(index:usize, rules: &mut Vec<Rule>, open_paths:Vec<i128>) ->HashSet<i128>{
    if rules.is_empty(){
        return open_paths.iter().map(|x|->i128{*x}).collect()
    }
    //run in reverse:
    //if simple, just do inverse operation.
    //if conditional, branch

    //acc = 3666 - acc
    //x = 3666 - y
    //0 = 3666 - y - x
    //y = 3666 - x

    // acc = acc + -49
    // x = y + c
    // 0 = y + c - x
    // -y = c - x
    // y = -(c - x)
    //assert rule -(acc-y) == y-acc
    // y = x - c

    //acc = 2673 - acc if acc > 1336
    //x = (rule()) if y > 1336
    //if x is smaller, x (because nothing changed) && apply rule, if the outcome is greater, continue, else return
    //if x is greater, apply rule, if the outcome is greater, continue, else return

    //acc = (rule) if y < 1589
    //if x is greater, x (because nothing changed) && apply rule, if the outcome is smaller, continue, else return
    //if x is smaller, apply rule, if the outcome is smaller, continue, else return

    let rule = rules.pop().unwrap();
    let mut newpaths = Vec::with_capacity(open_paths.len()+10);

    for path in &open_paths {
        //apply rule
        let y = if rule.subtract {
            rule.value - path
        } else {
            path - rule.value
        };

        //if ambiguous whether rule was executed, calculate line only when legal
        //if unconditional, execute
        if rule.is_conditional {
            //x = (rule()) if y > 1336
            //if x is smaller, found=skip rule, union conditional apply x on y fulfilling condition
            if rule.acc_greater_than{
                if y > rule.gate{
                    newpaths.push(y);
                }

                //if acc does not meet the rule, we can also have gotten here by not executing the current rule, so branch
                //if not greater than when it should be greater OR not smaller when it should be smaller
                if (!(path > &rule.gate) ) {
                    newpaths.push(*path);
                }
            }else{
                if y < rule.gate{
                    newpaths.push(y);
                }

                //if acc does not meet the rule, we can also have gotten here by not executing the current rule, so branch
                //if not greater than when it should be greater OR not smaller when it should be smaller
                if !(path < &rule.gate) {
                    newpaths.push(*path);
                }
            }

        } else {
            newpaths.push(y);
        };

        //todo clean up this logic
        //todo check for ranges of numbers or clusters instead, splitting clusters where needed.
    }
    if index % 10 == 0{
        // let newpaths:Vec<i128>= newpaths.iter().map(|x|->i128{*x}).collect();
        println!("size:{}",newpaths.len());
        solve_reverse(index+1,rules,newpaths)
    }else{
        solve_reverse(index+1,rules,newpaths)
    }
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    let target:i128  = PI_ITEM_NUMBER as i128;

    let mut rules = as_rules(_input);
    let open_paths = vec![target];
    let mut found = solve_reverse(0, &mut rules, open_paths);
    //let answer = solve_reverse_numeric(0,target,&rules);

    // let found:Vec<i128> = found.iter().map(|x|->i128{*x}).collect();
    // let answer = found.iter().fold(String::new(), |mut x, y| ->String{x
    //     .push_str(&*y.to_string());
    // x.push_str(", ");
    //     x});
    //
    // println!("{}", answer);

    Ok(found.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "3545");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "40");
    }
}
