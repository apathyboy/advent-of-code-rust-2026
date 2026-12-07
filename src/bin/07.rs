use std::collections::HashMap;

advent_of_code::solution!(7);

#[derive(Clone, Copy, Debug)]
enum Rule<'a> {
    Exact(i64, i64),
    Offset(&'a str, i64, i64),
    Between(&'a str, &'a str),
}

fn parse_pair(s: &str) -> Option<(i64, i64)> {
    let (x, y) = s.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

fn parse_line(line: &str) -> Option<(&str, Rule<'_>)> {
    let (name, rest) = line.split_once(" is ")?;
    let rule = if let Some(coords) = rest.strip_prefix("at ") {
        let (x, y) = parse_pair(coords)?;
        Rule::Exact(x, y)
    } else if let Some(pair) = rest.strip_prefix("between ") {
        let (a, b) = pair.split_once(" and ")?;
        Rule::Between(a, b)
    } else {
        let (offset, target) = rest.split_once(" from ")?;
        let (dx, dy) = parse_pair(offset)?;
        Rule::Offset(target, dx, dy)
    };
    Some((name, rule))
}

type Equation = (HashMap<usize, f64>, [f64; 2]);

const EPS: f64 = 1e-9;

fn subtract(eq: &mut Equation, factor: f64, other: &Equation) {
    for (&v, &c) in &other.0 {
        *eq.0.entry(v).or_default() -= factor * c;
    }
    eq.0.retain(|_, c| c.abs() > EPS);
    eq.1[0] -= factor * other.1[0];
    eq.1[1] -= factor * other.1[1];
}

/// Gauss-Jordan elimination, one equation at a time. Returns every unknown
/// the equations pin down.
fn solve_linear(equations: Vec<Equation>) -> HashMap<usize, [f64; 2]> {
    let mut pivots: HashMap<usize, Equation> = HashMap::new();

    for mut eq in equations {
        while let Some((&v, &c)) = eq.0.iter().find(|(v, _)| pivots.contains_key(*v)) {
            subtract(&mut eq, c, &pivots[&v]);
        }

        let Some((&v, &c)) = eq.0.iter().next() else {
            continue;
        };
        eq.0.values_mut().for_each(|coeff| *coeff /= c);
        eq.1 = eq.1.map(|value| value / c);

        for pivot in pivots.values_mut() {
            if let Some(&f) = pivot.0.get(&v) {
                subtract(pivot, f, &eq);
            }
        }
        pivots.insert(v, eq);
    }

    pivots
        .into_iter()
        .filter(|(_, (terms, _))| terms.len() == 1)
        .map(|(v, (_, value))| (v, value))
        .collect()
}

fn solve(input: &str) -> HashMap<&str, (i64, i64)> {
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut equations = Vec::new();

    for (name, rule) in input.lines().filter_map(parse_line) {
        let (terms, (x, y)) = match rule {
            Rule::Exact(x, y) => (vec![(name, 1.0)], (x, y)),
            Rule::Offset(target, dx, dy) => (vec![(name, 1.0), (target, -1.0)], (dx, dy)),
            Rule::Between(a, b) => (vec![(name, 2.0), (a, -1.0), (b, -1.0)], (0, 0)),
        };

        let mut eq: Equation = (HashMap::new(), [x as f64, y as f64]);
        for (loc, c) in terms {
            let next_id = ids.len();
            *eq.0.entry(*ids.entry(loc).or_insert(next_id)).or_default() += c;
        }
        eq.0.retain(|_, c| *c != 0.0);
        equations.push(eq);
    }

    let solved = solve_linear(equations);
    ids.into_iter()
        .filter_map(|(name, id)| {
            let [x, y] = solved.get(&id)?;
            Some((name, (x.round() as i64, y.round() as i64)))
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<String> {
    let (x, y) = solve(input).get("SHOVEL").copied()?;
    Some(format!("{x},{y}"))
}

pub fn part_two(input: &str) -> Option<String> {
    let (x, y) = solve(input).get("X").copied()?;
    Some(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));
    }
}
