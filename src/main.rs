use std::collections::HashMap;
use std::fs::read_to_string;
use std::path::Path;

fn main() {
    let path = Path::new("src/inputAOC.txt");
    let contents = match read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to read {}: {}", path.display(), e);
            std::process::exit(1);
        }
    };

    let mut left_counts: HashMap<i64, usize> = HashMap::new();
    let mut right_counts: HashMap<i64, usize> = HashMap::new();

    for (lineno, line) in contents.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let mut parts = line.split_whitespace();
        let left = match parts.next() {
            Some(tok) => match tok.parse::<i64>() {
                Ok(v) => v,
                Err(_) => {
                    eprintln!("Invalid integer on line {}: '{}'", lineno + 1, tok);
                    continue;
                }
            },
            None => continue,
        };

        let right = match parts.next() {
            Some(tok) => match tok.parse::<i64>() {
                Ok(v) => v,
                Err(_) => {
                    eprintln!("Invalid integer on line {}: '{}'", lineno + 1, tok);
                    continue;
                }
            },
            None => {
                eprintln!("Line {} doesn't contain two numbers: '{}'", lineno + 1, line);
                continue;
            }
        };

        *left_counts.entry(left).or_insert(0) += 1;
        *right_counts.entry(right).or_insert(0) += 1;
    }

    let mut sum: i128 = 0;

    for (&num, &lcount) in &left_counts {
        if let Some(&rcount) = right_counts.get(&num) {
            let times = (lcount as i128) * (rcount as i128);
            sum += (num as i128) * times;
        }
    }

    println!("Result: {}", sum);
}
