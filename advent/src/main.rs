macro_rules! days {
    ($($day:ident),* $(,)?) => {
        $(pub mod $day;)*

        pub const DAYS: &[crate::Day] = &[$(crate::Day {
            name: stringify!($day),
            part_one: $day::part_one,
            part_two: $day::part_two,
        }),*];
    };
}

mod y2026;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Parser;

const YEARS: &[Year] = &[Year {
    number: 2026,
    days: y2026::DAYS,
}];

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[arg(short, long, help = "[default: most recent year]")]
    year: Option<u16>,
    #[arg(short, long, help = "[default: most recently added day]")]
    day: Option<u32>,
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=2), help = "[default: both parts]")]
    part: Option<u8>,
    #[arg(short, long, conflicts_with = "input")]
    file: Option<PathBuf>,
    #[arg(short, long, help = "Puzzle input given inline, e.g. a test example")]
    input: Option<String>,
}

fn main() -> Result<()> {
    let args = Cli::parse();

    let year = match args.year {
        Some(number) => YEARS
            .iter()
            .find(|year| year.number == number)
            .with_context(|| format!("no solvers for {number}"))?,
        None => YEARS.last().context("no years registered")?,
    };
    let day = match args.day {
        Some(number) => year
            .days
            .iter()
            .find(|day| day.name == format!("day{number:02}"))
            .with_context(|| format!("no solver for {} day {number}", year.number))?,
        None => year
            .days
            .last()
            .with_context(|| format!("no solvers added for {}", year.number))?,
    };
    let day_number: u32 = day
        .name
        .trim_start_matches("day")
        .parse()
        .with_context(|| format!("module {} is not named dayNN", day.name))?;

    let input = match (args.input, args.file) {
        (Some(input), _) => input,
        (None, Some(path)) => aoc::input::read_file(&path)?,
        (None, None) => {
            let inputs_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("inputs")
                .join(year.number.to_string());
            aoc::input::read_or_fetch(year.number, day_number, &inputs_dir)?
        }
    };

    if args.part != Some(2) {
        let answer = (day.part_one)(&input);
        println!("{} day {day_number} part 1: {answer}", year.number);
    }
    if args.part != Some(1) {
        let answer = (day.part_two)(&input);
        println!("{} day {day_number} part 2: {answer}", year.number);
    }

    Ok(())
}

struct Year {
    number: u16,
    days: &'static [Day],
}

pub struct Day {
    pub name: &'static str,
    pub part_one: fn(&str) -> String,
    pub part_two: fn(&str) -> String,
}
