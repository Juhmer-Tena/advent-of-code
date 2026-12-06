use std::collections::{BTreeSet, HashSet};

#[derive(Debug)]
struct Operations {
    append_digits: HashSet<u32>,
    multiply_by: HashSet<u32>,
    divide_by: HashSet<u32>,
    octal_repr: bool,
    backspace: bool,
    replace_digits: HashSet<ReplaceDigitOperation>,
}


#[derive(Eq, PartialEq, Hash, Debug)]
struct ReplaceDigitOperation {
    old_digit: u32,
    new_digit: u32
}

impl ReplaceDigitOperation {
    fn replace_digits(&self, mut input: u32) -> u32 {
        if input == self.old_digit {
            return self.new_digit;
        }

        let mut result = Vec::new();
        while input > 0 {
            let last_digit = input % 10;
            if last_digit == self.old_digit {
                result.push(self.new_digit);
            } else {
                result.push(last_digit);
            }

            input /= 10;
        }

        result.iter().rev().fold(0, |acc, num| acc * 10 + num)
    }
}

pub fn solve(input: &str, limit_to_three: bool) -> u32 {
    let operations = parse_operations(input.trim());

    let mut iteration = 0;
    let mut numbers: Vec<u32> = vec![0];
    let mut unique_numbers: BTreeSet<u32> = BTreeSet::from([0]);

    println!("{operations:?}");

    while !(limit_to_three || numbers.is_empty()) || iteration < 3 {
        let mut next_numbers: HashSet<u32> = HashSet::new();
        for number in numbers {
            // Apply appends
            for appended_digit in &operations.append_digits {
                next_numbers.insert(number * 10 + appended_digit);
            }
        
            for operation in &operations.replace_digits {
                next_numbers.insert(operation.replace_digits(number));
            }
        
            if operations.backspace {
                next_numbers.insert(number / 10);
            }
        
            if operations.octal_repr {
                next_numbers.insert(octal_repr(number));
            }
        
            if number != 0 {
                operations.multiply_by.iter().for_each(|multiplicand| {
                    next_numbers.insert(multiplicand * number);
                });
                operations.divide_by.iter().for_each(|denominator| {
                    next_numbers.insert(number / denominator);
                });
            }
        }

        next_numbers.retain(|num| *num < 10000 && !unique_numbers.contains(num));
        unique_numbers.extend(next_numbers.iter());

        iteration += 1;
        numbers = next_numbers.into_iter().collect();
    }

    unique_numbers.iter().fold(0, |acc, num| acc + num)
}

// Ideally this would become a builder pattern
fn parse_operations(input: &str) -> Operations {
    let mut result = Operations {
        append_digits: HashSet::new(),
        multiply_by: HashSet::new(),
        divide_by: HashSet::new(),
        octal_repr: false,
        backspace: false,
        replace_digits: HashSet::new(),
    };

    let buttons = input.split(" ");
    // I'd like to do this with regex's but I don't want to use crates just yet
    // even if they're from the rust org
    for button in buttons {
        let button = button.replace("[", "");
        let button = button.replace("]", "");

        if button == "bksp" {
            result.backspace = true;
        } else if button == "oct" {
            result.octal_repr = true;
        } else if button.len() == 1 {
            result.append_digits.insert(extract_number_from_button(&button));
        } else if button.len() == 4{
            result.replace_digits.insert(ReplaceDigitOperation {
                old_digit: button.chars().nth(0).unwrap().to_digit(10).unwrap(),
                new_digit: button.chars().nth_back(0).unwrap().to_digit(10).unwrap(),
            });
        } else {
            let operator = button.chars().nth(0).unwrap();
            if operator == '*' {
                result.multiply_by.insert(extract_number_from_button(&button));
            } else if operator == '/' {
                result.divide_by.insert(extract_number_from_button(&button));
            } else {
                panic!("No matching button found");
            }
        }
    }

    result
}

fn extract_number_from_button(input: &str) -> u32 {
    input.chars().nth_back(0).unwrap().to_digit(10).unwrap()
}

fn octal_repr(mut input: u32) -> u32 {
    let mut result = Vec::new();
    while input > 0 {
        result.push(input % 8);
        input /= 8;
    }

    result.iter().rev().fold(0, |acc, num| acc * 10 + num)
}
