// FoggyForest
// https://adventofcode.com/2026/day/3

use std::collections::HashSet;
use std::fs::read_to_string;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Point {
    x: i32,
    y: i32,
}

struct Map {
    points: HashSet<Point>,
    max_x: i32,
    max_y: i32
}

type InputType = Map;
type SolutionType = i32;

fn parse_input(input_str: String) -> InputType {
    let mut points = HashSet::new();
    let mut max_x = 0;
    let mut max_y = 0;
    for (y, row) in input_str.lines().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                points.insert(Point { x: x as i32, y: y as i32 });
                max_x = max_x.max(x as i32);
                max_y = max_y.max(y as i32);
            }
        }
    }
    Map {
        points,
        max_x,
        max_y,
    }
}

fn is_square(top_left: Point, size: i32, points: &HashSet<Point>) -> bool {
    let top_right = Point { x: top_left.x + size - 1, y: top_left.y };
    let bottom_left = Point { x: top_left.x, y: top_left.y + size - 1 };
    let bottom_right = Point { x: top_left.x + size - 1, y: top_left.y + size - 1 };
    points.contains(&top_right) && points.contains(&bottom_left) && points.contains(&bottom_right)
}

fn solve_part1(input: &InputType) -> SolutionType {
    let mut num_squares = 0;
    for point in &input.points {
        let max_size = (input.max_x + 1 - point.x).min(input.max_y + 1 - point.y);
        for size in 2..=max_size {
            if is_square(*point, size, &input.points) {
                num_squares += 1;
            }
        }
    }
    num_squares
}

fn is_rotated_square(top_left: Point, step: Point, points: &HashSet<Point>) -> bool {
    let top_right = Point { x: top_left.x + step.x, y: top_left.y + step.y };
    let bottom_left = Point { x: top_left.x - step.y, y: top_left.y + step.x };
    let bottom_right = Point { x: top_left.x + step.x - step.y, y: top_left.y + step.y + step.x };
    points.contains(&top_right) && points.contains(&bottom_left) && points.contains(&bottom_right)
}

fn solve_part2(input: &InputType) -> SolutionType {
    let mut num_squares = 0;
    for point in &input.points {
        let max_dx = (input.max_x - point.x).min(input.max_y - point.y);
        for dx in 1..=max_dx {
            let max_dy = point.x.min(input.max_y - point.y - dx);
            for dy in 0..=max_dy {
                if is_rotated_square(*point, Point {x: dx, y: dy}, &input.points) {
                    num_squares += 1;
                }
            }
        }
    }
    num_squares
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
    const SAMPLE_INPUT_2: &str = include_str!("sample_input_2.txt");

    #[test]
    fn test_parse_input() {
        let input = parse_input(SAMPLE_INPUT.to_string());
        assert_eq!(input.points.len(), 25);
        assert_eq!(input.max_x, 4);
        assert_eq!(input.max_y, 4);
    }

    #[test]
    fn test_part1() {
        let input = parse_input(SAMPLE_INPUT.to_string());
        let result = solve_part1(&input);
        assert_eq!(result, 30)
    }

    #[test]
    fn test_part2() {
        let input = parse_input(SAMPLE_INPUT_2.to_string());
        let result = solve_part2(&input);
        assert_eq!(result, 196)
    }
}
