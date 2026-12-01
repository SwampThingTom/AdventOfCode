// DustyShed
// https://adventofcode.com/2026/day/1

use std::collections::HashMap;
use std::fs::read_to_string;

type InputType = Vec<u32>;
type SolutionType = u32;

fn parse_input(input_str: String) -> InputType {
    input_str.trim().lines().map(|line| line.parse::<u32>().unwrap()).collect()
}

fn count_frequencies(input: &InputType) -> HashMap<u32, u32> {
    let mut counts = HashMap::new();
    for &num in input {
        *counts.entry(num).or_insert(0) += 1;
    }
    counts
}

fn solve_part1(input: &InputType) -> SolutionType {
    let counts = count_frequencies(input);
    let mut counts_vec: Vec<(&u32, &u32)> = counts.iter().collect();
    counts_vec.sort_by(|a, b| b.1.cmp(a.1));
    counts_vec.iter().take(3).map(|&(num, _)| num).product()
}

fn solve_part2(input: &InputType) -> SolutionType {
    let counts = count_frequencies(input);
    let mut counts_vec: Vec<(&u32, &u32)> = counts.iter().collect();
    counts_vec.sort_by(|a, b| a.1.cmp(b.1));
    counts_vec.iter().take(3).map(|&(num, _)| num).product()
}

fn main() {
    let parse_start = std::time::Instant::now();
    let input = parse_input(read_to_string("input.txt").unwrap());
    println!("Parsed input ({:?})", parse_start.elapsed());

    let part1_start = std::time::Instant::now();
    let part1 = solve_part1(&input);
    println!("Part 1: {} ({:?})", part1, part1_start.elapsed());

    let part2_start = std::time::Instant::now();
    let part2 = solve_part2(&input);
    println!("Part 2: {} ({:?})", part2, part2_start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = include_str!("sample_input.txt");

    #[test]
    fn test_parse_input() {
        let input = parse_input(SAMPLE_INPUT.to_string());
        assert_eq!(input.len(), 21);
    }

    #[test]
    fn test_part1() {
        let input = parse_input(SAMPLE_INPUT.to_string());
        let result = solve_part1(&input);
        assert_eq!(result, 186276)
    }

    #[test]
    fn test_part2() {
        let input = parse_input(SAMPLE_INPUT.to_string());
        let result = solve_part2(&input);
        assert_eq!(result, 193050)
    }
}
