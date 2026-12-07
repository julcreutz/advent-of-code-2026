use std::collections::HashMap;
use num_rational::Ratio;
use num_traits::Zero;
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

type Frac = Ratio<i128>;

type Row = (HashMap<Location, Frac>, Frac);

fn find(location: Location) -> IVec2 {
    let mut axes: [Vec<Row>; 2] = [Vec::new(), Vec::new()];

    for Instruction(target, coordinate) in parse_instructions() {
        for (axis, rows) in axes.iter_mut().enumerate() {
            let mut row = HashMap::new();

            let constant = match &coordinate {
                Coordinate::Absolute(v) => {
                    row.insert(target.clone(), Frac::from_integer(1));
                    v[axis]
                }
                Coordinate::Relative(v, from) => {
                    row.insert(target.clone(), Frac::from_integer(1));
                    let e = row.entry(from.clone()).or_insert(Frac::from_integer(0));
                    *e = *e - Frac::from_integer(1);
                    v[axis]
                }
                Coordinate::Between(b, c) => {
                    row.insert(target.clone(), Frac::from_integer(2));
                    for n in [b, c] {
                        let e = row.entry(n.clone()).or_insert(Frac::from_integer(0));
                        *e = *e - Frac::from_integer(1);
                    }
                    0
                }
            };

            rows.push((row, Frac::from_integer(constant as i128)));
        }
    }

    let [x, y] = axes.map(|rows| solve(rows, &location));
    IVec2::new(x, y)
}

fn solve(rows: Vec<Row>, location: &Location) -> i32 {
    let mut pivots: HashMap<Location, Row> = HashMap::new();

    for (mut row, mut constant) in rows {
        for (pivot, (pivot_row, pivot_constant)) in &pivots {
            if let Some(&factor) = row.get(pivot) {
                for (k, &v) in pivot_row {
                    let e = row.entry(k.clone()).or_insert(Frac::from_integer(0));
                    *e = *e - factor * v;
                }
                constant = constant - factor * *pivot_constant;
            }
        }
        row.retain(|_, v| !v.is_zero());

        let Some(pivot) = row.keys().next().cloned() else {
            assert!(constant.is_zero(), "Inconsistent instructions");
            continue;
        };

        let factor = row[&pivot];
        for v in row.values_mut() {
            *v = *v / factor;
        }
        constant = constant / factor;

        for (other_row, other_constant) in pivots.values_mut() {
            if let Some(&g) = other_row.get(&pivot) {
                for (k, &v) in &row {
                    let e = other_row.entry(k.clone()).or_insert(Frac::from_integer(0));
                    *e = *e - g * v;
                }
                *other_constant = *other_constant - g * constant;
                other_row.retain(|_, v| !v.is_zero());
            }
        }

        pivots.insert(pivot, (row, constant));
    }

    let (row, constant) = pivots.get(location).expect("Location is not determined");
    assert!(row.len() == 1, "{location} is not determined");
    assert_eq!(*constant.denom(), 1, "{location} is not on integer coordinates");
    *constant.numer() as i32
}

fn parse_instructions() -> impl Iterator<Item = Instruction> {
    crate::common::parse_file_by_lines("inputs/day7.txt")
        .map(|s| Instruction::from_str(&s).expect("Failed to parse instruction"))
}