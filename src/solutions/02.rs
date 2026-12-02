advent_of_code::solution!(2);

use std::collections::HashMap;

fn letter_index(letter: char) -> u64 {
    "roygbv".find(letter).unwrap().try_into().unwrap()
}

fn dist_to_letter(curr_letter: char, next_letter: char) -> u64 {
    let curr_index = letter_index(curr_letter);
    let next_index = letter_index(next_letter);

    if next_index > curr_index {
        next_index - curr_index
    } else {
        next_index + 6 - curr_index
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut curr_letter: char = 'r';
    let mut total_dist: u64 = 0;

    for char in input.chars() {
        let next_letter = char;
        total_dist += dist_to_letter(curr_letter, next_letter);
        curr_letter = next_letter;
    }

    Some(total_dist)
}

pub fn part_two(input: &str) -> Option<u64> {
    // Use a greedy heuristic; we should prefer (going backwards): rvbgyo

    let order: HashMap<char, usize> = "rvbgyo"
        .chars()
        .enumerate()
        .map(|(idx, ch)| (ch, idx))
        .collect();

    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by_key(|ch| order.get(ch).unwrap_or(&usize::MAX));

    let sorted: String = chars.into_iter().collect();
    part_one(&sorted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
