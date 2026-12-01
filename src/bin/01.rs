use itertools::Itertools;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .lines()
            .map(|line| line.trim().parse::<u64>().unwrap())
            .counts()
            .into_iter()
            .k_largest_by_key(3, |&(_, count)| count)
            .map(|(num, _)| num)
            .product::<u64>(),
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(
        input
            .lines()
            .map(|line| line.trim().parse::<u64>().unwrap())
            .counts()
            .into_iter()
            .k_smallest_by_key(3, |&(_, count)| count)
            .map(|(num, _)| num)
            .product::<u64>(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
