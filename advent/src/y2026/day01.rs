use std::collections::hash_map;

use aoc::get_numbers;
use itertools::Itertools;

type Counts = hash_map::IntoIter<usize, usize>;
type Picked = std::vec::IntoIter<(usize, usize)>;
type Picker = fn(Counts, usize, fn(&(usize, usize)) -> usize) -> Picked;

pub fn part_one(input: &str) -> String {
    product_of_three_by(input, Itertools::k_largest_by_key)
}

pub fn part_two(input: &str) -> String {
    product_of_three_by(input, Itertools::k_smallest_by_key)
}

fn product_of_three_by(input: &str, pick: Picker) -> String {
    let counts = get_numbers(input).into_iter().counts().into_iter();
    pick(counts, 3, |t| t.1)
        .map(|t| t.0)
        .product::<usize>()
        .to_string()
}
