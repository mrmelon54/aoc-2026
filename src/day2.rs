use std::collections::HashMap;

struct State {
    offset: u8,
    distance: u64,
}

impl State {
    const VALID: &str = "roygbv";
    const VALID_LEN: u8 = Self::VALID.len() as u8;
    const VALID_FAST: &str = "rvbgyo";

    fn new() -> Self {
        Self {
            offset: 0,
            distance: 0,
        }
    }

    #[cfg(test)]
    fn new_test(offset: u8) -> Self {
        Self {
            offset,
            distance: 0,
        }
    }

    fn instruction_index(x: char) -> u8 {
        match Self::VALID.find(x) {
            Some(n) => n as u8,
            None => panic!("invalid instruction: {x:?}"),
        }
    }

    fn instruction_step(&self, x: char) -> u8 {
        let a = (Self::instruction_index(x) + Self::VALID_LEN) - self.offset;
        match a % Self::VALID_LEN {
            0 => 6,
            x => x,
        }
    }

    fn next_position(&mut self, x: char) {
        let index = self.instruction_step(x);
        self.distance += index as u64;
        self.offset += index;
        self.offset %= Self::VALID.len() as u8;
    }
}

#[aoc_star::star(day = 2, part = 1, year = 2026)]
fn day2_part1(input: String) -> String {
    let mut state = State::new();
    input.trim().chars().for_each(|c| {
        state.next_position(c);
    });
    state.distance.to_string()
}

#[aoc_star::star(day = 2, part = 2, year = 2026)]
fn day2_part2(input: String) -> String {
    let a = input.trim().chars().fold(HashMap::new(), |mut s, c| {
        s.entry(c).and_modify(|e| *e += 1).or_insert(1);
        s
    });

    let mut state = State::new();
    for i in State::VALID_FAST.chars() {
        let n = a.get(&i).copied().unwrap_or_default();
        for _ in 0..n {
            state.next_position(i);
        }
    }
    state.distance.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_step() {
        assert_eq!(6, State::new_test(0).instruction_step('r'));
        assert_eq!(1, State::new_test(0).instruction_step('o'));
        assert_eq!(5, State::new_test(0).instruction_step('v'));
    }
}
