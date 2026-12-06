use std::collections::HashMap;
use std::collections::HashSet;

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<String> {
    let nums = input
        .lines()
        .map(|line| {
            let mut connections = HashSet::new();
            if let Some((left, right)) = line.split_once('-') {
                let right = right.split(',');
                for u in right {
                    connections.insert((left, u));
                    connections.insert((u, left));
                }
            }
            connections
        })
        .flatten()
        .collect::<Vec<_>>();

    let mut counts = HashMap::new();

    for num in nums {
        *counts.entry(num.0).or_insert(0) += 1;
        *counts.entry(num.1).or_insert(0) += 1;
    }

    if let Some((&most_frequent, &_)) = counts.iter().max_by_key(|&(_, count)| count) {
        return Some(most_frequent.to_string());
    }

    None
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("6".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
