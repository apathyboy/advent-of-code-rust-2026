use std::collections::VecDeque;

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

    if is_damaged(x, y - 1, map) && is_damaged(x, y + 1, map) {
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

fn fill_damaged(map: &mut Vec<Vec<char>>) {
    let map_length = map.len();

    loop {
        let mut filled = false;

        for x in 0..map_length {
            for y in 0..map_length {
                if map[y][x] == '.' {
                    if is_down_right_corner(x, y, map_length, map) {
                        map[y][x] = 'F';
                        filled = true;
                    } else if is_down_left_corner(x, y, map_length, map) {
                        map[y][x] = '7';
                        filled = true;
                    } else if is_up_right_corner(x, y, map_length, map) {
                        map[y][x] = 'L';
                        filled = true;
                    } else if is_up_left_corner(x, y, map_length, map) {
                        map[y][x] = 'J';
                        filled = true;
                    } else if is_horizontal(x, y, map_length, map) {
                        map[y][x] = '-';
                        filled = true;
                    } else if is_vertical(x, y, map_length, map) {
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
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Edge {
    Unknown,
    Yes,
    No,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

fn trace_sides(trace: char) -> Option<[Dir; 2]> {
    match trace {
        '|' => Some([Dir::Up, Dir::Down]),
        '-' => Some([Dir::Left, Dir::Right]),
        'F' => Some([Dir::Right, Dir::Down]),
        '7' => Some([Dir::Left, Dir::Down]),
        'L' => Some([Dir::Right, Dir::Up]),
        'J' => Some([Dir::Left, Dir::Up]),
        _ => None,
    }
}

fn trace_from_sides(a: Dir, b: Dir) -> char {
    for trace in ['|', '-', 'F', '7', 'L', 'J'] {
        let sides = trace_sides(trace).unwrap();
        if sides.contains(&a) && sides.contains(&b) && a != b {
            return trace;
        }
    }
    unreachable!("a cell always has two different sides");
}

type Step = Result<bool, ()>;

#[derive(Clone)]
struct Board {
    width: usize,
    height: usize,
    horiz: Vec<Vec<Edge>>,
    vert: Vec<Vec<Edge>>,
    blocked: Vec<Vec<bool>>,
    parent: Vec<usize>,
    yes_edges: usize,
    circuit_cells: usize,
}

impl Board {
    fn from_map(map: &Vec<Vec<char>>) -> Result<Board, ()> {
        let height = map.len();
        let width = map[0].len();
        let blocked: Vec<Vec<bool>> = map
            .iter()
            .map(|row| row.iter().map(|&c| c == '#').collect())
            .collect();
        let circuit_cells = blocked.iter().flatten().filter(|&&b| !b).count();

        let mut board = Board {
            width,
            height,
            horiz: vec![vec![Edge::Unknown; width.saturating_sub(1)]; height],
            vert: vec![vec![Edge::Unknown; width]; height.saturating_sub(1)],
            blocked,
            parent: (0..width * height).collect(),
            yes_edges: 0,
            circuit_cells,
        };

        for y in 0..height {
            for x in 0..width {
                if board.blocked[y][x] {
                    for d in DIRS {
                        board.set(x, y, d, Edge::No)?;
                    }
                } else if let Some(sides) = trace_sides(map[y][x]) {
                    for d in DIRS {
                        let value = if sides.contains(&d) {
                            Edge::Yes
                        } else {
                            Edge::No
                        };
                        board.set(x, y, d, value)?;
                    }
                }
            }
        }

        Ok(board)
    }

    fn neighbour(&self, x: usize, y: usize, d: Dir) -> Option<(usize, usize)> {
        match d {
            Dir::Up if y > 0 => Some((x, y - 1)),
            Dir::Down if y + 1 < self.height => Some((x, y + 1)),
            Dir::Left if x > 0 => Some((x - 1, y)),
            Dir::Right if x + 1 < self.width => Some((x + 1, y)),
            _ => None,
        }
    }

    fn get(&self, x: usize, y: usize, d: Dir) -> Edge {
        match d {
            Dir::Right if x + 1 < self.width => self.horiz[y][x],
            Dir::Left if x > 0 => self.horiz[y][x - 1],
            Dir::Down if y + 1 < self.height => self.vert[y][x],
            Dir::Up if y > 0 => self.vert[y - 1][x],
            _ => Edge::No, // off the grid
        }
    }

    fn find(&mut self, cell: usize) -> usize {
        let mut root = cell;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        let mut cell = cell;
        while self.parent[cell] != root {
            let next = self.parent[cell];
            self.parent[cell] = root;
            cell = next;
        }
        root
    }

    fn set(&mut self, x: usize, y: usize, d: Dir, value: Edge) -> Step {
        let Some((nx, ny)) = self.neighbour(x, y, d) else {
            // The border can only ever be No.
            return if value == Edge::No {
                Ok(false)
            } else {
                Err(())
            };
        };

        let current = self.get(x, y, d);
        if current == value {
            return Ok(false);
        }
        if current != Edge::Unknown {
            return Err(());
        }

        if value == Edge::Yes {
            let a = self.find(y * self.width + x);
            let b = self.find(ny * self.width + nx);
            if a == b {
                if self.yes_edges + 1 != self.circuit_cells {
                    return Err(());
                }
            } else {
                self.parent[a] = b;
            }
            self.yes_edges += 1;
        }

        match d {
            Dir::Right => self.horiz[y][x] = value,
            Dir::Left => self.horiz[y][x - 1] = value,
            Dir::Down => self.vert[y][x] = value,
            Dir::Up => self.vert[y - 1][x] = value,
        }
        Ok(true)
    }

    fn check_cell(&mut self, x: usize, y: usize) -> Step {
        if self.blocked[y][x] {
            return Ok(false);
        }

        let yes = DIRS
            .iter()
            .filter(|&&d| self.get(x, y, d) == Edge::Yes)
            .count();
        let unknown = DIRS
            .iter()
            .filter(|&&d| self.get(x, y, d) == Edge::Unknown)
            .count();

        if yes > 2 || yes + unknown < 2 {
            return Err(());
        }

        let fill = if yes == 2 {
            Edge::No
        } else if yes + unknown == 2 {
            Edge::Yes
        } else {
            return Ok(false);
        };

        let mut changed = false;
        for d in DIRS {
            if self.get(x, y, d) == Edge::Unknown {
                changed |= self.set(x, y, d, fill)?;
            }
        }
        Ok(changed)
    }

    fn propagate(&mut self) -> Result<(), ()> {
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
        for y in 0..self.height {
            for x in 0..self.width {
                queue.push_back((x, y));
            }
        }

        while let Some((x, y)) = queue.pop_front() {
            if self.check_cell(x, y)? {
                for d in DIRS {
                    if let Some(next) = self.neighbour(x, y, d) {
                        queue.push_back(next);
                    }
                }
            }
        }
        Ok(())
    }

    fn pick_edge(&self) -> Option<(usize, usize, Dir)> {
        let mut best: Option<(usize, usize, usize, Dir)> = None;
        for y in 0..self.height {
            for x in 0..self.width {
                let unknown: Vec<Dir> = DIRS
                    .iter()
                    .copied()
                    .filter(|&d| self.get(x, y, d) == Edge::Unknown)
                    .collect();
                if let Some(&d) = unknown.first() {
                    if best.map_or(true, |(_, _, count, _)| unknown.len() < count) {
                        best = Some((x, y, unknown.len(), d));
                    }
                }
            }
        }
        best.map(|(x, y, _, d)| (x, y, d))
    }

    fn to_map(&self) -> Vec<Vec<char>> {
        let mut map = vec![vec!['#'; self.width]; self.height];
        for y in 0..self.height {
            for x in 0..self.width {
                if self.blocked[y][x] {
                    continue;
                }
                let sides: Vec<Dir> = DIRS
                    .iter()
                    .copied()
                    .filter(|&d| self.get(x, y, d) == Edge::Yes)
                    .collect();
                map[y][x] = trace_from_sides(sides[0], sides[1]);
            }
        }
        map
    }
}

fn solve(mut board: Board) -> Option<Board> {
    board.propagate().ok()?;

    let Some((x, y, d)) = board.pick_edge() else {
        return Some(board);
    };

    for guess in [Edge::Yes, Edge::No] {
        let mut attempt = board.clone();
        if attempt.set(x, y, d, guess).is_ok() {
            if let Some(solved) = solve(attempt) {
                return Some(solved);
            }
        }
    }
    None
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut map: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    fill_damaged(&mut map);
    //print_map(&map);

    Some(calculate_print_time(&map))
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut map: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    fill_damaged(&mut map);

    let board = Board::from_map(&map).ok()?;
    let solved = solve(board)?;
    let circuit = solved.to_map();

    //print_map(&circuit);

    Some(calculate_print_time(&circuit))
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
        assert_eq!(result, Some(662985));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(2663193));
    }
}
