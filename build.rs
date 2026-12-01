use std::{env, fs, path::PathBuf};

/// Generates the day modules and `DAYS` table included by `src/solutions/mod.rs`
/// from the `NN.rs` files in `src/solutions`.
fn main() {
    let dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("src/solutions");
    println!("cargo::rerun-if-changed={}", dir.display());

    let mut days: Vec<u8> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|entry| {
            let name = entry.ok()?.file_name().into_string().ok()?;
            name.strip_suffix(".rs")?.parse().ok()
        })
        .collect();
    days.sort_unstable();

    let mut out = String::new();
    for day in &days {
        let path = dir.join(format!("{day:02}.rs"));
        out += &format!("#[path = {:?}]\npub mod day{day:02};\n", path.display().to_string());
    }
    out += "\npub const DAYS: &[(u8, Part, Part)] = &[\n";
    for day in &days {
        out += &format!(
            "    ({day}, |input| day{day:02}::part_one(input).map(|a| a.to_string()), |input| day{day:02}::part_two(input).map(|a| a.to_string())),\n"
        );
    }
    out += "];\n";

    let dest = PathBuf::from(env::var("OUT_DIR").unwrap()).join("solutions.rs");
    fs::write(dest, out).unwrap();
}
