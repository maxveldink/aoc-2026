use std::collections::HashMap;

use aoc_2026::{input_path, read_input};

const DAY: u8 = 1;

fn main() {
    let input = match read_input(DAY) {
        Ok(Some(contents)) => contents,
        Ok(None) => {
            println!(
                "No input yet. Paste your Day {DAY} puzzle input into {} and re-run.",
                input_path(DAY).display()
            );
            return;
        }
        Err(err) => {
            eprintln!("Failed to read {}: {err}", input_path(DAY).display());
            std::process::exit(1);
        }
    };

    match part1(&input) {
        Some(answer) => println!("Day {DAY}, Part 1: {answer}"),
        None => println!("Day {DAY}, Part 1: (not implemented yet)"),
    }

    match part2(&input) {
        Some(answer) => println!("Day {DAY}, Part 2: {answer}"),
        None => println!("Day {DAY}, Part 2: (not implemented yet)"),
    }
}

pub fn part1(input: &str) -> Option<u64> {
    let mut counts = HashMap::new();

    input
        .lines()
        .for_each(|line| *counts.entry(line).or_insert(0) += 1);

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_by_key(|a| std::cmp::Reverse(a.1));

    Some(
        entries
            .into_iter()
            .take(3)
            .map(|(id, _count)| id.parse::<u64>().unwrap())
            .product(),
    )
}

pub fn part2(input: &str) -> Option<u64> {
    let mut counts = HashMap::new();

    input
        .lines()
        .for_each(|line| *counts.entry(line).or_insert(0) += 1);

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_by_key(|a| a.1);

    Some(
        entries
            .into_iter()
            .take(3)
            .map(|(id, _count)| id.parse::<u64>().unwrap())
            .product(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
";

    #[test]
    fn test_part1_example() {
        if EXAMPLE.is_empty() {
            return;
        }
        assert_eq!(part1(EXAMPLE), None);
    }

    #[test]
    fn test_part2_example() {
        if EXAMPLE.is_empty() {
            return;
        }
        assert_eq!(part2(EXAMPLE), None);
    }
}
