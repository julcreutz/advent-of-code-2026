use std::fmt::Debug;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

pub fn parse_file_by_lines(path: &str) -> impl Iterator<Item = String> {
    BufReader::new(File::open(path).expect("File not found"))
        .lines()
        .map(|line| line.expect("Failed to read line"))
}