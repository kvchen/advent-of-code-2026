use regex::regex;
use std::{collections::HashSet, ops::Div};

use itertools::Itertools;

advent_of_code::solution!(5);

#[derive(Hash, Eq, PartialEq)]
enum Button {
    Append(u32),
    Multiply(u32),
    FloorDivide(u32),
    ReplaceInstances { from: u32, to: u32 },
    ToOctal,
    Backspace,
}

impl Button {
    pub fn parse(input: &str) -> Option<Self> {
        let captures = regex!(r"\[(?:(?<oct>oct)|(?<bksp>bksp)|(?<from>\d+)->(?<to>\d+)|\*(?<star>\d+)|\/(?<slash>\d+)|(?<num>\d+))\]").captures(input)?;
        if captures.name("oct").is_some() {
            Some(Button::ToOctal)
        } else if captures.name("bksp").is_some() {
            Some(Button::Backspace)
        } else if let (Some(from), Some(to)) = (captures.name("from"), captures.name("to")) {
            Some(Button::ReplaceInstances {
                from: from.as_str().parse().ok()?,
                to: to.as_str().parse().ok()?,
            })
        } else if let Some(x) = captures.name("star") {
            Some(Button::Multiply(x.as_str().parse().ok()?))
        } else if let Some(x) = captures.name("slash") {
            Some(Button::FloorDivide(x.as_str().parse().ok()?))
        } else if let Some(x) = captures.name("num") {
            Some(Button::Append(x.as_str().parse().ok()?))
        } else {
            None
        }
    }

    pub fn apply(&self, value: u32) -> Option<u32> {
        match self {
            Button::Append(x) => Some(value * 10 + x),
            Button::Multiply(x) => Some(value * x),
            Button::FloorDivide(x) => Some(value.div(x)),
            Button::ReplaceInstances { from, to } => value
                .to_string()
                .chars()
                .map(|c| c.to_digit(10))
                .flatten()
                .map(|digit| if digit == *from { *to } else { digit })
                .join("")
                .parse::<u32>()
                .ok(),
            Button::ToOctal => format!("{:o}", value).parse().ok(),
            Button::Backspace => {
                let mut value_str = value.to_string();
                value_str.pop();
                if value_str.is_empty() {
                    Some(0)
                } else {
                    value_str.parse().ok()
                }
            }
        }
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let buttons = input
        .split_whitespace()
        .map(Button::parse)
        .collect::<Option<Vec<Button>>>()?;

    let mut seen: HashSet<u32> = HashSet::from([0]);
    for _ in 0..3 {
        let mut next_seen: HashSet<u32> = HashSet::new();
        for seen_value in &seen {
            for button in &buttons {
                next_seen.insert(button.apply(*seen_value)?);
            }
        }

        seen = &seen | &next_seen;
    }

    Some(seen.iter().sum())
}

pub fn part_two(input: &str) -> Option<u32> {
    let buttons = input
        .split_whitespace()
        .map(Button::parse)
        .collect::<Option<Vec<Button>>>()?;

    let mut seen: HashSet<u32> = HashSet::from([0]);
    loop {
        let mut next_seen: HashSet<u32> = HashSet::new();
        for seen_value in &seen {
            for button in &buttons {
                let next_value = button.apply(*seen_value)?;
                if next_value < 10000 {
                    next_seen.insert(button.apply(*seen_value)?);
                }
            }
        }

        if next_seen.is_subset(&seen) {
            break;
        }

        seen = &seen | &next_seen;
    }

    Some(seen.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
