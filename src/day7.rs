use std::collections::HashMap;
use std::str::FromStr;
use glam::IVec2;

type Location = String;

#[derive(Debug)]
enum Instruction {
    Absolute(Location, IVec2),
    Relative(Location, IVec2, Location),
    Between(Location, Location, Location)
}

impl FromStr for Instruction {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let lines: Vec<&str> = s.split(' ').collect();

        let location = lines[0].to_string() as Location;

        if lines[2] == "between" {
            return Ok(Instruction::Between(location, lines[3].to_string(), lines[5].to_string()));
        }

        if lines[2] == "at" {
            let coordinates: Vec<&str> = lines[3].split(',').collect();
            return Ok(Instruction::Absolute(location, IVec2::new(coordinates[0].parse().unwrap(), coordinates[1].parse().unwrap())));
        }

        let coordinates: Vec<&str> = lines[2].split(',').collect();
        Ok(Instruction::Relative(location, IVec2::new(coordinates[0].parse().unwrap(), coordinates[1].parse().unwrap()), lines[4].to_string()))
    }
}

pub fn find_shovel() -> IVec2 {
    let mut coordinates: HashMap<Location, IVec2> = HashMap::new();

    let instructions: Vec<Instruction> = parse_instructions()
        .filter(|instruction| {
            match instruction {
                Instruction::Absolute(location, absolute) => {
                    coordinates.insert(location.clone(), *absolute);
                    false
                }
                Instruction::Relative(_, _, _) => true,
                Instruction::Between(_, _, _) => true
            }
        })
        .collect();

    /*for instruction in &instructions {
        println!("{:?}", instruction);
    }*/

    while !coordinates.contains_key("SHOVEL") {
        let mut found = false;

        for instruction in &instructions {
            match instruction {
                Instruction::Absolute(location, coordinate) => {
                    if !coordinates.contains_key(location) {
                        coordinates.insert(location.clone(), *coordinate);
                        found = true;

                        //println!("{location}, {coordinate}");
                    }
                }
                Instruction::Relative(location, coordinate, from) => {
                    if !coordinates.contains_key(location) && coordinates.contains_key(from) {
                        let result = coordinates[from] + coordinate;
                        coordinates.insert(location.clone(), result);
                        found = true;

                        //println!("{location}, {result}");
                    }
                }
                Instruction::Between(location, between, and) => {
                    if !coordinates.contains_key(location) && coordinates.contains_key(between) && coordinates.contains_key(and) {
                        let result = (coordinates[between] + coordinates[and]) / 2;
                        coordinates.insert(location.clone(), result);
                        found = true;

                        //println!("{location}, {result}");
                    }
                }
            }
        }

        if !found {
            for (location, coordinates) in coordinates {
                println!("{location}: {coordinates}");
            }

            panic!("Failed to find X");
        }
    }

    coordinates["SHOVEL"]
}

fn parse_instructions() -> impl Iterator<Item = Instruction> {
    crate::common::parse_file_by_lines("inputs/day7.txt")
        .map(|s| Instruction::from_str(&s).expect("Failed to parse instruction"))
}