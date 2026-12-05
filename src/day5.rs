use std::collections::{HashSet, VecDeque};
use std::fmt::{Display, Formatter};
use std::str::FromStr;
use crate::common::decimal_to_octal;

#[derive(Copy, Clone, Debug)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Octal,
    Backspace
}

impl Button {
    fn press(&self, current: u32) -> u32 {
        let new = match *self {
            Button::Append(number) => {
                if number == 0 {
                    return number;
                }

                let mut string = current.to_string();
                string.push_str(&number.to_string());
                u32::from_str(&string).expect("Failed to parse u32")
            }
            Button::Multiply(number) => {
                current * number
            }
            Button::Divide(number) => {
                ((current as f32) / (number as f32)).floor() as u32
            }
            Button::Replace(a, b) => {
                let string = current.to_string();
                let replaced = string.replace(&a.to_string(), &b.to_string());

                u32::from_str(&replaced).expect("Failed to parse u32")
            }
            Button::Octal => {
                u32::from_str(&decimal_to_octal(current as u64)).expect("Failed to parse u32")
            }
            Button::Backspace => {
                if current <= 9 {
                    return 0;
                }

                let string = current.to_string();
                u32::from_str(&string[0..(string.len() - 1)]).expect("Failed to parse u32")
            }
        };

        // The display can at most display 4 digits
        if new >= 10_000 {
            return current;
        }

        new
    }
}

impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "bksp" {
            return Ok(Button::Backspace);
        }
        else if s == "oct" {
            return Ok(Button::Octal);
        }
        else if s.len() == 1 {
            return Ok(Button::Append(u32::from_str(&s).expect("Failed to parse u32")));
        }
        else if s.len() == 2 {
            let operator = s[0..1].to_string();
            let number = s[1..].to_string();

            if operator == "/" {
                return Ok(Button::Divide(u32::from_str(&number).expect("Failed to parse u32")));
            }
            else if operator == "*" {
                return Ok(Button::Multiply(u32::from_str(&number).expect("Failed to parse u32")));
            }

            return Ok(Button::Append(u32::from_str(&s).expect("Failed to parse u32")));
        }
        else if s.len() == 4 {
            let first = s[0..1].to_string();
            let second = s[3..4].to_string();

            return Ok(Button::Replace(u32::from_str(&first).expect("Failed to parse u32"), u32::from_str(&second).expect("Failed to parse u32")));
        }

        panic!("Failed to parse button");
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Append(number) => write!(f, "[{number}]"),
            Button::Multiply(number) => write!(f, "[*{number}]"),
            Button::Divide(number) => write!(f, "[/{number}]"),
            Button::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Button::Octal => write!(f, "[oct]"),
            Button::Backspace => write!(f, "[bksp]"),
        }
    }
}

pub fn calculate_sum_of_all_possible_inputs_for_at_most_three_presses() -> u32 {
    let buttons = parse_buttons();
    let mut sequences = Vec::new();

    for presses in 1..=5 {
        if presses == 1 {
            for i in 0..buttons.len() {
                let mut sequence = Vec::new();
                sequence.push(buttons[i]);
                sequences.push(sequence);
            }
        }
        else if presses == 2 {
            for i in 0..buttons.len() {
                for j in 0..buttons.len() {
                    let mut sequence = Vec::new();
                    sequence.push(buttons[i]);
                    sequence.push(buttons[j]);
                    sequences.push(sequence);
                }
            }
        }
        else if presses == 3 {
            for i in 0..buttons.len() {
                for j in 0..buttons.len() {
                    for k in 0..buttons.len() {
                        let mut sequence = Vec::new();
                        sequence.push(buttons[i]);
                        sequence.push(buttons[j]);
                        sequence.push(buttons[k]);
                        sequences.push(sequence);
                    }
                }
            }
        }
    }

    let mut numbers = HashSet::new();

    for sequence in &sequences {
        let mut number = 0;

        sequence.iter().for_each(|button| {
            number = button.press(number);
        });

        if number == 0 {
            continue;
        }

        numbers.insert(number);

        print!("{number}: ");

        for button in sequence {
            print!("{}", button);
        }

        println!();
    }

    numbers.into_iter().sum()
}

pub fn calculate_sum_of_all_reachable_numbers() -> u32 {
    let buttons = parse_buttons();
    let mut queue = VecDeque::new();
    let mut numbers = HashSet::new();

    queue.push_back(0);

    while let Some(current) = queue.pop_front() {
        for button in &buttons {
            let new = button.press(current);

            if new == current {
                continue;
            }

            if numbers.contains(&new) {
                continue;
            }

            numbers.insert(new);
            queue.push_back(new);
        }
    }

    numbers.into_iter().sum()
}

fn parse_buttons() -> Vec<Button> {
    let mut buttons = Vec::new();
    let string = crate::common::parse_file("inputs/day5.txt");

    for segment in string.split(' ') {
        let slice = &segment[1..(segment.len() - 1)];
        buttons.push(Button::from_str(slice).expect("Failed to parse button"));
    }

    buttons
}