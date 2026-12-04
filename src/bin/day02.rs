use std::collections::HashMap;

use aoc_2026::{input_path, read_input};

const DAY: u8 = 2;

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
    let mut distance = 0;
    let mut last_seen = 'r';

    input.trim().chars().for_each(|c| {
        distance += calculate_distance(c, last_seen);
        last_seen = c;
    });

    Some(distance)
}

fn calculate_distance(c: char, last_seen: char) -> u64 {
    ((color_index(c) + 5 - color_index(last_seen)) % 6) + 1
}

fn color_index(c: char) -> u64 {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid color"),
    }
}

pub fn part2(input: &str) -> Option<u64> {
    let mut counts: HashMap<char, u64> = HashMap::new();
    for c in input.trim().chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    let mut distance = 0;
    let mut last_seen = 'r';

    // Once we pick the furthest available color, staying on that same color
    // always gives distance 6 (the maximum possible), so we exhaust all of it.
    while let Some((&next, &count)) = counts
        .iter()
        .max_by_key(|&(&c, _)| calculate_distance(c, last_seen))
    {
        distance += calculate_distance(next, last_seen) + (count - 1) * calculate_distance(next, next);
        last_seen = next;
        counts.remove(&next);
    }

    Some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_examples() {
        assert_eq!(part1("obbvb"), Some(16));
        assert_eq!(part1("roygbv"), Some(11));
        assert_eq!(part1("vbgyor"), Some(30));
        assert_eq!(part1("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part2_examples() {
        assert_eq!(part2("rybryb"), Some(32));
        assert_eq!(part2("vrvbvg"), Some(33));
        assert_eq!(part2("groovyyoyo"), Some(55));
        assert_eq!(part2("roygbvroygbvroygbv"), Some(103));
    }
}
