use std::collections::HashSet;
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use itertools::Itertools;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
enum Color {
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            '?' => Color::Unknown,
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Invalid char")
        }
    }
}

impl From<Color> for char {
    fn from(value: Color) -> Self {
        match value {
            Color::Unknown => '?',
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v'
        }
    }
}

struct Barcode(Vec<Color>);

impl Barcode {
    fn calculate_best_instruction(&self) -> u32 {
        let unique_colors: HashSet<Color> = self.0
            .clone()
            .into_iter()
            .filter(|c| *c != Color::Unknown)
            .collect();

        if unique_colors.len() == 0 {
            return 1;
        }

        if unique_colors.len() == 1 {
            return 1;
        }

        for p in 1..=self.0.len() {
            let mut colors = vec![Color::Unknown; p];
            let mut rejected = false;

            for i in 0..self.0.len() {
                let current = self.0[i];

                if current == Color::Unknown {
                    continue;
                }

                let modulo = i % p;

                if colors[modulo] == Color::Unknown {
                    colors[modulo] = current;
                } else if colors[modulo] != current {
                    rejected = true;
                    break;
                }
            }

            if rejected {
                continue;
            }

            return p as u32;
        }

        panic!("Failed to find best instruction for {self}")
    }
}

impl FromStr for Barcode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.chars().map(|c| c.into()).collect()))
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let mut string = String::new();

        self.0.iter().for_each(|&color| {
            string.push(color.into());
        });

        write!(f, "{string}")
    }
}

pub fn calculate_fewest_instructions() -> u32 {
    parse_barcode().calculate_best_instruction()
}

fn parse_barcodes() -> impl Iterator<Item = Barcode> {
    crate::common::parse_file_by_lines("inputs/day4.txt")
        .map(|s| Barcode::from_str(&s).expect("Failed to parse barcode"))
}

fn parse_barcode() -> Barcode {
    let single = crate::common::parse_file_by_lines("inputs/day4.txt").fold(String::new(), |a, b| a + &b);
    Barcode::from_str(&single).expect("Failed to parse barcode")
}