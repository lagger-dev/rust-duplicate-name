use std::collections::HashMap;
use std::fs;

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let mut names = HashMap::new();
    for entry in fs::read_dir(root).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        *names.entry(name).or_insert(0usize) += 1;
    }
    for (name, count) in names {
        if count > 1 {
            println!("{name}={count}");
        }
    }
}
