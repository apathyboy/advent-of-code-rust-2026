advent_of_code::solution!(9);

fn is_left_facing(x: usize, y: usize, map: &Vec<Vec<char>>) -> bool {
    let val = map[y][x];
    val == '-' || val == '7' || val == 'J'
}

fn is_right_facing(x: usize, y: usize, map: &Vec<Vec<char>>) -> bool {
    let val = map[y][x];
    val == '-' || val == 'F' || val == 'L'
}

fn is_up_facing(x: usize, y: usize, map: &Vec<Vec<char>>) -> bool {
    let val = map[y][x];
    val == '|' || val == 'J' || val == 'L'
}

fn is_down_facing(x: usize, y: usize, map: &Vec<Vec<char>>) -> bool {
    let val = map[y][x];
    val == '|' || val == 'F' || val == '7'
}

fn is_damaged(x: usize, y: usize, map: &Vec<Vec<char>>) -> bool {
    let val = map[y][x];
    val == '.'
}

fn is_down_right_corner(x: usize, y: usize, length: usize, map: &Vec<Vec<char>>) -> bool {
    if x == length - 1 || y == length - 1 {
        return false;
    }

    if is_left_facing(x + 1, y, map) && is_up_facing(x, y + 1, map) {
        return true;
    }

    // Check that the position above does not point toward it and is not a damaged place
    if y > 0 && (is_down_facing(x, y - 1, map) || is_damaged(x, y - 1, map)) {
        return false;
    }

    // Check that the position left of this does not point toward it and is not a damaged place
    if x > 0 && (is_right_facing(x - 1, y, map) || is_damaged(x - 1, y, map)) {
        return false;
    }

    if is_left_facing(x + 1, y, map) && is_damaged(x, y + 1, map) {
        return true;
    }

    if is_up_facing(x, y + 1, map) && is_damaged(x + 1, y, map) {
        return true;
    }

    if is_damaged(x, y + 1, map) && is_damaged(x + 1, y, map) {
        return true;
    }

    false
}

fn is_down_left_corner(x: usize, y: usize, length: usize, map: &Vec<Vec<char>>) -> bool {
    if x == 0 || y == length - 1 {
        return false;
    }

    if is_right_facing(x - 1, y, map) && is_up_facing(x, y + 1, map) {
        return true;
    }

    // Check that the position above does not point toward it and is not a damaged place
    if y > 0 && (is_down_facing(x, y - 1, map) || is_damaged(x, y - 1, map)) {
        return false;
    }

    // Check that the position right of this does not point toward it and is not a damaged place
    if x < length - 1 && (is_left_facing(x + 1, y, map) || is_damaged(x + 1, y, map)) {
        return false;
    }

    if is_right_facing(x - 1, y, map) && is_damaged(x, y + 1, map) {
        return true;
    }

    if is_damaged(x - 1, y, map) && is_up_facing(x, y + 1, map) {
        return true;
    }

    if is_damaged(x - 1, y, map) && is_damaged(x, y + 1, map) {
        return true;
    }

    false
}

fn is_up_right_corner(x: usize, y: usize, length: usize, map: &Vec<Vec<char>>) -> bool {
    if x == length - 1 || y == 0 {
        return false;
    }

    if is_left_facing(x + 1, y, map) && is_down_facing(x, y - 1, map) {
        return true;
    }

    // Check that the position below does not point toward it and is not a damaged place
    if y < length - 1 && (is_up_facing(x, y + 1, map) || is_damaged(x, y + 1, map)) {
        return false;
    }

    // Check that the position left of this does not point toward it and is not a damaged place
    if x > 0 && (is_right_facing(x - 1, y, map) || is_damaged(x - 1, y, map)) {
        return false;
    }

    if is_left_facing(x + 1, y, map) && is_damaged(x, y - 1, map) {
        return true;
    }

    if is_damaged(x + 1, y, map) && is_down_facing(x, y - 1, map) {
        return true;
    }

    if is_damaged(x + 1, y, map) && is_damaged(x, y - 1, map) {
        return true;
    }

    false
}

fn is_up_left_corner(x: usize, y: usize, length: usize, map: &Vec<Vec<char>>) -> bool {
    if x == 0 || y == 0 {
        return false;
    }

    if is_right_facing(x - 1, y, map) && is_down_facing(x, y - 1, map) {
        return true;
    }

    // Check that the position below does not point toward it and is not a damaged place
    if y < length - 1 && (is_up_facing(x, y + 1, map) || is_damaged(x, y + 1, map)) {
        return false;
    }

    // Check that the position right of this does not point toward it and is not a damaged place
    if x < length - 1 && (is_left_facing(x + 1, y, map) || is_damaged(x + 1, y, map)) {
        return false;
    }

    if is_right_facing(x - 1, y, map) && is_damaged(x, y - 1, map) {
        return true;
    }

    if is_damaged(x - 1, y, map) && is_down_facing(x, y - 1, map) {
        return true;
    }

    if is_damaged(x - 1, y, map) && is_damaged(x, y - 1, map) {
        return true;
    }

    false
}

