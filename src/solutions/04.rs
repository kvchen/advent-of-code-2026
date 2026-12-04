use itertools::Itertools;

advent_of_code::solution!(4);

fn do_chunks_match(a: &[u8], b: &[u8]) -> bool {
    for (&ac, &bc) in a.iter().zip(b.iter()) {
        if ac != b'?' && bc != b'?' && ac != bc {
            return false;
        }
    }

    true
}

fn instruction_length_matches(barcode: &str, instructions_len: usize) -> bool {
    if instructions_len > barcode.len() {
        return false;
    }

    for [a, b] in barcode
        .as_bytes()
        .chunks(instructions_len)
        .array_combinations::<2>()
    {
        // println!("{} {} {:?} {:?}", barcode, instructions_len, a, b);
        if !do_chunks_match(a, b) {
            return false;
        };
    }
    true
}

fn min_instruction_length(barcode: &str) -> Option<usize> {
    for instructions_len in 1..(barcode.len() + 1) {
        if instruction_length_matches(barcode, instructions_len) {
            return Some(instructions_len);
        }
    }
    None
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut total = 0;
    for barcode in input.lines() {
        total += min_instruction_length(barcode)?;
    }

    Some(total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let total = min_instruction_length(&input.lines().join(""))?;
    Some(total as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(
            part_two("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
            Some(16)
        );
    }
}
