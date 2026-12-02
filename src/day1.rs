use std::cmp::Reverse;
use std::collections::HashMap;

struct Pair {
    key: u64,
    value: u64,
}

impl Pair {
    fn from_input(input: &str) -> Vec<Self> {
        let ids =
            input
                .lines()
                .map(|l| l.parse().unwrap())
                .fold(HashMap::new(), |mut a, b: u64| {
                    a.entry(b).and_modify(|v| *v += 1).or_insert(1);
                    a
                });

        ids.into_iter().map(Self::from_map).collect()
    }

    fn from_map((key, value): (u64, u64)) -> Self {
        Self { key, value }
    }
}

#[aoc_star::star(day = 1, part = 1, year = 2026)]
fn day1_part1(input: String) -> String {
    let mut ids = Pair::from_input(&input);
    ids.sort_by_key(|a| Reverse(a.value));

    format!("{:?}", ids.into_iter().take(3).fold(1, |a, b| a * b.key))
}

#[aoc_star::star(day = 1, part = 2, year = 2026)]
fn day1_part2(input: String) -> String {
    let mut ids = Pair::from_input(&input);
    ids.sort_by_key(|a| a.value);

    format!("{:?}", ids.into_iter().take(3).fold(1, |a, b| a * b.key))
}
