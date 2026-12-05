use std::collections::HashSet;

advent_of_code::solution!(5);

const LIMIT: u64 = 9999;

fn to_octal_digits(mut n: u64) -> u64 {
    let mut result = 0;
    let mut place = 1;
    while n > 0 {
        result += (n % 8) * place;
        n /= 8;
        place *= 10;
    }
    result
}

#[derive(Clone, Copy)]
enum Op<'a> {
    Append(u64),
    Mul(u64),
    Div(u64),
    Octal,
    Backspace,
    Replace(&'a str, &'a str),
    Noop,
}

impl<'a> Op<'a> {
    fn parse(s: &'a str) -> Self {
        if let Ok(n) = s.parse() {
            return Op::Append(n);
        }
        match s.as_bytes().first() {
            Some(b'*') => s[1..].parse().map_or(Op::Noop, Op::Mul),
            Some(b'/') => s[1..].parse().map_or(Op::Noop, Op::Div),
            Some(b'o') => Op::Octal,
            Some(b'b') => Op::Backspace,
            _ => s
                .split_once("->")
                .map_or(Op::Noop, |(old, new)| Op::Replace(old, new)),
        }
    }

    /// Value produced when this op is the first button pressed.
    fn start(self) -> Option<u64> {
        match self {
            Op::Append(n) => Some(n),
            Op::Replace("0", new) => new.parse().ok(),
            _ => None,
        }
    }

    fn apply(self, v: u64) -> Option<u64> {
        Some(match self {
            Op::Append(n) => 10 * v + n,
            Op::Mul(n) => v * n,
            Op::Div(n) => v / n,
            Op::Octal => to_octal_digits(v),
            Op::Backspace => v / 10,
            Op::Replace(old, new) => v.to_string().replace(old, new).parse().ok()?,
            Op::Noop => v,
        })
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let ops: Vec<Op> = input
        .split('[')
        .skip(1)
        .filter_map(|s| s.split_once(']'))
        .map(|(inside, _)| Op::parse(inside))
        .collect();

    let mut reachable: HashSet<u64> = ops.iter().filter_map(|op| op.start()).collect();
    let mut frontier: Vec<u64> = reachable.iter().copied().collect();

    for _ in 1..3 {
        let next: HashSet<u64> = frontier
            .iter()
            .flat_map(|&v| ops.iter().filter_map(move |op| op.apply(v)))
            .collect();
        reachable.extend(&next);
        frontier = next.into_iter().collect();
    }

    Some(reachable.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let ops: Vec<Op> = input
        .split('[')
        .skip(1)
        .filter_map(|s| s.split_once(']'))
        .map(|(inside, _)| Op::parse(inside))
        .collect();

    let mut seen = vec![false; LIMIT as usize + 1];
    let mut big_starts = Vec::new();
    let mut stack = Vec::new();

    for v in ops.iter().filter_map(|op| op.start()) {
        if v > LIMIT {
            big_starts.push(v);
        } else if !std::mem::replace(&mut seen[v as usize], true) {
            stack.push(v);
        }
    }
    big_starts.sort_unstable();
    big_starts.dedup();
    stack.extend(&big_starts);

    while let Some(v) = stack.pop() {
        for op in &ops {
            if let Some(w) = op.apply(v) {
                if w <= LIMIT && !std::mem::replace(&mut seen[w as usize], true) {
                    stack.push(w);
                }
            }
        }
    }

    let small: u64 = (0..=LIMIT).filter(|&v| seen[v as usize]).sum();
    Some(small + big_starts.iter().sum::<u64>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
