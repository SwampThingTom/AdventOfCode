// PerilousPier
// https://adventofcode.com/2026/day/4

use std::fs::read_to_string;
use std::panic;

type InputType = Vec<String>;
type SolutionType = u64;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn parse_input(input_str: String) -> InputType {
    input_str.lines().map(str::to_string).collect()
}

fn matches_barcode(barcode: &[char], instructions: &[char]) -> bool {
    if instructions.is_empty() {
        return false;
    }

    for (i, &bar_char) in barcode.iter().enumerate() {
        if bar_char == '?' {
            continue;
        }
        let inst_char = instructions[i % instructions.len()];
        if bar_char != inst_char {
            return false;
        }
    }

    true
}

fn try_build_instructions(barcode: &[char], prefix: &[char], index: usize, instructions: &mut [char]) -> bool {
    if index == prefix.len() {
        return matches_barcode(barcode, instructions);
    }

    let position_is_valid = |ch: char| {
        barcode
            .iter()
            .skip(index)
            .step_by(prefix.len())
            .all(|&bar_char| bar_char == '?' || bar_char == ch)
    };

    let ch = prefix[index];
    if ch == '?' {
        for &color in &COLORS {
            if position_is_valid(color) {
                instructions[index] = color;
                if try_build_instructions(barcode, prefix, index + 1, instructions) {
                    return true;
                }
            }
        }
        return false;
    }

    if !position_is_valid(ch) {
        return false;
    }

    instructions[index] = ch;
    try_build_instructions(barcode, prefix, index + 1, instructions)
}

fn find_shortest_instructions(line: &str) -> SolutionType {
    let chars: Vec<char> = line.chars().collect();
    for instruction_len in 1..=chars.len() {
        let prefix = &chars[..instruction_len];
        let mut instructions = vec!['?'; instruction_len];
        if try_build_instructions(&chars, prefix, 0, &mut instructions) {
            return instruction_len as SolutionType;
        }
    }

    panic!("No valid instruction length found for line: {}", line);
}

fn solve_part1(input: &InputType) -> SolutionType {
    input.iter().map(|line| find_shortest_instructions(line)).sum()
}

fn solve_part2(input: &InputType) -> SolutionType {
    find_shortest_instructions(&input.join(""))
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
        assert_eq!(input.len(), 6);
    }

    #[test]
    fn test_part1() {
        let input = parse_input(SAMPLE_INPUT.to_string());
        let result = solve_part1(&input);
        assert_eq!(result, 16)
    }

    #[test]
    fn test_part2() {
        let sample_input = include_str!("sample_input_2.txt");
        let input = parse_input(sample_input.to_string());
        let result = solve_part2(&input);
        assert_eq!(result, 16)
    }
}
