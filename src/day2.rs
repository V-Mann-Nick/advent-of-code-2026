use anyhow::Result;
use std::{collections::HashMap, fs};

fn load_input() -> Result<String> {
    Ok(fs::read_to_string("input/day2.txt")?.trim().to_owned())
}

const WAYPOINTS: &[u8] = b"roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";
const LEN: usize = WAYPOINTS.len();

pub fn main() -> Result<()> {
    let program = load_input()?;

    part_1(program.as_bytes());
    part_2(program.as_bytes());

    Ok(())
}

fn part_1(program: &[u8]) {
    let mut position = 0;
    let mut total_distance: u32 = 0;
    for instruction in program {
        let mut distance = 0;
        loop {
            position = (position + 1) % LEN;
            distance += 1;
            if WAYPOINTS[position] == *instruction {
                total_distance += distance;
                break;
            }
        }
    }

    dbg!(total_distance);
}

fn part_2(program: &[u8]) {
    let mut available_instructions = HashMap::new();
    for instruction in program {
        let count = available_instructions.entry(*instruction).or_insert(0);
        *count += 1;
    }

    let mut position = 0;
    let mut total_distance = 0;
    loop {
        let mut candidates = Vec::new();
        for (instruction, count) in available_instructions.iter() {
            if *count > 0 {
                candidates.push(*instruction);
            }
        }

        if candidates.is_empty() {
            break;
        }

        let mut best_distance = 0;
        let mut best_candidate = 0;
        for candidate in candidates {
            let mut distance = 0;
            let mut new_position = position;
            loop {
                new_position = (new_position + 1) % LEN;
                distance += 1;
                if WAYPOINTS[new_position] == candidate {
                    if distance > best_distance {
                        best_distance = distance;
                        best_candidate = candidate;
                    }
                    break;
                }
            }
        }

        position += best_distance;
        total_distance += best_distance;
        let count = available_instructions
            .get_mut(&best_candidate)
            .expect("to exist");
        *count -= 1;
    }

    dbg!(total_distance);
}
