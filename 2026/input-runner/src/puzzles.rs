#![allow(clippy::type_complexity)]

use std::fmt::Display;

use crate::{PartNumber, Puzzle};

type Solver<'i, 'f, 'o> = Box<dyn Fn(&'i str) -> Box<dyn Display + 'o> + 'f>;
fn erase<'i, 'f: 'i, 'o, O: 'o + Display, F: 'f + Fn(&'i str) -> O>(f: F) -> Solver<'i, 'f, 'o> {
    Box::new(move |s: &'i str| -> Box<dyn Display> { Box::new(f(s)) })
}

impl<'i, 'o> Puzzle {
    pub(crate) fn to_solver(&self) -> Solver<'i, 'static, 'o> {
        match self {
            Puzzle { day: 1, part } => match part {
                PartNumber::First => erase(day1::part1),
                PartNumber::Second => todo!("implement part 2"),
            },
            Puzzle { day: 2..=10, .. } => panic!("Missing implementation for this day."),
            Puzzle { day: 0, .. } | Puzzle { day: 11.., .. } => {
                unreachable!("Invalid day (can only be between 1 and 10).");
            }
        }
    }
}
