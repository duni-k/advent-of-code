use std::collections::HashSet;

pub struct Grid {
    points: HashSet<Point>,
    height: usize,
}

impl Grid {
    pub fn new(input: &str) -> Self {
        let mut points = HashSet::new();
        let mut height = 0;
        for (y, row) in input.lines().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                if ch == '#' {
                    points.insert(Point::new(x as isize, y as isize));
                }
            }
            height = y + 1;
        }
        Self { points, height }
    }

    pub fn points(&self) -> &HashSet<Point> {
        &self.points
    }

    pub fn contains_coordinate(&self, x: isize, y: isize) -> bool {
        self.points.contains(&Point { x, y })
    }

    pub fn height(&self) -> usize {
        self.height
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum Direction {
    North,
    South,
    East,
    West,
}

impl TryFrom<char> for Direction {
    type Error = &'static str;

    fn try_from(ch: char) -> Result<Self, Self::Error> {
        use Direction::*;
        match ch {
            '>' => Ok(East),
            '<' => Ok(West),
            '^' => Ok(North),
            'v' => Ok(South),
            _ => Err("Could not  recognize direction of char"),
        }
    }
}

impl From<Direction> for char {
    fn from(dir: Direction) -> char {
        use Direction::*;
        match dir {
            North => '^',
            South => 'v',
            East => '>',
            West => '<',
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

impl Point {
    pub fn new(x: isize, y: isize) -> Self {
        Self { x, y }
    }

    pub fn manhattan_distance(&self, other: &Self) -> usize {
        isize::abs_diff(self.x, other.x) + isize::abs_diff(self.y, other.y)
    }
}

impl std::ops::Add for Point {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl From<Direction> for Point {
    fn from(dir: Direction) -> Point {
        use Direction::*;
        match dir {
            West => Point::new(-1, 0),
            South => Point::new(0, 1),
            East => Point::new(1, 0),
            North => Point::new(0, -1),
        }
    }
}

impl From<(usize, usize)> for Point {
    fn from((x, y): (usize, usize)) -> Self {
        Point::new(x as isize, y as isize)
    }
}
