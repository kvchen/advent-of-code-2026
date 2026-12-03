use std::{fs, path::PathBuf};

/// Declares the `DAY` constant for a solution module.
#[macro_export]
macro_rules! solution {
    ($day:expr) => {
        pub const DAY: u8 = $day;
    };
}

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

pub fn data_path(kind: &str, day: u8) -> PathBuf {
    let ext = if kind == "puzzles" { "md" } else { "txt" };
    root().join("data").join(kind).join(format!("{day:02}.{ext}"))
}

/// Path to one of several examples for a day, e.g. `data/examples/03/1a.txt`.
pub fn example_path(day: u8, name: &str) -> PathBuf {
    root().join("data/examples").join(format!("{day:02}")).join(format!("{name}.txt"))
}

pub fn read_file(kind: &str, day: u8) -> String {
    read_path(data_path(kind, day))
}

/// Reads one of several examples for a day, e.g. `read_example(3, "1a")` reads `data/examples/03/1a.txt`.
pub fn read_example(day: u8, name: &str) -> String {
    read_path(example_path(day, name))
}

fn read_path(path: PathBuf) -> String {
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
}
