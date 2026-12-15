use itertools::Itertools;
use std::str::FromStr;

pub const EXAMPLE: &str = r"
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

pub struct IdList(Vec<u32>);
impl FromStr for IdList {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(
            s.trim()
                .lines()
                .map(|line| line.parse::<u32>().expect("each line is a number"))
                .collect(),
        ))
    }
}
/// Multiply together three most common values in id list
pub struct Part1Answer(pub u32);
impl From<IdList> for Part1Answer {
    fn from(value: IdList) -> Self {
        Self(
            value
                .0
                .iter()
                .counts()
                .into_iter()
                .sorted_unstable_by_key(|(_id, count)| *count)
                .rev()
                .take(3)
                .map(|(id, _count)| id)
                .product(),
        )
    }
}

pub fn part1(input: &str) -> u32 {
    let answer: Part1Answer = input
        .parse::<IdList>()
        .expect("unable to parse input")
        .into();
    answer.0
}

pub fn part2(input: &str) -> u32 {
    let answer: Part2Answer = input.parse::<IdList>().expect("able to parse input").into();
    answer.0
}
/// Single number from a product operation
pub struct Part2Answer(pub u32);
impl From<IdList> for Part2Answer {
    fn from(value: IdList) -> Self {
        Self(
            value
                .0
                .into_iter()
                .counts()
                .into_iter()
                .sorted_unstable_by_key(|(_id, count)| *count)
                .take(3)
                .map(|(id, _count)| id)
                .product(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let example_data = EXAMPLE.parse::<IdList>().expect("works for example");
        let calculated_result = Part1Answer::from(example_data);
        assert_eq!(
            calculated_result.0, 186276,
            "this is the answer from the input"
        )
    }
    #[test]
    fn example_2() {
        let example_data = EXAMPLE.parse::<IdList>().expect("works for example");
        let calculated_result = Part2Answer::from(example_data);
        assert_eq!(
            calculated_result.0, 193050,
            "this is the answer from the input"
        )
    }
}
