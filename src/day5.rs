use anyhow::{Result, anyhow};
use std::{collections::HashSet, fmt::Display, fs};

fn main() -> Result<()> {
    let input = load_input()?;
    let buttons = dbg!(parse_input(&input)?);

    let mut seen_nums = HashSet::new();
    explore_part1(0, &mut seen_nums, 0, &buttons);
    let result: u64 = seen_nums.iter().sum();
    println!("Result Part 1: {result}");

    let mut seen_nums = HashSet::new();
    explore_part2(0, &mut seen_nums, &buttons);
    let result: u64 = seen_nums.iter().sum();
    println!("Result Part 2: {result}");

    Ok(())
}

fn explore_part1(
    current_num: u64,
    seen_nums: &mut HashSet<u64>,
    mut current_depth: u64,
    buttons: &[Button],
) {
    current_depth += 1;
    if current_depth > 3 {
        return;
    }

    for button in buttons {
        let next_num = button.press(current_num);
        // println!("[depth: {current_depth}] -- {current_num} -{button}-> {next_num}");
        seen_nums.insert(next_num);
        if next_num == current_num {
            continue;
        }
        explore_part1(next_num, seen_nums, current_depth, buttons);
    }
}

fn explore_part2(current_num: u64, seen_nums: &mut HashSet<u64>, buttons: &[Button]) {
    for button in buttons {
        let next_num = button.press(current_num);

        if has_more_than_4_digits(next_num) {
            continue;
        }

        let inserted = seen_nums.insert(next_num);

        // This is the crux: Exploring from an already explored number is a repition of work.
        // => SKIP EXPLORING IT AGAIN
        let already_seen = !inserted;
        if already_seen {
            continue;
        }

        explore_part2(next_num, seen_nums, buttons);
    }
}

fn parse_input(input: &str) -> Result<Vec<Button>> {
    input
        .split(" ")
        .map(|part| Button::parse(part).ok_or(anyhow!("Malformed input")))
        .collect()
}

fn load_input() -> Result<String> {
    Ok(fs::read_to_string("input/day5.txt")?.trim().to_owned())
}

fn has_more_than_4_digits(num: u64) -> bool {
    num >= 10_000
}

#[derive(Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: u64, to: u64 },
    Oct,
    Bksp,
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Append(digit) => write!(f, "[{digit}]"),
            Button::Multiply(factor) => write!(f, "[*{factor}]"),
            Button::Divide(divisor) => write!(f, "[/{divisor}]"),
            Button::Replace { from, to } => write!(f, "[{from}->{to}]"),
            Button::Oct => write!(f, "[oct]"),
            Button::Bksp => write!(f, "[bksp]"),
        }
    }
}

impl Button {
    fn press(&self, value: u64) -> u64 {
        match self {
            Button::Append(digit) => value * 10 + digit,
            Button::Multiply(factor) => value * factor,
            Button::Divide(divisor) => value / divisor,
            Button::Replace { from, to } => replace_digits(value, *from, *to),
            Button::Oct => convert_oct(value),
            Button::Bksp => value / 10,
        }
    }

    fn parse(input: &str) -> Option<Button> {
        let trimmed = input.strip_prefix("[").and_then(|i| i.strip_suffix("]"))?;

        if trimmed == "oct" {
            return Some(Button::Oct);
        }

        if trimmed == "bksp" {
            return Some(Button::Bksp);
        }

        if let Some(factor) = trimmed.strip_prefix("*") {
            let factor = factor.parse().ok()?;
            return Some(Button::Multiply(factor));
        }

        if let Some(divisor) = trimmed.strip_prefix("/") {
            let divisor = divisor.parse().ok()?;
            return Some(Button::Divide(divisor));
        }

        if trimmed.contains("->") {
            let mut it = trimmed.split("->");
            let from = it.next()?;
            let from = from.parse().ok()?;
            let to = it.next()?;
            let to = to.parse().ok()?;
            if from >= 10 || to >= 10 {
                return None;
            }
            return Some(Button::Replace { from, to });
        }

        trimmed.parse().ok().map(Button::Append)
    }
}

fn replace_digits(value: u64, from: u64, to: u64) -> u64 {
    let mut place_value = 1;
    let mut result = 0;

    loop {
        let shifted = value / place_value;
        if place_value != 1 && shifted == 0 {
            break;
        }

        let digit = shifted % 10;
        let new_digit = if digit == from { to } else { digit };
        result += new_digit * place_value;
        place_value *= 10;
    }

    result
}

#[test]
fn test_replace_digits() {
    assert_eq!(replace_digits(111, 1, 2), 222);
    assert_eq!(replace_digits(111, 2, 3), 111);
    assert_eq!(replace_digits(1212, 1, 3), 3232);
    assert_eq!(replace_digits(1010, 0, 3), 1313);
    assert_eq!((replace_digits(0, 0, 1)), 1);
    assert_eq!((replace_digits(0, 3, 1)), 0);
}

fn convert_oct(mut value: u64) -> u64 {
    if value == 0 {
        return 0;
    }

    // Find highest exponent
    let mut exponent = 0;
    loop {
        let place_value = 8u64.pow(exponent);
        if value / place_value == 0 {
            exponent -= 1;
            break;
        }
        exponent += 1;
    }

    let mut result = 0;
    loop {
        let place_value = 8u64.pow(exponent);
        let digit_oct = value / place_value;
        value %= place_value;
        result += digit_oct * 10u64.pow(exponent);
        if exponent == 0 {
            return result;
        }
        exponent -= 1;
    }
}

#[test]
fn test_convert_oct() {
    assert_eq!(convert_oct(20), 24);
    assert_eq!(convert_oct(65), 101);
    assert_eq!(convert_oct(513), 1001);
    assert_eq!(convert_oct(123), 173);
    assert_eq!(convert_oct(0), 0);
}
