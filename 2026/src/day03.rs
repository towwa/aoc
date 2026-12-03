pub fn main() {
    let input = crate::input(3);
    let mut silver = 0;
    let mut gold = 0;
    let grid = input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let size = grid.len().max(grid[0].len()) as i64;
    // true if (x, y) is inside the grid and is a '#'
    let at = |x: i64, y: i64| {
        x >= 0 && y >= 0 && grid.get(x as usize).and_then(|r| r.get(y as usize)) == Some(&'#')
    };
    // count # of squares
    for (i, row) in grid.iter().enumerate() {
        for (j, &c) in row.iter().enumerate() {
            if c != '#' {
                continue;
            }
            let (i, j) = (i as i64, j as i64);
            // dx > 0, dy >= 0 picks exactly one rotation of each side vector
            for dx in 1..size {
                for dy in 0..size {
                    if at(i + dx, j + dy) && at(i - dy, j + dx) && at(i + dx - dy, j + dy + dx) {
                        gold += 1;
                        if (dy == 0) {
                            silver += 1;
                        }
                    }
                }
            }
        }
    }

    // gold hint: a square is fixed by one corner and one side vector (dx, dy).
    // The other corners come from rotating that vector 90 degrees: (-dy, dx).
    // - use i64 coords and bounds check every corner before indexing
    // - skip (0, 0), and restrict (dx, dy) (e.g. dx > 0, dy >= 0) so each
    //   square is counted once, not once per corner/rotation
    // - grid-aligned squares are just the dy == 0 case

    println!("silver: {silver}");
    println!("gold: {gold}");
}
