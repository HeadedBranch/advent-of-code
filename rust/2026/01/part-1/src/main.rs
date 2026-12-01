use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

fn main() {
    let file = File::open("../input").unwrap();
    let mut reader = BufReader::new(file);
    let result: u64;
    let mut ids = Vec::new();
    let start = Instant::now();
    loop {
        let mut line = String::new();
        let len = reader.read_line(&mut line);
        if matches!(len, Ok(0)) {
            ids.sort_by_key(|(_, y)| -*y);
            ids.truncate(3);
            result = ids.iter().map(|(x, _)| *x).product();
            break;
        }
        let line = line.trim();
        let id = line.parse::<u64>().unwrap();
        match ids.iter().position(|(x, _)| *x == id) {
            Some(pos) => ids[pos] = (ids[pos].0, ids[pos].1 + 1),
            None => ids.push((id, 1)),
        }
    }
    println!("{result}: {:?}", start.elapsed());
}
