advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {

    let mut tree_positions: Vec<(u32, u32)> = Vec::new();
    let height = input.lines().count() as u32;

    for (y, line) in input.lines().enumerate() {
        for i in 0..line.len() {
            if line.chars().nth(i) == Some('#') {
                tree_positions.push((i as u32, y as u32));
            }
        }
    }

    let mut counter = 0;

    for (x, y) in &tree_positions {
        for i in 1..height-*y {

            match tree_positions.contains(&(*x, *y+i)) && tree_positions.contains(&(*x+i, *y+i))  && tree_positions.contains(&(*x+i, *y)) {
                true => {
                    counter += 1;
                }
                false => (),
            }
        }
    }

    Some(counter)
}

pub fn part_two(input: &str) -> Option<u64> {
    /*
    same as part_one but the square check needs to account for rotated squares as well
    */
    let mut tree_positions: Vec<(i32, i32)> = Vec::new();
    let height = input.lines().count() as i32 * 2;

    for (y, line) in input.lines().enumerate() {
        for i in 0..line.len() {
            if line.chars().nth(i) == Some('#') {
                tree_positions.push((i as i32, y as i32));
            }
        }
    }

    let mut counter = 0;

    for (x, y) in &tree_positions {
        //println!("Checking for squares with top left corner at ({}, {})", x, y);
        for i in 1..height-*y {
            for offset in 0..(height-*y) {
                if offset > i - 1{
                    break;
                }
                //println!("Checking for square with side length {} and offset {}", i, offset);
                //println!("Checking for square with corners at ({}, {}), ({}, {}), ({}, {})", *x - offset, *y+i - offset, *x+i - offset * 2, *y+i , *x+i - offset, *y + offset);
                match tree_positions.contains(&(*x - offset, *y+i - offset)) && tree_positions.contains(&(*x+i - offset * 2, *y+i))  && tree_positions.contains(&(*x+i - offset, *y + offset)) {
                    true => {
                        //println!("Found square with corners at ({}, {}), ({}, {}), ({}, {})", *x - offset, *y+i - offset, *x+i - offset * 2, *y+i , *x+i - offset, *y + offset);
                        counter += 1;
                    }
                    false => (),
                }
            }
        }
    }

    Some(counter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&&advent_of_code::template::read_file_part("examples", DAY, 4));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_2() {
        let result = part_two(&&advent_of_code::template::read_file_part("examples", DAY, 5));
        assert_eq!(result, Some(6));
    }
}
