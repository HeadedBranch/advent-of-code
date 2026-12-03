use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("../input").unwrap();
    let mut reader = BufReader::new(file);
    let mut result = 0;
    let tris = {
        let mut a = vec![];
        loop {
            let mut line = String::new();
            let len = reader.read_line(&mut line);
            if matches!(len, Ok(0)) {
                break;
            }
            a.push(
                line.trim()
                    .split(' ')
                    .filter(|x| *x != "")
                    .map(|x| x.trim().parse::<i32>().unwrap())
                    .collect::<Vec<_>>(),
            )
        }
        let mut tris = vec![];
        for mut line in 0..a.len() / 3 {
            line *= 3;
            tris.push(vec![a[line][0], a[line + 1][0], a[line + 2][0]]);
            tris.push(vec![a[line][1], a[line + 1][1], a[line + 2][1]]);
            tris.push(vec![a[line][2], a[line + 1][2], a[line + 2][2]]);
        }
        tris
    };
    for mut tri in tris {
        println!("{:?}", tri);
        tri.sort();
        if tri[0] + tri[1] > tri[2] {
            result += 1;
        }
    }
    println!("{result}");
}
