use std::collections::HashSet;

advent_of_code::solution!(5);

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

fn calculate(input1: u64, operation: &str) -> Option<u64> {
    let mut val1 = input1;

    if let Some(val2) = operation.parse::<u64>().ok() {
        val1 = (10 * val1) + val2;
    } else if operation.starts_with('*') {
        if let Some(val2) = operation
            .strip_prefix('*')
            .and_then(|rest| rest.parse::<u64>().ok())
        {
            val1 = val1 * val2;
        }
    } else if operation.starts_with('/') {
        if let Some(val2) = operation
            .strip_prefix('/')
            .and_then(|rest| rest.parse::<u64>().ok())
        {
            val1 = val1 / val2;
        }
    } else if operation.starts_with('o') {
        val1 = to_octal_digits(val1);
    } else if operation.starts_with('b') {
        let mut str_val1 = val1.to_string();

        if str_val1.len() == 1 {
            val1 = 0;
        } else {
            let _ = str_val1.pop();
            val1 = str_val1.parse::<u64>().ok()?;
        }
    } else if operation.contains("->") {
        let (old, new) = operation.split_once("->")?;
        let str_val1 = val1.to_string();
        let new_val1 = str_val1.replace(old, new);

        val1 = new_val1.parse::<u64>().ok()?;
    }

    Some(val1)
}

pub fn part_one(input: &str) -> Option<u64> {
    let slices: Vec<&str> = input
        .split('[')
        .skip(1) // Ignore text before the first '['
        .filter_map(|s| s.split_once(']').map(|(inside, _)| inside))
        .collect();

    let mut reachables: HashSet<u64> = HashSet::new();

    // 1-element permutations
    for &a in &slices {
        if let Some(val) = a.parse::<u64>().ok() {
            reachables.insert(val);
        } else if a.contains("->") {
            let (old, new) = a.split_once("->")?;

            if old == "0" {
                if let Some(val1) = new.parse::<u64>().ok() {
                    reachables.insert(val1);
                }
            }
        }
    }

    // 2-element permutations
    for &a in &slices {
        for &b in &slices {
            if let Some(val1) = a.parse::<u64>().ok() {
                if let Some(val2) = calculate(val1, b) {
                    reachables.insert(val2);
                }
            } else if a.contains("->") {
                let (old, new) = a.split_once("->")?;

                if old == "0" {
                    if let Some(val1) = new.parse::<u64>().ok() {
                        if let Some(val2) = calculate(val1, b) {
                            reachables.insert(val2);
                        }
                    }
                }
            }
        }
    }

    // 3-element permutations
    for &a in &slices {
        for &b in &slices {
            for &c in &slices {
                if let Some(val1) = a.parse::<u64>().ok() {
                    if let Some(val2) = calculate(val1, b) {
                        if let Some(val3) = calculate(val2, c) {
                            reachables.insert(val3);
                        }
                    }
                } else if a.contains("->") {
                    let (old, new) = a.split_once("->")?;

                    if old == "0" {
                        if let Some(val1) = new.parse::<u64>().ok() {
                            if let Some(val2) = calculate(val1, b) {
                                if let Some(val3) = calculate(val2, c) {
                                    reachables.insert(val3);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Some(reachables.iter().sum())
}

pub fn part_two(_input: &str) -> Option<u64> {
    None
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
