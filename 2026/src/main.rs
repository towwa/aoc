mod day01;
mod day02;
mod day02_sol;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;

/// Reads `inputs/DD.txt`, or `inputs/DD.exN.txt` when `AOC_EX=N` is set.
pub fn input(day: u8) -> String {
    let name = match std::env::var("AOC_EX") {
        Ok(n) => format!("{day:02}.ex{n}.txt"),
        Err(_) => format!("{day:02}.txt"),
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let day: i32 = args
        .get(1)
        .or_else(|| panic!("Usage: <day>"))
        .and_then(|s| s.parse::<i32>().map_err(|e| panic!("{:?}", e)).ok())
        .unwrap_or_else(|| panic!("Use a number for the day"));

    // `cargo run -- <day> sol` runs the reference solution instead of yours.
    let sol = args.get(2).is_some_and(|s| s == "sol");

    match (day, sol) {
        (1, _) => day01::main(),
        (2, false) => day02::main(),
        (2, true) => day02_sol::main(),
        (3, _) => day03::main(),
        (4, _) => day04::main(),
        (5, _) => day05::main(),
        (6, _) => day06::main(),
        (7, _) => day07::main(),
        (8, _) => day08::main(),
        (9, _) => day09::main(),
        (10, _) => day10::main(),
        _ => eprintln!("Day {} not implemented", day),
    }
}
