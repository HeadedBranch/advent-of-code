use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("../input").unwrap();
    let mut reader = BufReader::new(file);
    let mut result = vec![];
    loop {
        let mut line = String::new();
        let len = reader.read_line(&mut line);
        let line_orig = line.clone();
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
            let shift = line
                .next_back()
                .unwrap()
                .split('[')
                .next()
                .unwrap()
                .parse::<u32>()
                .unwrap();
            result.push((
                line_orig
                    .split('[')
                    .next()
                    .unwrap()
                    .chars()
                    .map(|x| char::from((((x as u8 - b'a') as u32 + shift) % 26) as u8 + b'a'))
                    .collect::<String>(),
                shift,
            ));
        }
    }
    println!("{result:#?}");
}
