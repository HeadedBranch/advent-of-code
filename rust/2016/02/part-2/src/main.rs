use std::cmp::{max, min};
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("../input").unwrap();
    let mut reader = BufReader::new(file);
    let mut result = String::new();
    let mut pos: (i32, i32) = (0, -2);
    let keypad = [
        ["-", "-", "1", "-", "-"],
        ["-", "2", "3", "4", "-"],
        ["5", "6", "7", "8", "9"],
        ["-", "A", "B", "C", "-"],
        ["-", "-", "D", "-", "-"],
    ];

    loop {
        let mut line = String::new();
        let len = reader.read_line(&mut line);
        let line = line.trim();
        if matches!(len, Ok(0)) {
            break;
        }
        for c in line.chars() {
            let pos_old = pos;
            match c {
                'U' => pos.0 = max(pos.0 - 1, -2),
                'D' => pos.0 = min(pos.0 + 1, 2),
                'R' => pos.1 = min(pos.1 + 1, 2),
                'L' => pos.1 = max(pos.1 - 1, -2),
                _ => panic!(),
            }
            let centre_dist = pos.0.abs() + pos.1.abs();
            if centre_dist > 2 {
                pos = pos_old;
            }
        }
        result += keypad[(pos.0 + 2) as usize][(pos.1 + 2) as usize];
    }
    println!("{result}");
}
