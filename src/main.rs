mod common;
mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;

fn main() {
    //day1()
    //day2()
    //day3()
    //day4()
    //day5()
    //day6()
    day7()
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

fn day3() {
    let result = day3::count_squares();
    println!("{result}");
}

fn day4() {
    let result = day4::calculate_fewest_instructions();
    println!("{result}");
}

fn day5() {
    let result = day5::calculate_sum_of_all_possible_inputs_for_at_most_three_presses();
    println!("{result}");

    let result = day5::calculate_sum_of_all_reachable_numbers();
    println!("{result}");
}

fn day6() {
    let result = day6::find_middle();
    println!("{result}");

    let result = day6::find_coordinates_of_2026();
    println!("{result}");
}

fn day7() {
    //let result = day7::find_shovel();
    //println!("{result}");

    let result = day7::find_x();
    println!("{result}");
}