use std::{fs, path::Path};

use advent_of_code::template::{data_path, root};
use clap::Args;

use super::{day_parser, relative};

const TEMPLATE: &str = include_str!("../templates/solution.txt");

#[derive(Args)]
pub struct Scaffold {
    /// Day of the puzzle (1-25)
    #[arg(value_parser = day_parser())]
    day: u8,
}

impl Scaffold {
    pub fn run(self) -> Result<(), String> {
        let day = self.day;
        let solution = root().join("src/solutions").join(format!("{day:02}.rs"));
        if solution.exists() {
            return Err(format!("{} already exists", relative(&solution)));
        }
        Self::create(&solution, &TEMPLATE.replace("%DAY_NUMBER%", &day.to_string()))?;

        for kind in ["examples", "inputs", "puzzles"] {
            let path = data_path(kind, day);
            if path.exists() {
                println!("Skipped {} (already exists)", relative(&path));
            } else {
                Self::create(&path, "")?;
            }
        }

        Ok(())
    }

    fn create(path: &Path, contents: &str) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("failed to create {}: {e}", parent.display()))?;
        }
        fs::write(path, contents).map_err(|e| format!("failed to write {}: {e}", path.display()))?;
        println!("Created {}", relative(path));
        Ok(())
    }
}
