mod puzzles;

use std::{fmt::Display, path::PathBuf, str::FromStr};

use clap::{Args, Parser, ValueEnum};
use rootcause::prelude::ResultExt;

/// input runner for advent of code 2026.
/// the shown commands should correspond to implemented puzzles;
/// there is however no guarantee that they are correct (especially for more than my own input).
#[derive(Parser)]
#[command(version, about)]
struct RunnerArgs {
    /// a path for the input.
    /// By default, we look for a relevant file (`day1.txt`) or an `input` directory.
    #[arg(short = 'f', long)]
    input_filename: Option<PathBuf>,
    #[command(flatten)]
    puzzle: Puzzle,
}

/// Selection of what puzzle we're running.
#[derive(Args, Clone)]
struct Puzzle {
    #[arg(value_parser = clap::value_parser!(u8).range(1..=10))]
    day: u8,
    #[arg(short = 'p', long, value_parser = <PartNumber as std::str::FromStr>::from_str, default_value_t = PartNumber::First)]
    part: PartNumber,
}
impl Display for Puzzle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "d{}p{}", self.day, self.part)
    }
}
#[derive(ValueEnum, Clone, Default)]
enum PartNumber {
    #[default]
    #[value(name = "1")]
    First,
    #[value(name = "2")]
    Second,
}
impl Display for PartNumber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                PartNumber::First => 1,
                PartNumber::Second => 2,
            }
        )
    }
}
// contributes to PartNumber parsing, see above
impl FromStr for PartNumber {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.parse::<u8>() {
            Ok(1) => Ok(PartNumber::First),
            Ok(2) => Ok(PartNumber::Second),
            Ok(0 | 3..) => Err("not a valid part number"),
            Err(parse_err) => Err(format!("Given part was not a number: {}", parse_err).leak()),
        }
    }
}

fn main() -> Result<(), rootcause::Report> {
    let args = RunnerArgs::parse();

    let solver = args.puzzle.to_solver();

    let input = if let Some(specified_file) = args.input_filename {
        std::fs::read_to_string(&specified_file)
            .context_with(|| format!("Tried to read specified input: '{specified_file:?}'"))?
    } else {
        std::fs::read_to_string(format!("day{}.txt", args.puzzle.day))
            .context("Tried to read the default file format 'day[puzzle_number].txt'")?
    };

    let answer = solver(input.as_str());
    println!("Answer for {}: {answer}", args.puzzle);

    Ok(())
}
