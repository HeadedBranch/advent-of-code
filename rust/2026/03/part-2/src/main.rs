use rayon::prelude::*;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let start = std::time::Instant::now();
    let file = File::open("../input").unwrap();
    let mut reader = BufReader::new(file);
    let mut tree_positions = std::collections::HashSet::new();
    let mut y = 0;
    loop {
        let mut line = String::new();
        let len = reader.read_line(&mut line);
        let mut x = 0;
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
    let result: i32 = tree_positions
        .par_iter()
        .map(|p| {
            let mut count = 0;
            for a in 1..=y {
                for b in 0..a {
                    if tree_positions.contains(&(p.0 + (a - b), p.1 + b))
                        && tree_positions.contains(&(p.0 + (a - 2 * b), p.1 + a))
                        && tree_positions.contains(&(p.0 - b, p.1 + (a - b)))
                    {
                        count += 1;
                    }
                }
            }
            count
        })
        .sum();
    println!("{result}, {:?}", start.elapsed());
}
