use itertools::Itertools;
use crate::common;

pub fn multiply_three_most_common_ids() -> i32 {
    let ids: Vec<i32> = parse_ids()
        .iter()
        .counts()
        .into_iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .take(3)
        .map(|a| *a.0)
        .collect();

    let mut result = 1;
    ids.iter().for_each(|id| result *= id);

    result
}

pub fn multiply_three_least_common_ids() -> i32 {
    let ids: Vec<i32> = parse_ids()
        .iter()
        .counts()
        .into_iter()
        .sorted_by(|a, b| b.1.cmp(&a.1))
        .rev()
        .take(3)
        .map(|a| *a.0)
        .collect();

    let mut result = 1;
    ids.iter().for_each(|id| result *= id);

    result
}

fn parse_ids() -> Vec<i32> {
    common::parse_lines::<i32>("inputs/day1.txt")
}