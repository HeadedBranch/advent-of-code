use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("../input").unwrap();
    let mut reader = BufReader::new(file);
    let result;
    let mut x: i32 = 0;
    let mut y: i32 = 0;
    loop {
        let mut line = String::new();
        let len = reader.read_line(&mut line);
        if matches!(len, Ok(0)) {
            result = x + y;
            break;
        }
        let dirs = line
            .trim()
            .split(',')
            .map(|x| x.trim())
            .map(|x| (x.chars().nth(0).unwrap(), x[1..].parse::<i32>().unwrap()));
        let mut direction: u8 = 0;
        for i in dirs {
            match i.0 {
                'L' => direction += 3,
                'R' => direction += 1,
                _ => panic!(),
            }
            direction %= 4;
            match direction {
                0 => x += i.1,
                1 => y += i.1,
                2 => x -= i.1,
                3 => y -= i.1,
                _ => panic!(),
            }
        }
    }
    println!("{result}");
}
