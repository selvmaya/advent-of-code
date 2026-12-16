use std::fmt::Display;

use crate::{PartNumber, Puzzle};

type Solver<'f, 'o> = Box<dyn for<'i> Fn(&'i str) -> Box<dyn Display + 'o> + 'f>;
fn erase<'f, 'o, O: 'o + Display, F: 'f + Fn(&str) -> O>(f: F) -> Solver<'f, 'o> {
    Box::new(move |s: &str| -> Box<dyn Display> { Box::new(f(s)) })
}

impl Puzzle {
    pub(crate) fn to_solver(&self) -> Solver<'_, '_> {
        match self {
            Puzzle { day: 1, part } => match part {
                PartNumber::First => erase(day1::part1),
                PartNumber::Second => erase(day1::part2),
            },
            Puzzle { day: 2, part } => match part {
                PartNumber::First => erase(day2::part1),
                PartNumber::Second => erase(day2::part2),
            },
            Puzzle { day: 3, part } => match part {
                PartNumber::First => erase(day3::part1),
                PartNumber::Second => erase(day3::part2),
            },
            Puzzle { day: 4..=10, .. } => panic!("Missing implementation for this day."),
            Puzzle { day: 0, .. } | Puzzle { day: 11.., .. } => {
                unreachable!("Invalid day (can only be between 1 and 10).");
            }
        }
    }
}
