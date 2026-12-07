use std::collections::{HashMap, HashSet};
use std::str::FromStr;
use glam::IVec2;

type Location = String;

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
struct Instruction(Location, Coordinate);

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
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
    find("SHOVEL".to_string())
}

pub fn find_x() -> IVec2 {
    find("X".to_string())
}

fn find(location: Location) -> IVec2 {
    let mut coordinates: HashMap<Location, IVec2> = HashMap::new();
    let mut instructions: Vec<Instruction> = parse_instructions().collect();
    let mut failed = false;

    while !coordinates.contains_key(&location) {
        let mut remove = HashSet::new();

        for instruction in instructions.clone() {
            if coordinates.contains_key(&instruction.0) {
                continue;
            }

            match instruction.1.clone() {
                Coordinate::Absolute(absolute) => {
                    coordinates.insert(instruction.0.clone(), absolute);
                    remove.insert(instruction);

                    //println!("{location}, {coordinate}");
                }
                Coordinate::Relative(relative, to) => {
                    if !coordinates.contains_key(&to) {
                        continue;
                    }

                    let result = coordinates[&to] + relative;
                    coordinates.insert(instruction.0.clone(), result);
                    remove.insert(instruction);

                    //println!("{location}, {result}");
                }
                Coordinate::Between(a, b) => {
                    if !coordinates.contains_key(&a) || !coordinates.contains_key(&b) {
                        continue;
                    }

                    let result = (coordinates[&a] + coordinates[&b]) / 2;
                    coordinates.insert(instruction.0.clone(), result);
                    remove.insert(instruction);

                    //println!("{location}, {result}");
                }
            }
        }

        if !remove.is_empty() {
            instructions.retain(|instruction| !remove.contains(instruction));
            continue;
        }

        failed = true;
        break;
    }

    if failed {
        println!("Known coordinates:");

        for (location, coordinates) in &coordinates {
            println!("{location}: {coordinates}");
        }

        println!();
        println!("Remaining instructions:");

        for instruction in &instructions {
            println!("{:?}", instruction);
        }

        println!();
        println!("Known coordinates in remaining instructions:");

        for instruction in &instructions {
            match instruction.1.clone() {
                Coordinate::Absolute(_) => panic!("Unreachable"),
                Coordinate::Relative(_, to) => {
                    if coordinates.contains_key(&to) {
                        println!("{to}: {}", coordinates[&to]);
                    }
                }
                Coordinate::Between(a, b) => {
                    if coordinates.contains_key(&a) {
                        println!("{a}: {}", coordinates[&a]);
                    }

                    if coordinates.contains_key(&b) {
                        println!("{b}: {}", coordinates[&b]);
                    }
                }
            }
        }

        panic!("Failed to find location");
    }

    coordinates[&location]
}

fn parse_instructions() -> impl Iterator<Item = Instruction> {
    crate::common::parse_file_by_lines("inputs/day7.txt")
        .map(|s| Instruction::from_str(&s).expect("Failed to parse instruction"))
}