use std::cmp::Reverse;
use std::collections::HashMap;

pub fn main() {
    let input = crate::input(1);
    let mut counts = HashMap::new();
    for line in input.lines() {
        let count = line.parse::<i64>().unwrap();
        *counts.entry(count).or_insert(0) += 1;
    }
    let mut top_three = counts.iter().collect::<Vec<_>>();
    top_three.sort_by_key(|(_, count)| Reverse(*count));
    let silver: i64 = top_three.iter().take(3).map(|(id, _)| *id).product();
    let gold: i64 = top_three.iter().rev().take(3).map(|(id, _)| *id).product();

    println!("silver: {}", silver);
    println!("gold: {}", gold);
}
