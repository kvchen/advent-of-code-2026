mod scaffold;
mod solve;

use std::path::Path;

use advent_of_code::template::root;
use clap::{Subcommand, builder::RangedI64ValueParser};

use scaffold::Scaffold;
use solve::Solve;

#[derive(Subcommand)]
pub enum Command {
    /// Create a solution file and blank data files for a day
    Scaffold(Scaffold),
    /// Run a day's solution against its puzzle input
    Solve(Solve),
}

impl Command {
    pub fn run(self) -> Result<(), String> {
        match self {
            Command::Scaffold(cmd) => cmd.run(),
            Command::Solve(cmd) => cmd.run(),
        }
    }
}

fn day_parser() -> RangedI64ValueParser<u8> {
    clap::value_parser!(u8).range(1..=25)
}

fn relative(path: &Path) -> String {
    path.strip_prefix(root()).unwrap_or(path).display().to_string()
}
