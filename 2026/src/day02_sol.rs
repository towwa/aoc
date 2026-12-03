// Claude's solution. Run with: cargo run -- 2 sol
const COLORS: &str = "roygbv";

/// Steps from color `pos` to the next waypoint of color `target` (1..=6).
fn dist(pos: usize, target: usize) -> usize {
    (target + 5 - pos) % 6 + 1
}

pub fn main() {
    let input = crate::input(2);
    let program: Vec<usize> = input
        .trim()
        .chars()
        .map(|c| COLORS.find(c).unwrap_or_else(|| panic!("bad color {c:?}")))
        .collect();

    // Part 1: follow the program as written, starting on red.
    let mut pos = 0;
    let mut silver = 0;
    for &target in &program {
        silver += dist(pos, target);
        pos = target;
    }

    // Part 2: always pick the remaining color that moves furthest.
    // The best is the current color (6), then the one behind it (5), and so on.
    let mut counts = [0; 6];
    for &c in &program {
        counts[c] += 1;
    }
    let mut pos = 0;
    let mut gold = 0;
    for _ in 0..program.len() {
        let target = (0..6)
            .map(|back| (pos + 6 - back) % 6)
            .find(|&t| counts[t] > 0)
            .unwrap();
        counts[target] -= 1;
        gold += dist(pos, target);
        pos = target;
    }

    println!("silver: {silver}");
    println!("gold: {gold}");
}
