use std::collections::HashMap;
use std::collections::VecDeque;

advent_of_code::solution!(7);

#[derive(Clone, Copy, Debug)]
enum Op<'a> {
    Exact(&'a str, (i64, i64)),
    Offset(&'a str, &'a str, (i64, i64)),
    Between(&'a str, &'a str, &'a str),
    Noop,
}

impl<'a> Op<'a> {
    fn parse(s: &'a str) -> Self {
        if s.contains(" at ") {
            if let Some((name, coords)) = s.split_once(" is at ") {
                if let Some((x_str, y_str)) = coords.split_once(",") {
                    return Op::Exact(
                        name,
                        (
                            x_str.parse::<i64>().ok().unwrap(),
                            y_str.parse::<i64>().ok().unwrap(),
                        ),
                    );
                }
            }
        } else if s.contains(" from ") {
            if let Some((name, rest)) = s.split_once(" is ") {
                if let Some((coords, target)) = rest.split_once(" from ") {
                    if let Some((x_str, y_str)) = coords.split_once(",") {
                        return Op::Offset(
                            name,
                            target,
                            (
                                x_str.parse::<i64>().ok().unwrap(),
                                y_str.parse::<i64>().ok().unwrap(),
                            ),
                        );
                    }
                }
            }
        } else if s.contains(" between ") {
            if let Some((name, rest)) = s.split_once(" is between ") {
                if let Some((loc1, loc2)) = rest.split_once(" and ") {
                    return Op::Between(name, loc1, loc2);
                }
            }
        }

        Op::Noop

        //if let Ok(n) = s.parse() {
        //    return Op::Append(n);
        //}
        //match s.as_bytes().first() {
        //    Some(b'*') => s[1..].parse().map_or(Op::Noop, Op::Mul),
        //    Some(b'/') => s[1..].parse().map_or(Op::Noop, Op::Div),
        //    Some(b'o') => Op::Octal,
        //    Some(b'b') => Op::Backspace,
        //    _ => s
        //        .split_once("->")
        //        .map_or(Op::Noop, |(old, new)| Op::Replace(old, new)),
        //}
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let mut ops: VecDeque<Op> = input.lines().map(|line| Op::parse(line)).collect();
    let mut loc_positions = HashMap::new();

    //println!("ops: {:?}", ops);
    while let Some(item) = ops.pop_front() {
        let mut processed = false;
        match item {
            Op::Exact(name, (x, y)) => {
                loc_positions.insert(name, (x, y));
                processed = true;
            }
            Op::Offset(name, target, (x_offset, y_offset)) => {
                if let Some((x, y)) = loc_positions.get(target) {
                    loc_positions.insert(name, (x + x_offset, y + y_offset));
                    processed = true;
                }
            }
            Op::Between(name, loc1, loc2) => {
                if let Some((x1, y1)) = loc_positions.get(loc1) {
                    if let Some((x2, y2)) = loc_positions.get(loc2) {
                        loc_positions.insert(name, ((x1 + x2) / 2, (y1 + y2) / 2));
                        processed = true;
                    }
                }
            }
            Op::Noop => {}
        }

        if loc_positions.contains_key("SHOVEL") {
            break;
        }

        if !processed {
            ops.push_back(item);
        }
    }

    if let Some((x, y)) = loc_positions.get("SHOVEL") {
        return Some(format!("{},{}", x, y));
    }

    None
}

pub fn part_two(input: &str) -> Option<String> {
    None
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
