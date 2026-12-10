advent_of_code::solution!(9);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

use Dir::*;

const DIRS: [Dir; 4] = [Up, Down, Left, Right];

impl Dir {
    const fn bit(self) -> u8 {
        1 << self as u8
    }

    fn opposite(self) -> Dir {
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }
}

const PIECES: [(u8, u8); 6] = [
    (b'F', Right.bit() | Down.bit()),
    (b'7', Left.bit() | Down.bit()),
    (b'L', Right.bit() | Up.bit()),
    (b'J', Left.bit() | Up.bit()),
    (b'-', Left.bit() | Right.bit()),
    (b'|', Up.bit() | Down.bit()),
];

fn connections(c: u8) -> u8 {
    PIECES
        .iter()
        .find(|&&(p, _)| p == c)
        .map_or(0, |&(_, sides)| sides)
}

fn piece_with(sides: u8) -> Option<u8> {
    PIECES.iter().find(|&&(_, s)| s == sides).map(|&(p, _)| p)
}

fn step(size: usize, cell: usize, d: Dir) -> Option<usize> {
    let (x, y) = (cell % size, cell / size);
    match d {
        Up if y > 0 => Some(cell - size),
        Down if y + 1 < size => Some(cell + size),
        Left if x > 0 => Some(cell - 1),
        Right if x + 1 < size => Some(cell + 1),
        _ => None,
    }
}

fn parse(input: &str) -> (Vec<u8>, usize) {
    let lines: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let size = lines.len();
    let cells = lines
        .iter()
        .flat_map(|line| &line[..size])
        .copied()
        .collect();
    (cells, size)
}

fn position_factor(x: usize, y: usize) -> usize {
    1 + y + 1000 * x
}

fn print_time(cells: &[u8], size: usize) -> usize {
    cells
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            let weight = match c {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0,
            };
            weight * position_factor(i % size, i / size)
        })
        .sum()
}

fn repair(cells: &[u8], size: usize, cell: usize) -> Option<u8> {
    let (mut points, mut damaged) = (0, 0);
    for d in DIRS {
        match step(size, cell, d).map(|n| cells[n]) {
            Some(b'.') => damaged |= d.bit(),
            Some(c) if connections(c) & d.opposite().bit() != 0 => points |= d.bit(),
            _ => {}
        }
    }
    let open = points | damaged;

    PIECES
        .iter()
        .find(|&&(_, s)| points & s == s || (open & s == s && open & !s == 0))
        .map(|&(piece, _)| piece)
}

fn fill_damaged(cells: &mut [u8], size: usize) {
    let mut damaged: Vec<usize> = (0..size)
        .flat_map(|x| (0..size).map(move |y| y * size + x))
        .filter(|&cell| cells[cell] == b'.')
        .collect();

    loop {
        let before = damaged.len();
        damaged.retain(|&cell| match repair(cells, size, cell) {
            Some(piece) => {
                cells[cell] = piece;
                false
            }
            None => true,
        });
        if damaged.len() == before {
            break;
        }
    }
}

pub fn part_one(input: &str) -> Option<usize> {
    let (mut cells, size) = parse(input);
    fill_damaged(&mut cells, size);
    Some(print_time(&cells, size))
}

// ---------------------------------------------------------------- part two

#[derive(Clone, Copy, PartialEq, Debug)]
enum Edge {
    Unknown,
    Yes,
    No,
}

struct Contradiction;

#[derive(Clone)]
struct Board {
    size: usize,
    right: Vec<Edge>,
    down: Vec<Edge>,
    blocked: Vec<bool>,
    parent: Vec<usize>,
    yes_edges: usize,
    circuit_cells: usize,
}

impl Board {
    fn new(cells: &[u8], size: usize) -> Result<Board, Contradiction> {
        let blocked: Vec<bool> = cells.iter().map(|&c| c == b'#').collect();
        let mut board = Board {
            size,
            right: vec![Edge::Unknown; cells.len()],
            down: vec![Edge::Unknown; cells.len()],
            circuit_cells: blocked.iter().filter(|&&b| !b).count(),
            blocked,
            parent: (0..cells.len()).collect(),
            yes_edges: 0,
        };

        for (cell, &c) in cells.iter().enumerate() {
            let known = if board.blocked[cell] {
                Some(0)
            } else {
                Some(connections(c)).filter(|&sides| sides != 0)
            };
            if let Some(sides) = known {
                for d in DIRS {
                    let value = if sides & d.bit() != 0 {
                        Edge::Yes
                    } else {
                        Edge::No
                    };
                    board.set(cell, d, value)?;
                }
            }
        }
        Ok(board)
    }

    fn slot(&self, cell: usize, d: Dir) -> Option<(bool, usize)> {
        let other = step(self.size, cell, d)?;
        Some((matches!(d, Up | Down), cell.min(other)))
    }

