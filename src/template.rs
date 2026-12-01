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

pub fn read_file(kind: &str, day: u8) -> String {
    let path = data_path(kind, day);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
}
