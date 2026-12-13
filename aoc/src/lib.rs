pub mod grid;
pub mod input;

pub fn get_numbers(input: &str) -> Vec<usize> {
    input
        .split_whitespace()
        .filter_map(|n| n.strip_suffix(',').unwrap_or(n).parse::<usize>().ok())
        .collect()
}

pub fn get_number(input: &str) -> usize {
    input
        .split_whitespace()
        .find_map(|n| n.parse::<usize>().ok())
        .unwrap()
}
