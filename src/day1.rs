use anyhow::Result;
use std::{collections::HashMap, fs};

fn load_input() -> Result<Vec<u32>> {
    Ok(fs::read_to_string("input/day1.txt")?
        .split("\n")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()?)
}

pub fn main() -> Result<()> {
    let input = load_input()?;

    let mut frequencies = HashMap::new();
    for n in input {
        let entry = frequencies.entry(n).or_insert(0);
        *entry += 1;
    }

    let mut ids = frequencies.iter().collect::<Vec<_>>();
    ids.sort_by_key(|(_, v)| *v);

    let mut most_common_product = 1;
    for (k, _) in ids.iter().rev().take(3) {
        most_common_product *= *k;
    }

    dbg!(most_common_product);

    let mut least_common_product = 1;
    for (k, _) in ids.iter().take(3) {
        least_common_product *= *k;
    }

    dbg!(least_common_product);

    Ok(())
}
