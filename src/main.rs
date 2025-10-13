use std::fs;
use std::path::Path;

fn main() {
    let input_path = Path::new("src/inputAOC.txt");
    let contents = fs::read_to_string(input_path)
        .expect("Failed to read inputAOC.txt");

    let mut left: Vec<i32> = Vec::new();
    let mut right: Vec<i32> = Vec::new();

    for line in contents.lines() {
        let nums: Vec<&str> = line.split_whitespace().collect();
        if nums.len() == 2 {
            let l = nums[0].parse::<i32>().unwrap();
            let r = nums[1].parse::<i32>().unwrap();
            left.push(l);
            right.push(r);
        }
    }

    left.sort();
    right.sort();

    let sum_abs_diff: i32 = left.iter()
        .zip(right.iter())
        .map(|(l, r)| (l - r).abs())
        .sum();

    println!("Sum of absolute differences: {}", sum_abs_diff);
}
