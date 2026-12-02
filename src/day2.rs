use std::fs::File;
use std::io::{BufReader, Read};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl Waypoint {
    fn distance_to(&self, other: Waypoint) -> u32 {
        match self {
            Waypoint::Red => {
                match other {
                    Waypoint::Red => 6,
                    Waypoint::Orange => 1,
                    Waypoint::Yellow => 2,
                    Waypoint::Green => 3,
                    Waypoint::Blue => 4,
                    Waypoint::Violet => 5,
                }
            }
            Waypoint::Orange => {
                match other {
                    Waypoint::Red => 5,
                    Waypoint::Orange => 6,
                    Waypoint::Yellow => 1,
                    Waypoint::Green => 2,
                    Waypoint::Blue => 3,
                    Waypoint::Violet => 4,
                }
            }
            Waypoint::Yellow => {
                match other {
                    Waypoint::Red => 4,
                    Waypoint::Orange => 5,
                    Waypoint::Yellow => 6,
                    Waypoint::Green => 1,
                    Waypoint::Blue => 2,
                    Waypoint::Violet => 3,
                }
            }
            Waypoint::Green => {
                match other {
                    Waypoint::Red => 3,
                    Waypoint::Orange => 4,
                    Waypoint::Yellow => 5,
                    Waypoint::Green => 6,
                    Waypoint::Blue => 1,
                    Waypoint::Violet => 2,
                }
            }
            Waypoint::Blue => {
                match other {
                    Waypoint::Red => 2,
                    Waypoint::Orange => 3,
                    Waypoint::Yellow => 4,
                    Waypoint::Green => 5,
                    Waypoint::Blue => 6,
                    Waypoint::Violet => 1,
                }
            }
            Waypoint::Violet => {
                match other {
                    Waypoint::Red => 1,
                    Waypoint::Orange => 2,
                    Waypoint::Yellow => 3,
                    Waypoint::Green => 4,
                    Waypoint::Blue => 5,
                    Waypoint::Violet => 6,
                }
            }
        }
    }
}

struct Program(Vec<Waypoint>);

impl Program {
    fn optimize(&mut self) {
        let mut position = Waypoint::Red;
        let mut options = self.0.clone();
        let mut optimized = Vec::new();

        for _ in &self.0 {
            options.sort_by(|a, b| {
                let distance_a = position.distance_to(*a);
                let distance_b = position.distance_to(*b);

                distance_b.cmp(&distance_a)
            });

            let next = options.remove(0);

            optimized.push(next);

            position = next;
        }

        self.0 = optimized;
    }
}

struct Robot {
    position: Waypoint,
    total_distance: u32
}

impl Robot {
    fn new() -> Self {
        Self {
            position: Waypoint::Red,
            total_distance: 0
        }
    }

    fn execute(&mut self, program: &Program) {
        for waypoint in &program.0 {
            self.move_to(&waypoint);
        }
    }

    fn move_to(&mut self, waypoint: &Waypoint) {
        let distance = self.position.distance_to(*waypoint);

        self.position = *waypoint;
        self.total_distance += distance;

        //println!("Travelling from {:?} to {:?}, Distance: {}, Total Distance: {}", self.position, waypoint, distance, self.distance_travelled)
    }
}

pub fn calculate_distance() -> u32 {
    let mut robot = Robot::new();
    let program = Program(parse_waypoints().collect());

    //robot.execute(&[Waypoint::Orange, Waypoint::Blue, Waypoint::Blue, Waypoint::Violet, Waypoint::Blue]);
    robot.execute(&program);

    robot.total_distance
}

pub fn calculate_max_possible_distance() -> u32 {
    let mut robot = Robot::new();
    //let mut program = Program(vec![Waypoint::Red, Waypoint::Yellow, Waypoint::Blue, Waypoint::Red, Waypoint::Yellow, Waypoint::Blue]);
    let mut program = Program(parse_waypoints().collect());

    program.optimize();

    //program.0.iter().for_each(|waypoint| println!("{:?}", waypoint));

    robot.execute(&program);

    robot.total_distance
}

fn parse_waypoints() -> impl Iterator<Item = Waypoint> {
    BufReader::new(File::open("inputs/day2.txt").expect("File not found"))
        .bytes()
        .map(|byte| byte.expect("Error reading bytes") as char)
        .map(|char| match char {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("Invalid char")
        })
}