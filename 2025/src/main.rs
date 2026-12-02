mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;
mod day12;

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

// mod day19;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let day: i32 = args
        .get(1)
        .or_else(|| panic!("Usage: <day>"))
        .and_then(|s| s.parse::<i32>().map_err(|e| panic!("{:?}", e)).ok())
        .unwrap_or_else(|| panic!("Use a number for the day"));

    match day {
        1 => day01::main(),
        2 => day02::main(),
        3 => day03::main(),
        4 => day04::main(),
        5 => day05::main(),
        6 => day06::main(),
        7 => day07::main(),
        8 => day08::main(),
        9 => day09::main(),
        10 => day10::main(),
        11 => day11::main(),
        12 => day12::main(),
        _ => eprintln!("Day {} not implemented", day),
    }
}
