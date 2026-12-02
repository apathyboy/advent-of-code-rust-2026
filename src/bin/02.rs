advent_of_code::solution!(2);

#[inline]
const fn ring_index(b: u8) -> Option<u8> {
    match b {
        b'r' => Some(0),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        _ => None,
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let total = input
        .bytes()
        .map(ring_index)
        .scan(ring_index(b'r'), |prev, cur| {
            let step = match (*prev, cur) {
                (Some(f), Some(t)) => u64::from((t + 5 - f) % 6 + 1),
                _ => 0,
            };
            *prev = cur;
            Some(step)
        })
        .sum();
    Some(total)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = [0u64; 6];
    for i in input.bytes().filter_map(ring_index) {
        counts[usize::from(i)] += 1;
    }

    let total: u64 = counts.iter().sum();

    // The greedy walk goes backwards round the ring from 'r' (r → v → b → g → y → o).
    // It finishes on the remaining colour that is furthest back, which is the
    // lowest non-zero index. Every backward step costs 1 off the maximum of 6 per move.
    let backtrack = (1..6).find(|&i| counts[i] > 0).map_or(0, |i| 6 - i as u64);

    Some(6 * total - backtrack)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(result, Some(32));
    }
}
