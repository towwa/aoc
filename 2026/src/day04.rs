fn repeats(s: &[u8], len: usize) -> bool {
    // for each position in the chunk, every non-wildcard letter at
    // that position (mod len) must agree
    (0..len).all(|r| {
        let mut seen = None;
        s.iter()
            .skip(r)
            .step_by(len)
            .all(|&c| c == b'?' || seen.get_or_insert(c) == &c)
    })
}

fn shortest(s: &str) -> usize {
    let b = s.as_bytes();
    (1..=b.len()).find(|&len| repeats(b, len)).unwrap()
}

pub fn main() {
    let input = crate::input(4);
    let silver = 0;
    let gold = 0;
    let lines = input.lines().collect::<Vec<_>>();
    let concat = lines.join("");
    let silver = lines.iter().map(|input| shortest(input)).sum::<usize>();
    let gold = shortest(&concat);
    println!("silver: {silver}");
    println!("gold: {gold}");
}
