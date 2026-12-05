use crate::common;
use itertools::Itertools;

pub fn multiply_three_most_common_ids() -> i32 {
    parse_ids()
        .counts()
        .into_iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .take(3)
        .map(|a| a.0)
        .product()
}

pub fn multiply_three_least_common_ids() -> i32 {
    parse_ids()
        .counts()
        .into_iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .rev()
        .take(3)
        .map(|a| a.0)
        .product()
}

fn parse_ids() -> impl Iterator<Item = i32> {
    common::parse_file_by_lines("inputs/day1.txt").map(|s| s.parse().expect("Failed to parse input"))
}