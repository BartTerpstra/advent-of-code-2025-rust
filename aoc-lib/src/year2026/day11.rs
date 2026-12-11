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
    value:i64,
    is_conditional:bool,
    acc_greater_than:bool,
    gate:i64,
}

fn as_rules(input: &str) -> Vec<Rule> {
    let mut answer = Vec::with_capacity(input.len() / 24);
    let lines = input.trim().lines();
    for line in lines {
        //trim acc = , then split on space
        let words: Vec<&str> = line[6..].split(" ").collect();
        let subtract = words[1] == "-";

        let value = if subtract {
            i64::from_str(words[0]).unwrap()
        } else {
            i64::from_str(words[2]).unwrap()
        };

        let is_conditional = words.len() > 3;
        //OOOOOH, this is very nice.
        let (acc_greater_than, gate) = if is_conditional {
            (words[5] == ">", i64::from_str(words[6]).unwrap())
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

    //opt 1: just use i64 and evaluate eagerly and naively see what happen.
    //works
    let mut acc:i64  = PI_ITEM_NUMBER as i64;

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

fn apply_rule(is_subtract:bool, acc:i64, val:i64)->i64{
    if is_subtract {
        val - acc
    } else {
        acc - val
    }
}
fn solve_reverse(index:usize, rules: &mut Vec<Rule>, open_paths: Vec<i64>) ->HashSet<i64>{
    if rules.is_empty(){
        return open_paths.iter().map(|x|->i64{*x}).collect()
    }

    let rule = rules.pop().unwrap();
    let mut newpaths = Vec::with_capacity(open_paths.len() * 2);
    if !rule.is_conditional {
        let mut open_paths=open_paths;
        for index in 0..open_paths.len() {//todo check if this works as i think it does
            open_paths[index] = apply_rule(rule.subtract,open_paths[index],rule.value)
        }
        return solve_reverse(index+1,rules,open_paths)
     } else {
        for path in open_paths {
            //apply rule
            let answer = apply_rule(rule.subtract, path, rule.value);

            //if ambiguous whether rule was executed, calculate line only when legal
            //if unconditional, execute
            //x = (rule()) if y > 1336
            //if x is smaller, found=skip rule, union conditional apply x on y fulfilling condition
            if rule.acc_greater_than {
                if answer > rule.gate {
                    newpaths.push(answer);
                }

                //if acc does not meet the rule, we can also have gotten here by not executing the current rule, so branch
                //if not greater than when it should be greater OR not smaller when it should be smaller
                if (!(path > rule.gate)) {
                    newpaths.push(path);
                }
            } else {
                if answer < rule.gate {
                    newpaths.push(answer);
                }

                //if acc does not meet the rule, we can also have gotten here by not executing the current rule, so branch
                //if not greater than when it should be greater OR not smaller when it should be smaller
                if !(path < rule.gate) {
                    newpaths.push(path);
                }

                //todo clean up this logic
                //todo check for ranges of numbers or clusters instead, splitting clusters where needed.
            }
        }
    }
    if index % 10 == 0{
        //NOTE: make-unique is redundant, because every path is unique up till rule 100
        //let newpaths:HashSet<i64>= newpaths.iter().map(|x|->i64{*x}).collect();
        //let newpaths:Vec<i64>= newpaths.iter().map(|x|->i64{*x}).collect();
        println!("size:{}",newpaths.len());
        solve_reverse(index+1, rules, newpaths)
    }else{
        solve_reverse(index+1, rules, newpaths)
    }

}


fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    let target:i64  = PI_ITEM_NUMBER as i64;

    let mut rules = as_rules(_input);
    let open_paths = vec![target];
    let mut found = solve_reverse(0, &mut rules, open_paths);
    //let answer = solve_reverse_numeric(0,target,&rules);

    // let found:Vec<i64> = found.iter().map(|x|->i64{*x}).collect();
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
