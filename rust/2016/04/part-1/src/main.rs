use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("../input").unwrap();
    let mut reader = BufReader::new(file);
    let mut result = 0;
    loop {
        let mut line = String::new();
        let len = reader.read_line(&mut line);
        if matches!(len, Ok(0)) {
            break;
        }
        let mut letters = std::collections::HashMap::new();
        let mut line = line.trim().split('-');
        for block in line.clone() {
            for c in block.chars() {
                if c.is_ascii_digit() {
                    break;
                }
                if let Some(v) = letters.get_mut(&c) {
                    *v += 1;
                } else {
                    letters.insert(c, 1);
                }
            }
        }
        let mut letters = letters.iter().collect::<Vec<_>>();
        letters.sort();
        letters.sort_by_key(|(_, y)| -*y);
        letters.truncate(5);
        if letters
            .iter()
            .map(|(x, _)| x)
            .zip(
                line.clone()
                    .next_back()
                    .unwrap()
                    .split('[')
                    .next_back()
                    .unwrap()
                    .chars(),
            )
            .all(|(x, y)| **x == y)
        {
            result += line
                .next_back()
                .unwrap()
                .split('[')
                .next()
                .unwrap()
                .parse::<i32>()
                .unwrap();
        }
    }
    println!("{result}");
}
