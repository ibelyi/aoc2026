use std::collections::HashMap;

fn solve1(prog: &str) -> usize {
    const WCOLORS: &str = "roygbv";
    let waypoints: HashMap<char, usize> =
        WCOLORS.chars().enumerate().map(|(i, c)| (c, i)).collect();
    let mut curr = 0usize;
    let mut total = 0usize;
    for c in prog.chars().filter(|c| waypoints.contains_key(c)) {
        let next = *waypoints.get(&c).unwrap();
        if next > curr {
            total += next - curr;
        } else if next == curr {
            total += WCOLORS.len();
        } else {
            total += WCOLORS.len() + next - curr;
        }
        curr = next;
    }
    total
}

fn solve2(prog: &str) -> usize {
    const WCOLORS: &str = "rvbgyo";
    let colors: HashMap<char, usize> = prog.chars().fold(HashMap::new(), |mut m, c| {
        *m.entry(c).or_default() += 1;
        m
    });
    let mut skipped = 0;
    let mut total = 0;
    for c in WCOLORS.chars() {
        if let Some(&s) = colors.get(&c) {
            total += s * WCOLORS.len() - skipped;
            // println!("{s} of {c}, skipped: {skipped}, total: {total}");
            skipped = 1;
        } else {
            skipped += 1;
        }
    }
    total
}

#[test]
fn test_solve1() {
    for (prog, res) in [
        ("obbvb", 16),
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35),
    ] {
        assert_eq!(solve1(prog), res, "Failed for {prog}");
    }
}

#[test]
fn test_solve2() {
    for (prog, res) in [
        ("rybryb", 32),
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ] {
        assert_eq!(solve2(prog), res, "Failed for {prog}");
    }
}

fn main() {
    println!(
        "Result1: {}",
        solve1(include_str!("../../data/day02/input"))
    );
    println!(
        "Result2: {}",
        solve2(include_str!("../../data/day02/input"))
    );
}
