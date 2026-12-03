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
        let mut sides = line
            .trim()
            .split(' ')
            .filter(|x| *x != "")
            .map(|x| x.trim().parse::<i32>().unwrap())
            .collect::<Vec<_>>();
        sides.sort_unstable();
        if sides[0] + sides[1] > sides[2] {
            result += 1;
        }
    }
    println!("{result}");
}
