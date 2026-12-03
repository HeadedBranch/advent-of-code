use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("../input").unwrap();
    let mut reader = BufReader::new(file);
    let mut result = 0;
    let mut tree_positions = std::collections::HashSet::new();
    let mut y = 0;
    let mut x;
    loop {
        let mut line = String::new();
        let len = reader.read_line(&mut line);
        x = 0;
        if matches!(len, Ok(0)) {
            break;
        }
        line.trim().chars().for_each(|c| {
            if c == '#' {
                tree_positions.insert((x, y));
            }
            x += 1;
        });
        y += 1;
    }
    tree_positions.iter().for_each(|p| {
        for a in 1..=y {
            if tree_positions.contains(&(p.0 + a, p.1 + a))
                && tree_positions.contains(&(p.0 + a, p.1))
                && tree_positions.contains(&(p.0, p.1 + a))
            {
                result += 1;
            }
        }
    });
    println!("{result}");
}
