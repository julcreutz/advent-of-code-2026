mod common;
mod day1;

fn main() {
    day1()
}

fn day1() {
    let result = day1::multiply_three_most_common_ids();
    println!("{result}");

    let result = day1::multiply_three_least_common_ids();
    println!("{result}");
}