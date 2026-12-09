use std::collections::HashMap;
use std::str::FromStr;
use crate::utils;
use anyhow::Result;

pub fn solve() -> Result<()> {
    let input = utils::load_input(2026, 7)?;

    let part1 = solve_part1(&input)?;
    let part2 = solve_part2(&input)?;

    println!("Day 7 / Year 2026");
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);

    Ok(())
}

type Coordinate = (i64,i64);
#[derive(Debug,Clone)]
enum DefinitionType {
    FROM,
    BETWEEN,
    AT
}

#[derive(Debug)]
struct Definition<'a> {
    identity: &'a str,
    dependants: Option<Vec<&'a str>>,
    coordinates: Option<Coordinate>,
    definition_type: DefinitionType
}

fn as_coordinate(str:&str) -> Coordinate{
    let coords: Vec<_> = str.split(",")
        .map(i64::from_str)
        .map(|x|->i64{x.unwrap()})
        .collect();
    (coords[0],coords[1])
}
fn as_definitions(input:&str)->HashMap<&str, Definition>{
    let mut results = HashMap::new();
    let lines = input.trim().lines();
    for line in lines {
        let words: Vec<_> = line.split(" ").collect();
        let identity = words[0];
        if words[2] == "between" {
            let definition_type=DefinitionType::BETWEEN;
            let dependants = vec![words[3],words[5]];
            let definition = Definition{identity, dependants:Some(dependants),coordinates:None,definition_type};
            results.insert(identity,definition);
        }else if words[3] == "from"{
            let definition_type=DefinitionType::FROM;
            let dependants = vec![words[4]];
            let coordinates= as_coordinate(words[2]);
            let definition = Definition{identity, dependants:Some(dependants),coordinates:Some(coordinates),definition_type:definition_type.clone()};
            results.insert(identity,definition);

            //and inverse
            let identity =words[4];
            let dependants = vec![identity];
            let coordinates= (-coordinates.0,-coordinates.1);
            let definition = Definition{identity, dependants:Some(dependants),coordinates:Some(coordinates),definition_type};
            results.insert(identity,definition);
        }else{
            let definition_type=DefinitionType::AT;
            let coordinates= as_coordinate(words[3]);
            let definition = Definition{identity, dependants:None,coordinates:Some(coordinates),definition_type};
            results.insert(identity,definition);
        }
    }

    results
}

fn solve_at(def:&Definition)->Coordinate {
    def.coordinates.unwrap()
}
fn solve_between(def:&Definition, definitions: &HashMap<&str, Definition>)->Coordinate {
    let dependants = def.dependants.clone().unwrap();
    let left = solve_for(definitions.get(dependants[0]).unwrap(), definitions);
    let right = solve_for(definitions.get(dependants[1]).unwrap(), definitions);

    ((left.0+right.0)/2, (left.1+right.1)/2)
}
fn solve_from(def:&Definition,definitions: &HashMap<&str, Definition>)->Coordinate {
    let dependant_id = def.dependants.clone().unwrap()[0];
    let forward = definitions.get(dependant_id);
    match forward {
        Some(def) => {
            let from = solve_for(def,definitions);
            let coords = def.coordinates.unwrap();

            (from.0+coords.0,from.1+coords.1)}
        None => {
            (0,0)
            //TODO reverse solve
        }
    }
}

fn solve_for(def:&Definition, definitions: &HashMap<&str, Definition>) ->Coordinate{
    println!("{:?}", def);
    match def.definition_type {
        DefinitionType::FROM => {solve_from(def,definitions)}
        DefinitionType::BETWEEN => {solve_between(def, definitions)}
        DefinitionType::AT => {solve_at(def)}
    }
}

fn solve_part1(_input: &str) -> Result<impl std::fmt::Display> {
    //formula solve, easy?
    // read all definitions
    // resolve()
    // resolve works out the dependants and resolves those, then does the operation
    // resolve returns the root coordinate
    // there can be no redundant definition loaded doing this.

    let definitions:HashMap<&str, Definition> = as_definitions(_input);

    let head = definitions.get("SHOVEL").unwrap();

    //assert no cyclical dependency
    let answer:Coordinate = solve_for(head, &definitions);

    let str = format!("{},{}",answer.0,answer.1);
    // ALT SOLUTION: index by str leading up to space.
    // read lines by index
    Ok(str)
}

fn solve_part2(_input: &str) -> Result<impl std::fmt::Display> {
    let definitions:HashMap<&str, Definition> = as_definitions(_input);

    let target = definitions.get("X").unwrap();
    //FKN is between FSWWJM and X
    //-> X is A,B from FKN, where A,B is distance between FSWWJM and FKN

    //TODO add reverse-solveable list.
    //(opt)when found, add entry to solvable list with "at"?

    //assert no cyclical dependency
    //assert no triangulation/assert always reverse solvable through atleast 1 path.
    let answer:Coordinate = solve_for(target, &definitions);

    //A between B and C -> C is A-B from A, B is A-C from A
    //A is KNOWN from B -> B is -KNOWN from A
    //the elegant version would now choose to conflate actual coordinates with to-be-evaluated coords.
    //do I want to do that?

    let str = format!("{},{}",answer.0,answer.1);
    Ok(str)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part1() {
        let result = solve_part1(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "10185,13797");
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(EXAMPLE).unwrap();
        assert_eq!(result.to_string(), "0");
    }
}
