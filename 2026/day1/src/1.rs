use std::str::FromStr;

use itertools::Itertools;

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
pub struct Answer(pub u32);
impl From<IdList> for Answer {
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

fn main() {
    std::fs::read_to_string("./1.txt").expect("missing '1.txt'.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_result() {
        let example_data = EXAMPLE.parse::<IdList>().expect("works for example");
        let calculated_result = Answer::from(example_data);
        assert_eq!(
            calculated_result.0, 186276,
            "this is the answer from the input"
        )
    }
}
