advent_of_code::solution!(8);

fn byte_at(seed: &[u8], mut p: u64) -> u8 {
    let seed_len = seed.len() as u64;
    while p >= seed_len {
        // Step n adds n bytes starting at seed_len + n(n-1)/2. Find that step.
        let q = p - seed_len;
        let n = (1 + (1 + 8 * q).isqrt()) / 2;
        let i = q - n * (n - 1) / 2;
        // Step n's block is data[n-1 .. 2n-1] reversed, so its i-th byte is data[2n-2-i].
        p = 2 * n - 2 - i;
    }
    seed[p as usize]
}

pub fn part_one(input: &str) -> Option<String> {
    let mut values = input
        .lines()
        .map(|line| line.split_once(": ").map(|(_, value)| value));
    let seed = values.next()??.as_bytes();
    let start: u64 = values.next()??.parse().ok()?;
    let len: u64 = values.next()??.parse().ok()?;

    let password: Vec<u8> = (start - 1..start - 1 + len)
        .map(|p| byte_at(seed, p))
        .collect();
    String::from_utf8(password).ok()
}

pub fn part_two(input: &str) -> Option<String> {
    let mut values = input
        .lines()
        .map(|line| line.split_once(": ").map(|(_, value)| value));
    let seed = values.next()??.as_bytes();
    let start: u64 = values.next()??.parse().ok()?;
    let len: u64 = values.next()??.parse().ok()?;

    let password: Vec<u8> = (start + 100000000000000 - 1..start + 100000000000000 - 1 + len)
        .map(|p| byte_at(seed, p))
        .collect();
    String::from_utf8(password).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
