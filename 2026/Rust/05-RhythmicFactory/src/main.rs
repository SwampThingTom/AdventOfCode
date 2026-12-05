// RhythmicFactory
// https://adventofcode.com/2026/day/5

use std::collections::{HashSet, VecDeque};
use std::fs::read_to_string;
use itertools::Itertools;

type InputType = Vec<Button>;
type SolutionType = u64;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Button {
    Append(SolutionType),
    Multiply(SolutionType),
    Divide(SolutionType),
    Replace(SolutionType, SolutionType),
    Oct,
    Bksp,
}

fn parse_input(input_str: &str) -> InputType {
    input_str
        .split_whitespace()
        .map(|button_str| {
            if button_str == "[oct]" {
                return Button::Oct;
            }
            if button_str == "[bksp]" {
                return Button::Bksp;
            }

            let inner = button_str
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .unwrap();

            if let Some(value) = inner.strip_prefix('*') {
                return Button::Multiply(value.parse().unwrap());
            }

            if let Some(value) = inner.strip_prefix('/') {
                return Button::Divide(value.parse().unwrap());
            }

            if let Some((from, to)) = inner.split_once("->") {
                return Button::Replace(from.parse().unwrap(), to.parse().unwrap());
            }

            Button::Append(inner.parse().unwrap())
        })
        .collect()
}

fn button_sequences(input: &InputType) -> impl Iterator<Item = InputType> + '_ {
    (1..=3).flat_map(move |length| {
        std::iter::repeat_n(input.iter().copied(), length).multi_cartesian_product()
    })
}

fn push_button(current: SolutionType, button: Button) -> SolutionType {
    let result = match button {
        Button::Append(value) => {
            current * 10 + value
        }
        Button::Multiply(value) => {
            current * value
        }
        Button::Divide(value) => {
            current / value
        }
        Button::Replace(from, to) => {
            let mut digits = current.to_string();
            let from_str = from.to_string();
            let to_str = to.to_string();
            digits = digits.replace(&from_str, &to_str);
            digits.parse().unwrap()
        }
        Button::Oct => {
            let octal_digits = format!("{:o}", current);
            octal_digits.parse::<SolutionType>().unwrap()
        }
        Button::Bksp => {
            current / 10
        }
    };
    if result <= 9999 { result } else { current }
}

fn push_buttons(buttons: &[Button]) -> SolutionType {
    buttons.iter().copied().fold(0, push_button)
}

fn solve_part1(input: &InputType) -> SolutionType {
    button_sequences(input)
        .map(|buttons| push_buttons(&buttons))
        .collect::<HashSet<_>>().into_iter()
        .sum()
}

fn solve_part2(input: &InputType) -> SolutionType {
    let mut values = VecDeque::from([0]);
    let mut results = HashSet::from([0]);
    while let Some(current_value) = values.pop_front() {
        for &button in input {
            let next_value = push_button(current_value, button);
            if results.insert(next_value) {
                values.push_back(next_value);
            }
        }
    }
    results.into_iter().sum()
}

fn main() {
    let parse_start = std::time::Instant::now();
    let raw_input = read_to_string("input.txt").unwrap();
    let input = parse_input(&raw_input);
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

    const SAMPLE_INPUT: &str = include_str!("../sample_input.txt");

    #[test]
    fn test_parse_input() {
        let input = parse_input(SAMPLE_INPUT);
        assert_eq!(input.len(), 6);
        assert!(matches!(input[0], Button::Append(_)));
        assert!(matches!(input[1], Button::Multiply(_)));
        assert!(matches!(input[2], Button::Divide(_)));
        assert!(matches!(input[3], Button::Replace(_, _)));
        assert!(matches!(input[4], Button::Oct));
        assert!(matches!(input[5], Button::Bksp));
    }

    #[test]
    fn test_push_button() {
        assert_eq!(push_button(0, Button::Append(3)), 3);
        assert_eq!(push_button(3, Button::Append(3)), 33);
        assert_eq!(push_button(0, Button::Multiply(11)), 0);
        assert_eq!(push_button(123, Button::Multiply(11)), 1353);
        assert_eq!(push_button(118, Button::Divide(7)), 16);
        assert_eq!(push_button(16, Button::Divide(7)), 2);
        assert_eq!(push_button(101, Button::Replace(1, 8)), 808);
        assert_eq!(push_button(0, Button::Replace(0, 8)), 8);
        assert_eq!(push_button(123, Button::Oct), 173);
        assert_eq!(push_button(173, Button::Oct), 255);
        assert_eq!(push_button(26, Button::Bksp), 2);
        assert_eq!(push_button(2, Button::Bksp), 0);
        assert_eq!(push_button(0, Button::Bksp), 0);
        assert_eq!(push_button(4096, Button::Multiply(2)), 8192);
        assert_eq!(push_button(8192, Button::Multiply(2)), 8192);
    }

    #[test]
    fn test_part1() {
        let input = parse_input(SAMPLE_INPUT);
        let result = solve_part1(&input);
        assert_eq!(result, 4268)
    }

    #[test]
    fn test_part2() {
        let input = parse_input(SAMPLE_INPUT);
        let result = solve_part2(&input);
        assert_eq!(result, 35332647)
    }
}
