use std::collections::HashMap;

fn main() {
    let input = include_str!("../../data/day01/test");
    let split: HashMap<&str, usize> =
        input
            .split('\n')
            .filter(|v| !v.is_empty())
            .fold(HashMap::new(), |mut m, v| {
                *m.entry(v.trim()).or_default() += 1;
                m
            });
    let mut split: Vec<(&str, usize)> = split.into_iter().collect();
    split.sort_by_key(|v| v.1);

    println!(
        "Part1: {}",
        split
            .iter()
            .take(3)
            .map(|v| v.0.parse::<i64>().expect("Not a number"))
            .product::<i64>()
    );
    println!(
        "Part2: {}",
        split
            .iter()
            .rev()
            .take(3)
            .map(|v| v.0.parse::<i64>().expect("Not a number"))
            .product::<i64>()
    );
}
