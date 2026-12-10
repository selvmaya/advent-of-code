#![allow(clippy::type_complexity)]

use std::fmt::Display;

use crate::{PartNumber, Puzzle};

impl Puzzle {
    pub(crate) fn to_solver(&self) -> impl Fn(&str) -> Box<dyn Display> + 'static {
        match self {
            Puzzle { day: 1, part } => match part {
                PartNumber::First => |s: &str| -> Box<dyn Display> { Box::new(day1::part1(s)) },
                PartNumber::Second => todo!("implement part 2"),
            },
            Puzzle { day: 2..=10, .. } => panic!("Missing implementation for this day."),
            Puzzle { day: 0, .. } | Puzzle { day: 11.., .. } => {
                unreachable!("Invalid day (can only be between 1 and 10).");
            }
        }
    }
    #[expect(unused)]
    pub(crate) fn solver_iter() -> impl Iterator<Item = Box<dyn Fn(&str) -> Box<dyn Display>>> {
        (1..=10)
            .into_iter()
            .enumerate()
            .map(|(i, d)| -> Box<dyn Fn(&str) -> Box<dyn Display>> {
                let puzzle = Puzzle {
                    day: d,
                    part: if i % 2 == 0 {
                        PartNumber::First
                    } else {
                        PartNumber::Second
                    },
                }
                .to_solver();
                Box::new(move |s: &str| puzzle(s))
            })
    }
}
