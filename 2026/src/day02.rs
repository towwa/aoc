use std::collections::HashMap;

fn dist(program: &str) -> i64 {
    let mut pos = 0;
    let base = "roygbv";
    let base_len = base.len() as i64;
    let mut total = 0;
    for c in program.chars() {
        let idx = base.find(c).unwrap() as i64;
        total += (idx - pos - 1).rem_euclid(base_len) + 1;
        pos = idx;
    }
    total
}

pub fn main() {
    let input = crate::input(2);
    let silver: i64 = input.lines().map(dist).sum();
    let gold: i64 = input
        .lines()
        .map(|line| {
            // for gold transform string to max length
            let mut cnt = HashMap::new();
            for c in line.chars() {
                *cnt.entry(c).or_insert(0) += 1;
            }
            let order = "rvbgyo";
            let mut result = String::new();
            for c in order.chars() {
                if let Some(&count) = cnt.get(&c) {
                    result.push_str(&c.to_string().repeat(count as usize));
                }
            }
            result
        })
        .map(|s| dist(&s))
        .sum();
    println!("silver: {silver}");
    println!("gold: {gold}");
}
