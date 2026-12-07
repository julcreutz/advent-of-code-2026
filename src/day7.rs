use std::collections::HashMap;
use std::str::FromStr;
use glam::IVec2;

type Location = String;

#[derive(Clone, Debug)]
struct Instruction(Location, Coordinate);

#[derive(Clone, Debug)]
enum Coordinate {
    Absolute(IVec2),
    Relative(IVec2, Location),
    Between(Location, Location)
}

impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lines: Vec<&str> = s.split(' ').collect();

        let location = lines[0].to_string() as Location;

        if lines[2] == "between" {
            return Ok(Instruction(location, Coordinate::Between(lines[3].to_string(), lines[5].to_string())));
        }

        if lines[2] == "at" {
            let coordinates: Vec<&str> = lines[3].split(',').collect();
            return Ok(Instruction(location, Coordinate::Absolute(IVec2::new(coordinates[0].parse().unwrap(), coordinates[1].parse().unwrap()))));
        }

        let coordinates: Vec<&str> = lines[2].split(',').collect();
        Ok(Instruction(location, Coordinate::Relative(IVec2::new(coordinates[0].parse().unwrap(), coordinates[1].parse().unwrap()), lines[4].to_string())))
    }
}

pub fn find_shovel() -> IVec2 {
    let mut coordinates: HashMap<Location, IVec2> = HashMap::new();

    let instructions: Vec<Instruction> = parse_instructions()
        .filter(|instruction| {
            match instruction.1 {
                Coordinate::Absolute(absolute) => {
                    coordinates.insert(instruction.0.clone(), absolute);
                    false
                }
                Coordinate::Relative(_, _) => true,
                Coordinate::Between(_, _) => true
            }
        })
        .collect();

    /*for instruction in &instructions {
        println!("{:?}", instruction);
    }*/

    while !coordinates.contains_key("SHOVEL") {
        let mut updated = false;

        for instruction in &instructions {
            if coordinates.contains_key(&instruction.0) {
                continue;
            }

            match instruction.1.clone() {
                Coordinate::Absolute(absolute) => {
                    coordinates.insert(instruction.0.clone(), absolute);
                    updated = true;

                    //println!("{location}, {coordinate}");
                }
                Coordinate::Relative(relative, to) => {
                    if !coordinates.contains_key(&to) {
                        continue;
                    }

                    let result = coordinates[&to] + relative;
                    coordinates.insert(instruction.0.clone(), result);
                    updated = true;

                    //println!("{location}, {result}");
                }
                Coordinate::Between(a, b) => {
                    if !coordinates.contains_key(&a) || !coordinates.contains_key(&b) {
                        continue;
                    }

                    let result = (coordinates[&a] + coordinates[&b]) / 2;
                    coordinates.insert(instruction.0.clone(), result);
                    updated = true;

                    //println!("{location}, {result}");
                }
            }
        }

        if updated {
            continue;
        }

        for (location, coordinates) in coordinates {
            println!("{location}: {coordinates}");
        }

        panic!("Failed to find X");
    }

    coordinates["SHOVEL"]
}

fn parse_instructions() -> impl Iterator<Item = Instruction> {
    crate::common::parse_file_by_lines("inputs/day7.txt")
        .map(|s| Instruction::from_str(&s).expect("Failed to parse instruction"))
}