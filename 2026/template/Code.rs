// <name>
// https://adventofcode.com/2026/day/<day>

use std::fs::read_to_string;

type InputType = Vec<String>;
type SolutionType = u64;

fn parse_input(input_str: &str) -> InputType {
    input_str.lines().map(str::to_string).collect()
}

fn solve_part1(input: &InputType) -> SolutionType {
    todo!()
}

fn solve_part2(input: &InputType) -> SolutionType {
    todo!()
}

fn main() {
    let parse_start = std::time::Instant::now();
    let raw_input = read_to_string("input.txt").unwrap();
    let input = parse_input(&raw_input);
    println!("Parsed input ({:?})", parse_start.elapsed());

    let part1_start = std::time::Instant::now();
    let part1 = solve_part1(&input);
    println!("Part 1: {} ({:?})", part1, part1_start.elapsed());

    // let part2_start = std::time::Instant::now();
    // let part2 = solve_part2(&input);
    // println!("Part 2: {} ({:?})", part2, part2_start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_INPUT: &str = include_str!("sample_input.txt");

    #[test]
    fn test_parse_input() {
        let input = parse_input(SAMPLE_INPUT);
        assert_eq!(input.len(), 3);
    }

    #[test]
    fn test_part1() {
        let input = parse_input(SAMPLE_INPUT);
        let result = solve_part1(&input);
        assert_eq!(result, 42)
    }

    // #[test]
    // fn test_part2() {
    //     let input = parse_input(SAMPLE_INPUT);
    //     let result = solve_part2(&input);
    //     assert_eq!(result, 42)
    // }
}
