use std::fmt::Debug;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::str::FromStr;

pub fn parse_file_by_lines(path: &str) -> impl Iterator<Item = String> {
    BufReader::new(File::open(path).expect("File not found"))
        .lines()
        .map(|line| line.expect("Failed to read line"))
}

pub fn parse_file(path: &str) -> String {
    parse_file_by_lines(path).fold(String::new(), |a, b| a + &b)
}

pub fn decimal_to_octal(decimal: u64) -> String {
    if decimal == 0 {
        return "0".to_string();
    }

    let mut num = decimal;
    let mut octal = String::new();

    while num > 0 {
        let remainder = num % 8;
        octal.push_str(&remainder.to_string());
        num /= 8;
    }

    octal.chars().rev().collect()
}