use std::str::FromStr;

use rootcause::{Report, option_ext::OptionExt, prelude::*};
use thiserror::Error;

use crate::vec2d::Vec2d;

mod vec2d;

enum GridContent {
    /// '#'
    Tree,
    /// '.'
    Ground,
}
#[derive(Debug, Error)]
#[error("invalid char: {0}")]
struct GridParseError(char);

impl TryFrom<char> for GridContent {
    type Error = GridParseError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            '#' => Self::Tree,
            '.' => Self::Ground,
            c => Err(GridParseError(c))?,
        })
    }
}

struct Grid(vec2d::Vec2d<GridContent>);
impl FromStr for Grid {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.trim().lines().peekable();
        let first_line_len = lines
            .peek()
            .context("there's a first line")?
            .chars()
            .count();
        let data = lines
            .flat_map(|line| line.chars().map(GridContent::try_from))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self(Vec2d::new(data, first_line_len)))
    }
}
impl Grid {
    /// approach: seek next tree ('#'),
    /// then try to construct a square for each next tree in the same line, looking only at below lines when relevant
    fn count_squares(&self) -> usize {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let calculate = |s: &str| {
            s.parse::<Grid>()
                .expect("able to parse example")
                .count_squares()
        };
        assert_eq!(
            calculate(
                "#...#\
                .....\
                .....\
                .....\
                #...#"
            ),
            1
        );
        assert_eq!(
            calculate(
                ".#..#\
                .....\
                .....\
                .#..#\
                ....."
            ),
            1
        );
        assert_eq!(
            calculate(
                ".....\
                .....\
                .##..\
                .##..\
                ....."
            ),
            1
        );
        assert_eq!(
            calculate(
                "#.###\
                .##.#\
                ##.##\
                .#.#.\
                .##.#"
            ),
            1
        );
        assert_eq!(
            calculate(
                "#..#\
                .##.\
                .##.\
                #..#"
            ),
            2
        );
        assert_eq!(
            calculate(
                "#...#\
                .....\
                ..#.#\
                .....\
                #.#.#"
            ),
            2
        );
        assert_eq!(
            calculate(
                "#...#..\
                .......\
                ..#...#\
                .......\
                #...#..\
                .......\
                ..#...#"
            ),
            2
        );
        assert_eq!(
            calculate(
                ".##..\
                .##.#\
                .....\
                #.##.\
                ..##."
            ),
            2
        );
        assert_eq!(
            calculate(
                "#.#.#\
                .....\
                #.#.#\
                .....\
                #.#.#"
            ),
            5
        );
        assert_eq!(
            calculate(
                "#####\
                #####\
                #####\
                #####\
                #####"
            ),
            30
        );
    }
}
