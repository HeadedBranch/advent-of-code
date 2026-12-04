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
        let line = line.trim();
        if line.chars().filter(|x| *x != '?').count() <= 1 {
            result += 1;
            continue;
        }
        let line = line.chars().collect::<Vec<_>>();
        for i in 1..line.len() {
            let mut compare = vec![];
        }
    }
    println!("{result}");
}
