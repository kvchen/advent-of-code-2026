advent_of_code::solution!(1);

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::convert::identity;

fn heap_product<K: Ord>(input: &str, key: impl Fn(u64) -> K, num_values: usize) -> Option<u64> {
    let mut counts = HashMap::new();

    for input_line in input.lines() {
        let value: u64 = input_line.trim().parse().unwrap();
        *counts.entry(value).or_insert(0) += 1;
    }

    let mut heap = BinaryHeap::new();
    for (value, count) in counts {
        heap.push((key(count), value));
        if heap.len() > num_values {
            heap.pop();
        }
    }

    Some(heap.iter().map(|(_, value)| value).product::<u64>())
}

pub fn part_one(input: &str) -> Option<u64> {
    heap_product(input, Reverse, 3)
}

pub fn part_two(input: &str) -> Option<u64> {
    heap_product(input, identity, 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
