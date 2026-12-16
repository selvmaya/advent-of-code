use std::{fmt::Display, str::FromStr};

use itertools::Itertools;
use rootcause::{Report, option_ext::OptionExt};
use thiserror::Error;

use crate::vec2d::Vec2d;

pub mod vec2d;

#[derive(Debug, PartialEq, Eq)]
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
impl Display for Grid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.0.rows() {
            for pos in row {
                write!(
                    f,
                    "{}",
                    match pos {
                        GridContent::Tree => '#',
                        GridContent::Ground => '.',
                    }
                )?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
impl FromStr for Grid {
    type Err = Report;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.trim().lines().map(|line| line.trim()).peekable();
        let first_line_len = lines
            .peek()
            .context("there's a first line")?
            .chars()
            .count();
        let data = lines
            .flat_map(|line| line.chars().map(GridContent::try_from))
            .collect::<Result<Vec<_>, _>>()?;

        let grid = Self(Vec2d::new(data, first_line_len));
        Ok(grid)
    }
}
impl Grid {
    fn has_tree_at(&self, x: usize, y: usize) -> bool {
        self.0
            .get_from_coord(x, y)
            .is_some_and(|c| *c == GridContent::Tree)
    }
    /// approach: seek next tree ('#'),
    /// then try to construct a square for each next tree in the same line,
    /// looking only at below lines when relevant
    fn count_cardinal_squares(&self) -> usize {
        let mut total_squares = 0;
        for (y, row) in self.0.rows().enumerate() {
            let row_tree_xs = row
                .iter()
                .enumerate()
                .filter(|(_, c)| **c == GridContent::Tree)
                .map(|(i, _)| i)
                .collect::<Vec<_>>();
            for (x, rest_xs) in row_tree_xs
                .iter()
                .enumerate()
                .take_while(|(x_i, _)| *x_i + 1 < row_tree_xs.len())
                .map(|(x_i, x)| (x, &row_tree_xs[x_i + 1..]))
            {
                // x and y are position of a tree
                for other_x_in_line in rest_xs {
                    let square_size = other_x_in_line - x;
                    let other_y = y + square_size;
                    if other_y < self.0.height
                        && self.has_tree_at(*x, other_y)
                        && self.has_tree_at(*other_x_in_line, other_y)
                    {
                        total_squares += 1;
                    }
                }
            }
        }

        total_squares
    }
    fn count_geometric_squares(&self) -> usize {
        let mut total_squares = 0;
        for (first_y, nonlast_row) in self.0.rows().enumerate().take(self.0.height - 1) {
            for first_x in nonlast_row
                .iter()
                .enumerate()
                .take(self.0.width - 1)
                .filter(|(_, c)| **c == GridContent::Tree)
                .map(|(i, _)| i)
            {
                // for every tree; look for another tree to the right and either the same line or any line below
                for (second_x, second_y) in (first_x + 1..self.0.width)
                    .cartesian_product(first_y..self.0.height)
                    .filter(|&(x, y)| self.has_tree_at(x, y))
                {
                    let second_x_diff = second_x - first_x;
                    let second_y_diff = second_y - first_y;

                    if first_x < second_y_diff || second_x < second_y_diff {
                        // avoid x underflow for third and fourth point
                        continue;
                    }

                    let third_x = second_x - second_y_diff;
                    let third_y = second_y + second_x_diff;

                    let fourth_x = first_x - second_y_diff;
                    let fourth_y = first_y + second_x_diff;

                    if self.has_tree_at(third_x, third_y) && self.has_tree_at(fourth_x, fourth_y) {
                        total_squares += 1;
                    }
                }
            }
        }
        total_squares
    }
}

pub fn part1(s: &str) -> usize {
    s.parse::<Grid>()
        .expect("real input parses")
        .count_cardinal_squares()
}

pub fn part2(s: &str) -> usize {
    s.parse::<Grid>()
        .expect("real input parses")
        .count_geometric_squares()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples_1() {
        let calculate = |s: &str| {
            s.parse::<Grid>()
                .expect("able to parse example")
                .count_cardinal_squares()
        };
        assert_eq!(
            calculate(
                "
                #...#
                .....
                .....
                .....
                #...#
            "
            ),
            1
        );
        assert_eq!(
            calculate(
                "
                .#..#
                .....
                .....
                .#..#
                ....."
            ),
            1
        );
        assert_eq!(
            calculate(
                "
                .....
                .....
                .##..
                .##..
                ....."
            ),
            1
        );
        assert_eq!(
            calculate(
                "
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#"
            ),
            1
        );
        assert_eq!(
            calculate(
                "
                #..#
                .##.
                .##.
                #..#"
            ),
            2
        );
        assert_eq!(
            calculate(
                "
                #...#
                .....
                ..#.#
                .....
                #.#.#"
            ),
            2
        );
        assert_eq!(
            calculate(
                "
                #...#..
                .......
                ..#...#
                .......
                #...#..
                .......
                ..#...#"
            ),
            2
        );
        assert_eq!(
            calculate(
                "
                .##..
                .##.#
                .....
                #.##.
                ..##."
            ),
            2
        );
        assert_eq!(
            calculate(
                "
                #.#.#
                .....
                #.#.#
                .....
                #.#.#"
            ),
            5
        );
        assert_eq!(
            calculate(
                "
                #####
                #####
                #####
                #####
                #####"
            ),
            30
        );
    }
    #[test]
    fn examples_2() {
        let calculate = |s: &str| {
            s.parse::<Grid>()
                .expect("able to parse example")
                .count_geometric_squares()
        };
        assert_eq!(
            calculate(
                "#...#
                .....
                .....
                .....
                #...#"
            ),
            1
        );
        assert_eq!(
            calculate(
                "
                .#...
                ....#
                .....
                #....
                ...#.
            "
            ),
            1
        );
        assert_eq!(
            calculate(
                "
                ..#..
                .....
                #...#
                .....
                ..#.."
            ),
            1
        );
        assert_eq!(
            calculate(
                "....#..
                .......
                #......
                .......
                ......#
                .......
                ..#...."
            ),
            1
        );
        assert_eq!(
            calculate(
                "#..#..#
                .......
                .......
                #..#..#
                .......
                .......
                #..#..#"
            ),
            6
        );
        assert_eq!(
            calculate(
                "..#....
                ....#..
                .#....#
                ...#...
                #....#.
                ..#....
                ....#.."
            ),
            6
        );
        assert_eq!(
            calculate(
                "#.###
                .##.#
                ##.##
                .#.#.
                .##.#"
            ),
            5
        );
        assert_eq!(
            calculate(
                "#######
                #######
                #######
                #######
                #######
                #######
                #######"
            ),
            196
        );
    }
}
