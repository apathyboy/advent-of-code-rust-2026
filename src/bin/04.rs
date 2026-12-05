advent_of_code::solution!(4);

const WILDCARD: u8 = b'?';

fn has_period(bytes: &[u8], period: usize) -> bool {
    (0..period).all(|i| {
        let mut expected = None;
        bytes[i..]
            .iter()
            .step_by(period)
            .filter(|&&b| b != WILDCARD)
            .all(|&b| *expected.get_or_insert(b) == b)
    })
}

fn find_cost(input: &str) -> Option<u64> {
    let bytes = input.as_bytes();
    let period = (1..bytes.len())
        .find(|&k| has_period(bytes, k))
        .unwrap_or(bytes.len());
    Some(period as u64)
}

pub fn part_one(input: &str) -> Option<u64> {
    input.lines().map(find_cost).sum()
}

pub fn part_two(input: &str) -> Option<u64> {
    let input2 = input.lines().collect::<Vec<_>>().join("");

    find_cost(&input2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_cost() {
        let result = find_cost("rgbrgbrgbr");
        assert_eq!(result, Some(3));

        let result = find_cost("o??v???y");
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_find_cost2() {
        let result = find_cost("og?");
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_find_cost3() {
        let result = find_cost("bo?r?g");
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