    fn get(&self, cell: usize, d: Dir) -> Edge {
        match self.slot(cell, d) {
            Some((false, i)) => self.right[i],
            Some((true, i)) => self.down[i],
            None => Edge::No,
        }
    }

    fn find(&mut self, cell: usize) -> usize {
        let mut root = cell;
        while self.parent[root] != root {
            root = self.parent[root];
        }
        let mut cell = cell;
        while self.parent[cell] != root {
            cell = std::mem::replace(&mut self.parent[cell], root);
        }
        root
    }

    fn set(&mut self, cell: usize, d: Dir, value: Edge) -> Result<bool, Contradiction> {
        let Some((vertical, i)) = self.slot(cell, d) else {
            return if value == Edge::No {
                Ok(false)
            } else {
                Err(Contradiction)
            };
        };

        let current = self.get(cell, d);
        if current == value {
            return Ok(false);
        }
        if current != Edge::Unknown {
            return Err(Contradiction);
        }

        if value == Edge::Yes {
            let other = step(self.size, cell, d).expect("slot exists, so the neighbour does");
            let (a, b) = (self.find(cell), self.find(other));
            if a != b {
                self.parent[a] = b;
            } else if self.yes_edges + 1 != self.circuit_cells {
                return Err(Contradiction);
            }
            self.yes_edges += 1;
        }

        if vertical {
            self.down[i] = value;
        } else {
            self.right[i] = value;
        }
        Ok(true)
    }

    fn check_cell(&mut self, cell: usize) -> Result<bool, Contradiction> {
        if self.blocked[cell] {
            return Ok(false);
        }

        let count = |e| DIRS.iter().filter(|&&d| self.get(cell, d) == e).count();
        let (yes, unknown) = (count(Edge::Yes), count(Edge::Unknown));
        if yes > 2 || yes + unknown < 2 {
            return Err(Contradiction);
        }

        let fill = match (yes, yes + unknown) {
            (2, _) => Edge::No,
            (_, 2) => Edge::Yes,
            _ => return Ok(false),
        };

        let mut changed = false;
        for d in DIRS {
            if self.get(cell, d) == Edge::Unknown {
                changed |= self.set(cell, d, fill)?;
            }
        }
        Ok(changed)
    }

    fn propagate(&mut self, mut queue: Vec<usize>) -> Result<(), Contradiction> {
        while let Some(cell) = queue.pop() {
            if self.check_cell(cell)? {
                queue.extend(DIRS.iter().filter_map(|&d| step(self.size, cell, d)));
            }
        }
        Ok(())
    }

    fn pick_edge(&self) -> Option<(usize, Dir)> {
        let mut best: Option<(usize, usize, Dir)> = None;
        for cell in 0..self.blocked.len() {
            let mut unknown = DIRS.iter().filter(|&&d| self.get(cell, d) == Edge::Unknown);
            let Some(&first) = unknown.next() else {
                continue;
            };
            let count = 1 + unknown.count();
            if best.map_or(true, |(_, best_count, _)| count < best_count) {
                best = Some((cell, count, first));
            }
        }
        best.map(|(cell, _, d)| (cell, d))
    }

    fn to_cells(&self) -> Vec<u8> {
        (0..self.blocked.len())
            .map(|cell| {
                if self.blocked[cell] {
                    return b'#';
                }
                let yes = DIRS
                    .iter()
                    .filter(|&&d| self.get(cell, d) == Edge::Yes)
                    .fold(0, |sides, d| sides | d.bit());
                piece_with(yes).expect("a solved cell has exactly two Yes edges")
            })
            .collect()
    }
}

fn solve(mut board: Board, queue: Vec<usize>) -> Option<Board> {
    board.propagate(queue).ok()?;

    let Some((cell, d)) = board.pick_edge() else {
        return Some(board);
    };
    let other = step(board.size, cell, d)?;

    for guess in [Edge::Yes, Edge::No] {
        let mut attempt = board.clone();
        if attempt.set(cell, d, guess).is_ok() {
            if let Some(solved) = solve(attempt, vec![cell, other]) {
                return Some(solved);
            }
        }
    }
    None
}

pub fn part_two(input: &str) -> Option<usize> {
    let (mut cells, size) = parse(input);
    fill_damaged(&mut cells, size);

    let board = Board::new(&cells, size).ok()?;
    let solved = solve(board, (0..cells.len()).collect())?;
    Some(print_time(&solved.to_cells(), size))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_position_factor() {
        assert_eq!(position_factor(2, 25), 2026);
    }

    #[test]
    fn test_print_time_calculation() {
        let input = &advent_of_code::template::read_file_part("examples", DAY, 2);
        let (cells, size) = parse(input);
        assert_eq!(print_time(&cells, size), 50104);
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
