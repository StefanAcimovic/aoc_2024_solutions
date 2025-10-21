use std::fs;
use std::path::Path;

fn read_input<P: AsRef<Path>>(path: P) -> Result<Vec<Vec<i64>>, String> {
    let path_ref = path.as_ref();
    let s = fs::read_to_string(path_ref)
        .map_err(|e| format!("Failed to read {}: {}", path_ref.display(), e))?;

    let mut rows: Vec<Vec<i64>> = Vec::new();

    for (line_idx, raw_line) in s.lines().enumerate() {
        let line_no = line_idx + 1;
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        let mut nums: Vec<i64> = Vec::new();
        for token in line.split_whitespace() {
            match token.parse::<i64>() {
                Ok(n) => nums.push(n),
                Err(e) => {
                    return Err(format!(
                        "Parse error at line {}: token '{}' is not a valid integer: {}",
                        line_no, token, e
                    ))
                }
            }
        }

        rows.push(nums);
    }

    Ok(rows)
}

fn main() {
    let path = "src/input.txt";

    let mut count: i32 = 0;

    match read_input(path) {
        Ok(rows) => {
            println!("Parsed {} rows", rows.len());
            for (i, row) in rows.iter().enumerate() {
                println!("Row {}: {} numbers", i + 1, row.len());
                match check_row_rules(row) {
                    Ok(()) => {
                        println!("  -> row {} OK", i + 1);
                        count += 1;
                    }
                    Err(e) => println!("  -> row {} INVALID: {}", i + 1, e),
                }
            }
            println!("Good rows: {}", count);
        }
        Err(err) => {
            eprintln!("Error parsing input: {}", err);
            std::process::exit(1);
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Trend {
    Unknown,
    Increasing,
    Decreasing,
}


fn check_row_rules(row: &[i64]) -> Result<(), String> {
    if row.is_empty() {
        return Err("empty row".to_string());
    }

    if row.len() == 1 {
        return Ok(());
    }

    let mut prev = row[0];
    let mut trend = Trend::Unknown;

    for (idx, &val) in row.iter().enumerate().skip(1) {
        let diff = val - prev;
        if diff == 0 {
            return Err(format!("equal values at pos {} and {} ({} == {})", idx, idx + 1, prev, val));
        }
        let adiff = diff.abs();
        if adiff < 1 || adiff > 3 {
            return Err(format!("adjacent difference out of range at pos {} ({} -> {}, abs={} not in 1..=3)", idx, prev, val, adiff));
        }

        if diff > 0 {
            if trend == Trend::Decreasing {
                return Err(format!("increase at pos {} after a decrease ({} -> {})", idx + 1, prev, val));
            }
            trend = Trend::Increasing;
        } else {
            if trend == Trend::Increasing {
                return Err(format!("decrease at pos {} after an increase ({} -> {})", idx + 1, prev, val));
            }
            trend = Trend::Decreasing;
        }

        prev = val;
    }

    Ok(())
}
