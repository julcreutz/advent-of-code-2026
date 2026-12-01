mod day1;
mod common;

fn main() {
    let result = day1::multiply_three_most_common_ids();
    println!("{result}");

    let result = day1::multiply_three_least_common_ids();
    println!("{result}");
}