advent_of_code::solution!(11);

type Range = (i64, i64);

/// What a line does to acc, normalised so there are only two shapes.
#[derive(Clone, Copy, Debug)]
enum Op {
    Shift(i64),   // acc + k   (covers acc + n, acc - n, n + acc)
    Reflect(i64), // k - acc
}

/// A condition, normalised so acc is always on the left.
#[derive(Clone, Copy, Debug)]
enum Cond {
    Less(i64),    // acc < k
    Greater(i64), // acc > k
}

#[derive(Clone, Copy, Debug)]
struct Line {
    op: Op,
    cond: Option<Cond>, // None = always runs
}

/// Splits `a op b` into its three parts.
fn binary(expr: &str) -> Option<(&str, &str, &str)> {
    let mut parts = expr.split(' ');
    let (a, op, b) = (parts.next()?, parts.next()?, parts.next()?);
    parts.next().is_none().then_some((a, op, b))
}

fn parse_op(expr: &str) -> Option<Op> {
    Some(match binary(expr)? {
        ("acc", "+", n) => Op::Shift(n.parse().ok()?),
        ("acc", "-", n) => Op::Shift(-n.parse::<i64>().ok()?),
        (n, "+", "acc") => Op::Shift(n.parse().ok()?),
        (n, "-", "acc") => Op::Reflect(n.parse().ok()?),
        _ => return None,
    })
}

fn parse_cond(cond: &str) -> Option<Cond> {
    Some(match binary(cond)? {
        ("acc", "<", k) => Cond::Less(k.parse().ok()?),
        ("acc", ">", k) => Cond::Greater(k.parse().ok()?),
        (k, "<", "acc") => Cond::Greater(k.parse().ok()?), // k < acc  ==  acc > k
        (k, ">", "acc") => Cond::Less(k.parse().ok()?),    // k > acc  ==  acc < k
        _ => return None,
    })
}

/// `acc = <op>` or `acc = <op> if <cond>`
fn parse_line(line: &str) -> Option<Line> {
    let statement = line.strip_prefix("acc = ")?;
    Some(match statement.split_once(" if ") {
        Some((expr, cond)) => Line {
            op: parse_op(expr)?,
            cond: Some(parse_cond(cond)?),
        },
        None => Line {
            op: parse_op(statement)?,
            cond: None,
        },
    })
}

fn parse(input: &str) -> Option<Vec<Line>> {
    input.lines().map(parse_line).collect()
}

impl Op {
    fn apply(self, acc: i64) -> i64 {
        match self {
            Op::Shift(k) => acc + k,
            Op::Reflect(k) => k - acc,
        }
    }

    fn undo_range(self, (lo, hi): Range) -> Range {
        match self {
            Op::Shift(k) => (lo - k, hi - k),
            Op::Reflect(k) => (k - hi, k - lo),
        }
    }
}

impl Cond {
    fn holds(self, acc: i64) -> bool {
        match self {
            Cond::Less(k) => acc < k,
            Cond::Greater(k) => acc > k,
        }
    }

    fn split(self, (lo, hi): Range) -> (Option<Range>, Option<Range>) {
        let (holds, fails) = match self {
            Cond::Less(k) => ((lo, hi.min(k - 1)), (lo.max(k), hi)),
            Cond::Greater(k) => ((lo.max(k + 1), hi), (lo, hi.min(k))),
        };
        let non_empty = |(lo, hi): Range| (lo <= hi).then_some((lo, hi));
        (non_empty(holds), non_empty(fails))
    }
}

impl Line {
    fn run(self, acc: i64) -> i64 {
        match self.cond {
            Some(cond) if !cond.holds(acc) => acc,
            _ => self.op.apply(acc),
        }
    }

    fn input_ranges_for(self, range: Range) -> impl Iterator<Item = Range> {
        let undone = self.op.undo_range(range);
        let (ran, skipped) = match self.cond {
            None => (Some(undone), None),
            Some(cond) => (cond.split(undone).0, cond.split(range).1),
        };
        ran.into_iter().chain(skipped)
    }
}

fn merge(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort_unstable();

    let mut merged: Vec<Range> = Vec::with_capacity(ranges.len());

    for (lo, hi) in ranges {
        match merged.last_mut() {
            Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }

    merged
}

fn starting_ranges(lines: &[Line], target: i64) -> Vec<Range> {
    let mut ranges = vec![(target, target)];
    for line in lines.iter().rev() {
        ranges = merge(
            ranges
                .iter()
                .flat_map(|&r| line.input_ranges_for(r))
                .collect(),
        );
    }
    ranges
}

pub fn part_one(input: &str) -> Option<i64> {
    let lines = parse(input)?;
    Some(lines.iter().fold(2026, |acc, line| line.run(acc)))
}

pub fn part_two(input: &str) -> Option<u64> {
    let lines = parse(input)?;
    let ranges = starting_ranges(&lines, 2026);
    Some(ranges.iter().map(|&(lo, hi)| (hi - lo) as u64 + 1).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
