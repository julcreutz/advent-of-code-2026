mod common;
mod day1;
mod day2;

fn main() {
    //day1()
    day2()
}

fn day1() {
    let result = day1::multiply_three_most_common_ids();
    println!("{result}");

    let result = day1::multiply_three_least_common_ids();
    println!("{result}");
}

fn day2() {
    let result = day2::calculate_distance();
    println!("{result}");

    let result = day2::calculate_max_possible_distance();
    println!("{result}");
}