use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound::{Included, Unbounded};
use std::ops::{Add, Sub};

advent_of_code::solution!(3);

#[derive(Debug, Copy, Clone)]
struct Point {
    row: usize,
    col: usize,
}

impl Add<Offset> for Point {
    type Output = Option<Self>;

    fn add(self, other: Offset) -> Self::Output {
        let row = self.row.checked_add_signed(other.row_offset)?;
        let col = self.col.checked_add_signed(other.col_offset)?;
        Some(Self { row, col })
    }
}

impl Sub<Point> for Point {
    type Output = Offset;

    fn sub(self, other: Self) -> Self::Output {
        Offset {
            row_offset: (self.row as isize) - (other.row as isize),
            col_offset: (self.col as isize) - (other.col as isize),
        }
    }
}

#[derive(Debug, Copy, Clone)]
struct Offset {
    row_offset: isize,
    col_offset: isize,
}

impl Offset {
    pub fn rot90(&self) -> Self {
        Offset {
            row_offset: self.col_offset,
            col_offset: -self.row_offset,
        }
    }

    pub fn rot180(&self) -> Self {
        self.rot90().rot90()
    }
}

struct SparseGrid {
    points_by_row: BTreeMap<usize, BTreeSet<usize>>,
    points_by_col: BTreeMap<usize, BTreeSet<usize>>,
}

impl SparseGrid {
    pub fn from_input(input: &str) -> Self {
        let mut points_by_row: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
        let mut points_by_col: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();

        for (row_idx, row) in input.lines().enumerate() {
            for (col_idx, cell) in row.chars().enumerate() {
                if cell == '#' {
                    points_by_row.entry(row_idx).or_default().insert(col_idx);
                    points_by_col.entry(col_idx).or_default().insert(row_idx);
                }
            }
        }

        Self {
            points_by_row,
            points_by_col,
        }
    }

    pub fn count_all_squares(&self, grid_aligned: bool) -> Option<u64> {
        let mut total = 0;
        for (&row_idx, col_idxs) in &self.points_by_row {
            for &col_idx in col_idxs {
                total += self.count_squares(
                    Point {
                        row: row_idx,
                        col: col_idx,
                    },
                    grid_aligned,
                )?;
            }
        }

        Some(total)
    }

    fn count_squares(&self, start: Point, grid_aligned: bool) -> Option<u64> {
        let mut total = 0;

        // iterate over all the columns after start.col
        for (&col_idx, row_idxs) in self.points_by_col.range(start.col + 1..) {
            for &row_idx in row_idxs.range((
                Included(start.row),
                (if grid_aligned {
                    Included(start.row)
                } else {
                    Unbounded
                }),
            )) {
                let next_point = Point {
                    row: row_idx,
                    col: col_idx,
                };
                if self.has_square(start, next_point - start) {
                    total += 1;
                }
            }
        }

        Some(total)
    }

    fn has_square(&self, start: Point, offset: Offset) -> bool {
        // `start` refers to the uppermost point in the square,
        // with ties broken by leftmost point.
        // `offset` refers to the offset to the next point (moving clockwise).

        let point2 = start + offset;
        let point3 = point2.and_then(|p| p + offset.rot90());
        let point4 = point3.and_then(|p| p + offset.rot180());

        match (point2, point3, point4) {
            (Some(p2), Some(p3), Some(p4)) => {
                self.has_point(&start)
                    && self.has_point(&p2)
                    && self.has_point(&p3)
                    && self.has_point(&p4)
            }
            _ => false,
        }
    }

    fn has_point(&self, point: &Point) -> bool {
        self.points_by_row
            .get(&point.row)
            .map(|cols| cols.contains(&point.col))
            .unwrap_or(false)
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = SparseGrid::from_input(input);
    grid.count_all_squares(true)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = SparseGrid::from_input(input);
    grid.count_all_squares(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use advent_of_code::template::read_example;

    #[test]
    fn test_part_one() {
        for (example, expected) in [
            ("1a", 1),
            ("1b", 1),
            ("1c", 1),
            ("1d", 1),
            ("1e", 2),
            ("1f", 2),
            ("1g", 2),
            ("1h", 2),
            ("1i", 5),
            ("1j", 30),
        ] {
            assert_eq!(
                part_one(&read_example(DAY, example)),
                Some(expected),
                "example {example}"
            );
        }
    }

    #[test]
    fn test_part_two() {
        for (example, expected) in [
            ("2a", 1),
            ("2b", 1),
            ("2c", 1),
            ("2d", 1),
            ("2e", 6),
            ("2f", 6),
            ("2g", 5),
            ("2h", 196),
        ] {
            assert_eq!(
                part_two(&read_example(DAY, example)),
                Some(expected),
                "example {example}"
            );
        }
    }
}
