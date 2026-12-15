use std::str::FromStr;

use chumsky::{Parser, prelude::*};

#[derive(Clone, Copy)]
enum WaypointColor {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
pub struct RobotProgram(Vec<WaypointColor>);
impl FromStr for RobotProgram {
    type Err = Vec<EmptyErr>;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn program_parser<'a>() -> impl Parser<'a, &'a str, RobotProgram> {
            let color_parser = one_of(['r', 'o', 'y', 'g', 'b', 'v']).map(|c| match c {
                'r' => WaypointColor::Red,
                'o' => WaypointColor::Orange,
                'y' => WaypointColor::Yellow,
                'g' => WaypointColor::Green,
                'b' => WaypointColor::Blue,
                'v' => WaypointColor::Violet,
                _ => unreachable!("caught"),
            });
            color_parser
                .repeated()
                .at_least(1)
                .collect()
                .map(RobotProgram)
        }

        program_parser().parse(s).into_result()
    }
}

#[derive(Debug)]
pub struct Part1Answer(u32);
impl From<RobotProgram> for Part1Answer {
    fn from(value: RobotProgram) -> Self {
        Part1Answer(value.calculate_walk_distance_total())
    }
}

impl RobotProgram {
    fn calculate_walk_distance_total(&self) -> u32 {
        struct State {
            pos: WaypointColor,
            total_distance: u32,
        }
        self.0
            .iter()
            .fold(
                State {
                    pos: WaypointColor::Red,
                    total_distance: 0,
                },
                |state, &next| {
                    // calculate distance in terms of what it would take to hop forward until you reach it
                    let pos = state.pos as u32;
                    let target = next as u32;
                    let offset: u32 = match target.cmp(&pos) {
                        std::cmp::Ordering::Less => 6 + target - pos,
                        std::cmp::Ordering::Equal => 6,
                        std::cmp::Ordering::Greater => target - pos,
                    };
                    State {
                        total_distance: state.total_distance + offset,
                        pos: next,
                    }
                },
            )
            .total_distance
    }
}

pub fn part1(s: &str) -> u32 {
    let answer: Part1Answer = s.trim().parse::<RobotProgram>().expect("parsable").into();
    answer.0
}

struct Part2Answer(u32);
impl From<RobotProgram> for Part2Answer {
    fn from(mut value: RobotProgram) -> Self {
        // first, reorder the program in the order 'rvbgyo'
        // then: calculate using same function as before
        value
            .0
            .sort_by_key(|&color| (6 - (color as u32)).rem_euclid(6));
        Part2Answer(value.calculate_walk_distance_total())
    }
}

pub fn part2(s: &str) -> u32 {
    let answer: Part2Answer = s.trim().parse::<RobotProgram>().expect("parsable").into();
    answer.0
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn all_examples_1() {
        let calculate =
            |s: &str| -> Part1Answer { s.parse::<RobotProgram>().expect("valid program").into() };

        assert_eq!(calculate("obbvb").0, 16, "first example");
        assert_eq!(calculate("roygbv").0, 11, "second example");
        assert_eq!(calculate("vbgyor").0, 30, "third example");
        assert_eq!(calculate("vvvvvv").0, 35, "fourth example");
    }

    #[test]
    fn all_examples_2() {
        let calculate =
            |s: &str| -> Part2Answer { s.parse::<RobotProgram>().expect("valid program").into() };

        assert_eq!(calculate("rybryb").0, 32, "first example");
        assert_eq!(calculate("vrvbvg").0, 33, "second example");
        assert_eq!(calculate("groovyyoyo").0, 55, "third example");
        assert_eq!(calculate("roygbvroygbvroygbv").0, 103, "fourth example");
    }
}
