use std::time::Instant;

use advent_of_code::{
    solutions,
    template::{data_path, read_file},
};
use clap::Args;

use super::{day_parser, relative};

#[derive(Args)]
pub struct Solve {
    /// Day of the puzzle (1-25)
    #[arg(value_parser = day_parser())]
    day: u8,
}

impl Solve {
    pub fn run(self) -> Result<(), String> {
        let day = self.day;
        let Some((part_one, part_two)) = solutions::get(day) else {
            return Err(format!("day {day} has no solution yet; run `cargo scaffold {day}`"));
        };

        let path = data_path("inputs", day);
        if !path.exists() || read_file("inputs", day).trim().is_empty() {
            return Err(format!("{} is missing or empty; paste your puzzle input into it", relative(&path)));
        }
        let input = read_file("inputs", day);

        println!("Day {day:02}");
        for (name, part) in [("Part 1", part_one), ("Part 2", part_two)] {
            let start = Instant::now();
            let answer = part(&input);
            let elapsed = start.elapsed();
            match answer {
                Some(answer) => println!("  {name}: {answer} ({elapsed:.2?})"),
                None => println!("  {name}: unsolved"),
            }
        }
        Ok(())
    }
}
