// fulminating-farmland
// https://adventofcode.com/2026/day/2

use std::fs::read_to_string;
use std::panic;

type InputType = String;
type SolutionType = i32;

fn parse_input(input_str: String) -> InputType {
    input_str.trim().to_string()
}

const fn get_waypoint_value(waypoint: char) -> Option<i32> {
    match waypoint {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn get_distance(current_value: i32, next_value: i32) -> i32 {
    (next_value - current_value - 1).rem_euclid(6) + 1
}

fn solve_part1(input: &InputType) -> SolutionType {
    let mut current_value = 0;
    let mut distance = 0;
    for c in input.chars() {
        if let Some(value) = get_waypoint_value(c) {
            distance += get_distance(current_value, value);
            current_value = value;
        } else {
            panic!("Invalid waypoint character: {}", c);
        }
    }
    distance
}

fn count_waypoints(input: &InputType) -> std::collections::HashMap<char, i32> {
    let mut counts = std::collections::HashMap::new();
    for c in input.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    counts
}

fn solve_part2(input: &InputType) -> SolutionType {
    let mut current_value = 0;
    let mut distance = 0;

    let mut counts = count_waypoints(input);
    while !counts.is_empty() {
        // find the next waypoint with the maximum distance from the current waypoint
        let (next_waypoint, next_value, next_distance, next_count) = counts
            .iter()
            .map(|(&c, &count)| {
                let value = get_waypoint_value(c)
                    .unwrap_or_else(|| panic!("Invalid waypoint character: {}", c));
                (c, value, get_distance(current_value, value), count)
            })
            .max_by_key(|&(_, _, distance, _)| distance)
            .unwrap();

        // move to next waypoint and then to each following occurrence of that waypoint
        distance += next_distance + (next_count - 1) * 6;
        current_value = next_value;
        counts.remove(&next_waypoint);
    }
    distance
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
        assert_eq!(input.len(), 5);
    }

    #[test]
    fn test_part1() {
        let input = parse_input(SAMPLE_INPUT.to_string());
        let result = solve_part1(&input);
        assert_eq!(result, 16);

        let result = solve_part1(&"roygbv".to_string());
        assert_eq!(result, 11);

        let result = solve_part1(&"vbgyor".to_string());
        assert_eq!(result, 30);

        let result = solve_part1(&"vvvvvv".to_string());
        assert_eq!(result, 35);
    }

    #[test]
    fn test_part2() {
        let result = solve_part2(&"rybryb".to_string());
        assert_eq!(result, 32);

        let result = solve_part2(&"vrvbvg".to_string());
        assert_eq!(result, 33);

        let result = solve_part2(&"groovyyoyo".to_string());
        assert_eq!(result, 55);

        let result = solve_part2(&"roygbvroygbvroygbv".to_string());
        assert_eq!(result, 103);
    }
}
