advent_of_code::solution!(3);

struct Forest {
    grid: Vec<bool>,
    width: usize,
    height: usize,
    trees: Vec<(usize, usize)>,
}

impl Forest {
    fn parse(input: &str) -> Self {
        let width = input.lines().map(str::len).max().unwrap_or(0);
        let height = input.lines().count();

        let mut grid = vec![false; width * height];
        let mut trees = Vec::new();
        for (y, line) in input.lines().enumerate() {
            for (x, _) in line.bytes().enumerate().filter(|&(_, b)| b == b'#') {
                grid[y * width + x] = true;
                trees.push((x, y));
            }
        }
        Self { grid, width, height, trees }
    }

    #[inline]
    fn is_tree(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height && self.grid[y * self.width + x]
    }

    #[inline]
    fn is_tree_at(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && self.is_tree(x as usize, y as usize)
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let forest = Forest::parse(input);

    let mut count = 0;
    for &(x, y) in &forest.trees {
        // The square can't extend past the right or bottom edge.
        let max_side = (forest.width - x).min(forest.height - y);
        for s in 1..max_side {
            if forest.is_tree(x + s, y)
                && forest.is_tree(x, y + s)
                && forest.is_tree(x + s, y + s)
            {
                count += 1;
            }
        }
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let forest = Forest::parse(input);
    let trees = &forest.trees;

    // Each square is counted once: A is its top corner (leftmost on a tie) and
    // B = A + (dx, dy) with dx >= 1, dy >= 0. Rotating that side by 90° gives the
    // other two corners: A + (-dy, dx) and B + (-dy, dx).
    // `trees` is in reading order, so every B after A already has dy >= 0.
    let mut count = 0;
    for (i, &(ax, ay)) in trees.iter().enumerate() {
        let (ax, ay) = (ax as i32, ay as i32);
        for &(bx, by) in &trees[i + 1..] {
            let (bx, by) = (bx as i32, by as i32);
            let (dx, dy) = (bx - ax, by - ay);
            if dx >= 1
                && forest.is_tree_at(ax - dy, ay + dx)
                && forest.is_tree_at(bx - dy, by + dx)
            {
                count += 1;
            }
        }
    }

    Some(count)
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
