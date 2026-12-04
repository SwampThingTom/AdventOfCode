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

fn matches_barcode(barcode: &str, instructions: &str) -> bool {
    let inst_chars: Vec<char> = instructions.chars().collect();
    if inst_chars.is_empty() {
        return false;
    }

    for (i, bar_char) in barcode.chars().enumerate() {
        if bar_char == '?' {
            continue;
        }
        let inst_char = inst_chars[i % inst_chars.len()];
        if bar_char != inst_char {
            return false;
        }
    }

    true
}

fn try_build_instructions(barcode: &str, prefix: &[char], index: usize, current: &mut String) -> bool {
    if index == prefix.len() {
        return matches_barcode(barcode, current);
    }

    let ch = prefix[index];
    if ch == '?' {
        for &color in &COLORS {
            current.push(color);
            if try_build_instructions(barcode, prefix, index + 1, current) {
                return true;
            }
            current.pop();
        }
        return false;
    }

    current.push(ch);
    let matched = try_build_instructions(barcode, prefix, index + 1, current);
    current.pop();
    matched
}

fn find_shortest_instructions(line: &str) -> SolutionType {
    let chars: Vec<char> = line.chars().collect();
    for instruction_len in 1..=chars.len() {
        let prefix = &chars[..instruction_len];
        let mut instructions = String::with_capacity(instruction_len);
        if try_build_instructions(line, prefix, 0, &mut instructions) {
            return instruction_len as SolutionType;
        }
    }

    panic!("No valid instruction length found for line: {}", line);
}

fn solve_part1(input: &InputType) -> SolutionType {
    input.iter().map(|line| find_shortest_instructions(line)).sum()
}

fn main() {
    let parse_start = std::time::Instant::now();
    let input = parse_input(read_to_string("input.txt").unwrap());
    println!("Parsed input ({:?})", parse_start.elapsed());

    let part1_start = std::time::Instant::now();
    let part1 = solve_part1(&input);
    println!("Part 1: {} ({:?})", part1, part1_start.elapsed());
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
}
