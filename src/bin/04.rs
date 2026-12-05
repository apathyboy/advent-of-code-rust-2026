use itertools::Itertools;
use std::collections::HashSet;

advent_of_code::solution!(4);

fn find_cost2(input: &str) -> Option<u64> {
    for chunk_size in 1..input.len() {
        let mut found = true;
        let chunks = input.as_bytes().chunks(chunk_size).collect_vec();

        for n in 0..chunk_size {
            let unique_nth: HashSet<char> = chunks
                .iter()
                .filter_map(|chunk| chunk.get(n).copied())
                .map(|b| b as char)
                .collect();

            if unique_nth.len() != 1 && !(unique_nth.contains(&'?') && unique_nth.len() <= 2) {
                found = false;
                break;
            }
        }

        if found {
            return Some(chunk_size as u64);
        }
    }

    Some(input.len() as u64)
}

pub fn part_one(input: &str) -> Option<u64> {
    input.lines().map(find_cost2).sum()
}

pub fn part_two(input: &str) -> Option<u64> {
    let input2 = input.lines().collect::<Vec<_>>().join("");

    find_cost2(&input2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_cost() {
        let result = find_cost2("rgbrgbrgbr");
        assert_eq!(result, Some(3));

        let result = find_cost2("o??v???y");
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_find_cost2() {
        let result = find_cost2("og?");
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_find_cost3() {
        let result = find_cost2("bo?r?g");
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
