use aoc::grid::Grid;
use itertools::Itertools;

pub fn part_one(input: &str) -> String {
    let grid = Grid::new(input);

    let mut num_squares = 0;
    for y in 0..grid.height() {
        for [a, b] in grid
            .points()
            .iter()
            .filter(|p| p.y == y as isize)
            .array_combinations()
        {
            let target_y = a.y + isize::abs_diff(a.x, b.x) as isize;
            if grid.contains_coordinate(a.x, target_y) && grid.contains_coordinate(b.x, target_y) {
                num_squares += 1;
            }
        }
    }

    num_squares.to_string()
}

pub fn part_two(input: &str) -> String {
    let grid = Grid::new(input);

    let mut num_squares = 0;
    for [a, b] in grid.points().iter().array_combinations() {
        let target_y = a.y + isize::abs_diff(a.x, b.x) as isize;
        let target_x = a.x + isize::abs_diff(a.y, b.y) as isize;
        if grid.contains_coordinate(target_x, target_y)
            && grid.contains_coordinate(target_x, target_y)
        {
            num_squares += 1;
        }
    }
    num_squares.to_string()
}
