use std::collections::{HashMap, VecDeque};

advent_of_code::solution!(10);

const NO_PATH: usize = usize::MAX;

fn parse_regions(input: &str) -> Vec<Vec<Vec<char>>> {
    let mut regions = Vec::new();
    let mut current: Vec<Vec<char>> = Vec::new();

    for line in input.lines() {
        let line = line.trim_end();
        if line.is_empty() {
            if !current.is_empty() {
                regions.push(current);
                current = Vec::new();
            }
        } else {
            current.push(line.chars().collect());
        }
    }

    if !current.is_empty() {
        regions.push(current);
    }

    regions
}

fn is_open(x: usize, y: usize, map: &Vec<Vec<char>>) -> bool {
    y < map.len() && x < map[y].len() && map[y][x] != '#'
}

fn find_all(target: char, map: &Vec<Vec<char>>) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    for (y, row) in map.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == target {
                found.push((x, y));
            }
        }
    }
    found
}

fn distance_to_shelter(map: &Vec<Vec<char>>) -> Vec<Vec<usize>> {
    let mut distance: Vec<Vec<usize>> = map.iter().map(|row| vec![NO_PATH; row.len()]).collect();
    let mut queue = VecDeque::new();

    for (x, y) in find_all('S', map) {
        distance[y][x] = 0;
        queue.push_back((x, y));
    }

    while let Some((x, y)) = queue.pop_front() {
        let next_distance = distance[y][x] + 1;
        let mut neighbours = vec![(x + 1, y), (x, y + 1)];
        if x > 0 {
            neighbours.push((x - 1, y));
        }
        if y > 0 {
            neighbours.push((x, y - 1));
        }

        for (nx, ny) in neighbours {
            if is_open(nx, ny, map) && distance[ny][nx] == NO_PATH {
                distance[ny][nx] = next_distance;
                queue.push_back((nx, ny));
            }
        }
    }

    distance
}

fn region_instructions(map: &Vec<Vec<char>>) -> Option<usize> {
    let distance = distance_to_shelter(map);
    let mut total = 0;

    for (x, y) in find_all('@', map) {
        let steps = distance[y][x];
        if steps == NO_PATH {
            return None;
        }
        total += steps;
    }

    Some(total)
}

const MOVES: [(isize, isize); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)]; // U, D, L, R

struct Robot {
    next: Vec<[usize; 4]>,
    shelter: Vec<bool>,
}

impl Robot {
    fn new(start: (usize, usize), map: &Vec<Vec<char>>) -> Robot {
        let mut index: HashMap<(usize, usize), usize> = HashMap::new();
        let mut cells = vec![start];
        let mut queue = VecDeque::from([start]);
        index.insert(start, 0);

        while let Some((x, y)) = queue.pop_front() {
            for direction in MOVES {
                let next = step(x, y, direction, map);
                if !index.contains_key(&next) {
                    index.insert(next, cells.len());
                    cells.push(next);
                    queue.push_back(next);
                }
            }
        }

        let next = cells
            .iter()
            .map(|&(x, y)| MOVES.map(|direction| index[&step(x, y, direction, map)]))
            .collect();
        let shelter = cells.iter().map(|&(x, y)| map[y][x] == 'S').collect();

        Robot { next, shelter }
    }

    fn cell_count(&self) -> usize {
        self.next.len()
    }
}

fn step(x: usize, y: usize, (dx, dy): (isize, isize), map: &Vec<Vec<char>>) -> (usize, usize) {
    let nx = x as isize + dx;
    let ny = y as isize + dy;
    if nx < 0 || ny < 0 {
        return (x, y);
    }
    let (nx, ny) = (nx as usize, ny as usize);
    if is_open(nx, ny, map) {
        (nx, ny)
    } else {
        (x, y)
    }
}

struct PairTable {
    first: usize,
    second: usize,
    second_cells: usize,
    distance: Vec<usize>,
}

