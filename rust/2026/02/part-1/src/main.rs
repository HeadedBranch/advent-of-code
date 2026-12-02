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
        let cols = b"roygbv";
        let mut pos = b'r';
        for c in line.trim().bytes() {
            let p = cols.iter().position(|x| *x == c).unwrap();
            let diff = (p as isize - cols.iter().position(|x| *x == pos).unwrap() as isize + 6) % 6;
            pos = cols[p];
            result += if diff == 0 { 6 } else { diff };
        }
    }
    println!("{result}");
}
