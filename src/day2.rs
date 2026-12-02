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

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("Invalid char")
        }
    }
}

impl Waypoint {
    fn index(&self) -> i32 {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 1,
            Waypoint::Yellow => 2,
            Waypoint::Green => 3,
            Waypoint::Blue => 4,
            Waypoint::Violet => 5
        }
    }

    fn distance_to(&self, other: &Waypoint) -> u32 {
        let mut distance = other.index() - self.index();

        if distance <= 0 {
            distance += 6;
        }

        distance as u32
    }
}

struct Program(Vec<Waypoint>);

impl Program {
    fn from_file(path: &str) -> Self {
        Self(BufReader::new(File::open(path).expect("File not found"))
            .bytes()
            .map(|byte| byte.expect("Error reading bytes") as char)
            .map(Waypoint::from)
            .collect())
    }

    fn optimize_for_max_total_distance(&mut self) {
        let mut position = Waypoint::Red;
        let mut options = self.0.clone();

        for i in 0..self.0.len() {
            options.sort_by(|a, b| {
                let distance_to_a = position.distance_to(a);
                let distance_to_b = position.distance_to(b);

                distance_to_b.cmp(&distance_to_a)
            });

            let next = options.swap_remove(0);
            println!("{:?}", next);

            position = next;
            self.0[i] = next;
        }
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

    fn reset(&mut self) {
        self.position = Waypoint::Red;
    }

    fn execute(&mut self, program: &Program) {
        for waypoint in &program.0 {
            self.move_to(&waypoint);
        }
    }

    fn move_to(&mut self, waypoint: &Waypoint) {
        let distance = self.position.distance_to(waypoint);

        self.position = *waypoint;
        self.total_distance += distance;

        //println!("Travelling from {:?} to {:?}, Distance: {}, Total Distance: {}", self.position, waypoint, distance, self.distance_travelled)
    }
}

pub fn calculate_distance() -> u32 {
    let mut robot = Robot::new();
    let program = Program::from_file("inputs/day2.txt");

    //robot.execute(&[Waypoint::Orange, Waypoint::Blue, Waypoint::Blue, Waypoint::Violet, Waypoint::Blue]);
    robot.execute(&program);

    robot.total_distance
}

pub fn calculate_max_possible_distance() -> u32 {
    let mut robot = Robot::new();
    //let mut program = Program(vec![Waypoint::Red, Waypoint::Yellow, Waypoint::Blue, Waypoint::Red, Waypoint::Yellow, Waypoint::Blue]);
    let mut program = Program::from_file("inputs/day2.txt");

    program.optimize_for_max_total_distance();

    //program.0.iter().for_each(|waypoint| println!("{:?}", waypoint));

    robot.execute(&program);

    robot.total_distance
}