fn is_horizontal(x: usize, y: usize, length: usize, map: &Vec<Vec<char>>) -> bool {
    if x == 0 || x == length - 1 {
        return false;
    }

    if is_right_facing(x - 1, y, map) && is_left_facing(x + 1, y, map) {
        return true;
    }

    // Check that the position below does not point toward it and is not a damaged place
    if y < length - 1 && (is_up_facing(x, y + 1, map) || is_damaged(x, y + 1, map)) {
        return false;
    }

    // Check that the position above does not point toward it and is not a damaged place
    if y > 0 && (is_down_facing(x, y - 1, map) || is_damaged(x, y - 1, map)) {
        return false;
    }

    if is_damaged(x - 1, y, map) && is_left_facing(x + 1, y, map) {
        return true;
    }

    if is_right_facing(x - 1, y, map) && is_damaged(x + 1, y, map) {
        return true;
    }

    if is_damaged(x - 1, y, map) && is_damaged(x + 1, y, map) {
        return true;
    }

    false
}

fn is_vertical(x: usize, y: usize, length: usize, map: &Vec<Vec<char>>) -> bool {
    if y == 0 || y == length - 1 {
        return false;
    }

    if is_up_facing(x, y + 1, map) && is_down_facing(x, y - 1, map) {
        return true;
    }

    // Check that the position right of this does not point toward it and is not a damaged place
    if x < length - 1 && (is_left_facing(x + 1, y, map) || is_damaged(x + 1, y, map)) {
        return false;
    }

    // Check that the position left of this does not point toward it and is not a damaged place
    if x > 0 && (is_right_facing(x - 1, y, map) || is_damaged(x - 1, y, map)) {
        return false;
    }

    if is_damaged(x, y - 1, map) && is_up_facing(x, y + 1, map) {
        return true;
    }

    if is_down_facing(x, y - 1, map) && is_damaged(x, y + 1, map) {
        return true;
    }

    if is_damaged(x, y - 1, map) && is_damaged(x, y - 1, map) {
        return true;
    }

    false
}

fn print_map(map: &Vec<Vec<char>>) {
    for line in map {
        println!("{}", line.iter().collect::<String>());
    }

    println!();
}

fn calculate_position_factor(x: usize, y: usize) -> usize {
    1 + y + (x * 1000)
}

fn calculate_print_time(map: &Vec<Vec<char>>) -> usize {
    let map_length = map.len();
    let mut print_time = 0;
    for y in 0..map_length {
        for x in 0..map_length {
            let trace_print_time = trace_print_time(map[y][x]);
            let position_factor = calculate_position_factor(x, y);

            print_time += trace_print_time * position_factor;
        }
    }

    print_time
}

fn trace_print_time(trace: char) -> usize {
    match trace {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        _ => 0,
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut map: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let map_length = map.len();

    loop {
        let mut filled = false;

        for x in 0..map_length {
            for y in 0..map_length {
                if map[y][x] == '.' {
                    if is_down_right_corner(x, y, map_length, &map) {
                        map[y][x] = 'F';
                        filled = true;
                    } else if is_down_left_corner(x, y, map_length, &map) {
                        map[y][x] = '7';
                        filled = true;
                    } else if is_up_right_corner(x, y, map_length, &map) {
                        map[y][x] = 'L';
                        filled = true;
                    } else if is_up_left_corner(x, y, map_length, &map) {
                        map[y][x] = 'J';
                        filled = true;
                    } else if is_horizontal(x, y, map_length, &map) {
                        map[y][x] = '-';
                        filled = true;
                    } else if is_vertical(x, y, map_length, &map) {
                        map[y][x] = '|';
                        filled = true;
                    }
                }
            }
        }

        if !filled {
            break;
        }
    }

    //print_map(&map);

    Some(calculate_print_time(&map))
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_position_factor() {
        let result = calculate_position_factor(2, 25);
        assert_eq!(result, 2026);
    }

    #[test]
    fn test_print_time_calculation() {
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        let map: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
        let result = calculate_print_time(&map);
        assert_eq!(result, 50104);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));

        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
