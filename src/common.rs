use std::fmt::Debug;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

pub fn parse_lines<T: FromStr>(path: &str) -> Vec<T> where <T as FromStr>::Err: Debug {
    let mut values: Vec<T> = Vec::new();

    let file = File::open(path)
        .expect("File not found");

    let buf = BufReader::new(file);

    for line in buf.lines() {
        let value = line
            .expect("Failed to read line")
            .parse()
            .expect("Not a valid integer");

        values.push(value);
    }

    values
}