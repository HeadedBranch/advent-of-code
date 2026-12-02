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
        let sort_order = b"rvbgyo";
        let mut pos = b'r';
        let mut line = line.trim().bytes().collect::<Vec<_>>();
        line.sort_by(|a, b| {
            sort_order
                .iter()
                .position(|x| *x == *a)
                .cmp(&sort_order.iter().position(|x| *x == *b))
        });

        for c in line {
            let p = cols.iter().position(|x| *x == c).unwrap();
            let diff = (p as isize - cols.iter().position(|x| *x == pos).unwrap() as isize + 6) % 6;
            pos = cols[p];
            result += if diff == 0 { 6 } else { diff };
        }
    }
    println!("{result}");
}