impl PairTable {
    fn new(first: usize, second: usize, robots: &Vec<Robot>) -> PairTable {
        let (a, b) = (&robots[first], &robots[second]);
        let (a_cells, b_cells) = (a.cell_count(), b.cell_count());
        let state = |i: usize, j: usize| i * b_cells + j;

        // Reverse edges: which pair states lead into each pair state.
        let mut previous: Vec<Vec<usize>> = vec![Vec::new(); a_cells * b_cells];
        for i in 0..a_cells {
            for j in 0..b_cells {
                for m in 0..MOVES.len() {
                    previous[state(a.next[i][m], b.next[j][m])].push(state(i, j));
                }
            }
        }

        let mut distance = vec![NO_PATH; a_cells * b_cells];
        let mut queue = VecDeque::new();
        for i in 0..a_cells {
            for j in 0..b_cells {
                if a.shelter[i] && b.shelter[j] {
                    distance[state(i, j)] = 0;
                    queue.push_back(state(i, j));
                }
            }
        }

        while let Some(current) = queue.pop_front() {
            for &before in &previous[current] {
                if distance[before] == NO_PATH {
                    distance[before] = distance[current] + 1;
                    queue.push_back(before);
                }
            }
        }

        PairTable {
            first,
            second,
            second_cells: b_cells,
            distance,
        }
    }

    fn lookup(&self, positions: &Vec<usize>) -> usize {
        self.distance[positions[self.first] * self.second_cells + positions[self.second]]
    }
}

fn estimate(positions: &Vec<usize>, robots: &Vec<Robot>, pairs: &Vec<PairTable>) -> usize {
    if robots.len() == 1 {
        return if robots[0].shelter[positions[0]] {
            0
        } else {
            1
        };
    }
    pairs
        .iter()
        .map(|pair| pair.lookup(positions))
        .max()
        .unwrap_or(0)
}

fn broadcast_instructions(map: &Vec<Vec<char>>) -> Option<usize> {
    let robots: Vec<Robot> = find_all('@', map)
        .into_iter()
        .map(|start| Robot::new(start, map))
        .collect();
    if robots.is_empty() {
        return Some(0);
    }

    let mut pairs = Vec::new();
    for first in 0..robots.len() {
        for second in first + 1..robots.len() {
            pairs.push(PairTable::new(first, second, &robots));
        }
    }

    let on_shelters = |positions: &Vec<usize>| {
        positions
            .iter()
            .zip(&robots)
            .all(|(&cell, robot)| robot.shelter[cell])
    };

    let start = vec![0; robots.len()];
    let start_estimate = estimate(&start, &robots, &pairs);
    if start_estimate == NO_PATH {
        return None;
    }

    let mut best: HashMap<Vec<usize>, usize> = HashMap::new();
    let mut buckets: Vec<Vec<(Vec<usize>, usize)>> = vec![Vec::new(); start_estimate + 1];
    best.insert(start.clone(), 0);
    buckets[start_estimate].push((start, 0));

    let mut f = 0;
    while f < buckets.len() {
        while let Some((positions, instructions)) = buckets[f].pop() {
            if best[&positions] < instructions {
                continue; // a shorter route here was already found
            }
            if on_shelters(&positions) {
                return Some(instructions);
            }

            for m in 0..MOVES.len() {
                let next: Vec<usize> = positions
                    .iter()
                    .zip(&robots)
                    .map(|(&cell, robot)| robot.next[cell][m])
                    .collect();
                let next_instructions = instructions + 1;

                if best
                    .get(&next)
                    .map_or(true, |&known| next_instructions < known)
                {
                    let remaining = estimate(&next, &robots, &pairs);
                    if remaining == NO_PATH {
                        continue;
                    }
                    best.insert(next.clone(), next_instructions);

                    let next_f = next_instructions + remaining;
                    if next_f >= buckets.len() {
                        buckets.resize(next_f + 1, Vec::new());
                    }
                    buckets[next_f].push((next, next_instructions));
                }
            }
        }
        f += 1;
    }

    None
}

pub fn part_one(input: &str) -> Option<usize> {
    let mut product = 1;

    for region in parse_regions(input) {
        product *= region_instructions(&region)?;
    }

    Some(product)
}

pub fn part_two(input: &str) -> Option<usize> {
    let mut product = 1;

    for region in parse_regions(input) {
        product *= broadcast_instructions(&region)?;
    }

    Some(product)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
