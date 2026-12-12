advent_of_code::solution!(12, 1);

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::rc::Rc;

const INF: u64 = u64::MAX;
const EXPANSIONS: usize = 8;

const TOP: u8 = 0;
const RIGHT: u8 = 1;
const BOTTOM: u8 = 2;
const LEFT: u8 = 3;

struct Room {
    recursive: Vec<Vec<u8>>,
    mundane: Vec<Vec<bool>>,
}

struct Block {
    ports: Vec<(u8, u64)>,
    dist: Vec<Vec<u64>>,
}

fn parse(input: &str) -> HashMap<u8, Room> {
    fn grid<'a>(lines: &mut std::iter::Peekable<impl Iterator<Item = &'a str>>) -> Vec<Vec<u8>> {
        while lines.next_if(|l| l.is_empty()).is_some() {}
        let mut rows = Vec::new();
        while let Some(l) = lines.next_if(|l| !l.is_empty()) {
            rows.push(l.as_bytes().to_vec());
        }
        rows
    }

    let mut rooms = HashMap::new();
    let mut lines = input.lines().map(str::trim_end).peekable();
    while let Some(line) = lines.next() {
        let Some(rest) = line.strip_prefix("Room \"") else {
            continue;
        };
        let name = rest.as_bytes()[0];
        let recursive = grid(&mut lines);
        let mundane = grid(&mut lines)
            .into_iter()
            .map(|row| row.into_iter().map(|c| c == b'.').collect())
            .collect();
        rooms.insert(name, Room { recursive, mundane });
    }
    rooms
}

fn prune(ports: Vec<(u8, u64)>, dist: Vec<Vec<u64>>) -> Block {
    let keep: Vec<usize> = (0..ports.len())
        .filter(|&i| (0..ports.len()).any(|j| j != i && dist[i][j] != INF))
        .collect();
    Block {
        ports: keep.iter().map(|&i| ports[i]).collect(),
        dist: keep
            .iter()
            .map(|&i| keep.iter().map(|&j| dist[i][j]).collect())
            .collect(),
    }
}

fn mundane_block(grid: &[Vec<bool>]) -> Block {
    let n = grid.len();
    let mut ports = Vec::new();
    let mut cells = Vec::new();
    for i in 0..n {
        for (side, r, c) in [
            (TOP, 0, i),
            (RIGHT, i, n - 1),
            (BOTTOM, n - 1, i),
            (LEFT, i, 0),
        ] {
            if grid[r][c] {
                ports.push((side, i as u64));
                cells.push((r, c));
            }
        }
    }

    let dist = cells
        .iter()
        .map(|&start| {
            let mut d = vec![vec![INF; n]; n];
            d[start.0][start.1] = 0;
            let mut queue = VecDeque::from([start]);
            while let Some((r, c)) = queue.pop_front() {
                let next = [
                    (r.wrapping_sub(1), c),
                    (r + 1, c),
                    (r, c.wrapping_sub(1)),
                    (r, c + 1),
                ];
                for (nr, nc) in next {
                    if nr < n && nc < n && grid[nr][nc] && d[nr][nc] == INF {
                        d[nr][nc] = d[r][c] + 1;
                        queue.push_back((nr, nc));
                    }
                }
            }
            cells.iter().map(|&(r, c)| d[r][c]).collect()
        })
        .collect();
    prune(ports, dist)
}

fn compose(subs: &[Vec<Rc<Block>>], s: u64) -> Block {
    let n = subs.len();
    let mut base = vec![vec![0; n]; n];
    let mut total = 0;
    for i in 0..n {
        for j in 0..n {
            base[i][j] = total;
            total += subs[i][j].ports.len();
        }
    }

    let mut adj: Vec<Vec<(usize, u64)>> = vec![Vec::new(); total];
    let mut outer = Vec::new();
    for i in 0..n {
        for j in 0..n {
            let b = &subs[i][j];
            for (a, &(side, off)) in b.ports.iter().enumerate() {
                let u = base[i][j] + a;
                for (c, &d) in b.dist[a].iter().enumerate() {
                    if c != a && d != INF {
                        adj[u].push((base[i][j] + c, d));
                    }
                }
                let neighbour = match side {
                    TOP if i > 0 => Some((i - 1, j, BOTTOM)),
                    BOTTOM if i + 1 < n => Some((i + 1, j, TOP)),
                    LEFT if j > 0 => Some((i, j - 1, RIGHT)),
                    RIGHT if j + 1 < n => Some((i, j + 1, LEFT)),
                    _ => None,
                };
                match neighbour {
                    Some((ni, nj, facing)) => {
                        let nb = &subs[ni][nj];
                        if let Some(k) = nb.ports.iter().position(|&p| p == (facing, off)) {
                            adj[u].push((base[ni][nj] + k, 1));
                        }
                    }
                    None => {
                        let along = if side == TOP || side == BOTTOM { j } else { i };
                        outer.push(((side, along as u64 * s + off), u));
                    }
                }
            }
        }
    }

    let dist = outer
        .iter()
        .map(|&(_, src)| {
            let d = dijkstra(&adj, src);
            outer.iter().map(|&(_, dst)| d[dst]).collect()
        })
        .collect();
    prune(outer.into_iter().map(|(p, _)| p).collect(), dist)
}

fn dijkstra(adj: &[Vec<(usize, u64)>], src: usize) -> Vec<u64> {
    let mut dist = vec![INF; adj.len()];
    dist[src] = 0;
    let mut heap = BinaryHeap::from([Reverse((0, src))]);
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        for &(v, w) in &adj[u] {
            if d + w < dist[v] {
                dist[v] = d + w;
                heap.push(Reverse((d + w, v)));
            }
        }
    }
    dist
}

struct Workshop<'a> {
    rooms: &'a HashMap<u8, Room>,
    side: Vec<u64>,
    memo: HashMap<(u8, usize), Rc<Block>>,
}

impl Workshop<'_> {
    fn block(&mut self, name: u8, level: usize) -> Rc<Block> {
        if let Some(b) = self.memo.get(&(name, level)) {
            return b.clone();
        }
        let room = &self.rooms[&name];
        let block = Rc::new(if level == 0 {
            mundane_block(&room.mundane)
        } else {
            let layout = room.recursive.clone();
            let subs: Vec<Vec<_>> = layout
                .iter()
                .map(|row| row.iter().map(|&c| self.block(c, level - 1)).collect())
                .collect();
            compose(&subs, self.side[level - 1])
        });
        self.memo.insert((name, level), block.clone());
        block
    }
}

fn solve(input: &str, expansions: usize) -> Option<u64> {
    let rooms = parse(input);
    let any = rooms.values().next()?;
    let (r, m) = (any.recursive.len() as u64, any.mundane.len() as u64);

    let levels = expansions + 1;
    let side = (0..=levels as u32).map(|k| m * r.pow(k)).collect();
    let mut workshop = Workshop {
        rooms: &rooms,
        side,
        memo: HashMap::new(),
    };
    let top = workshop.block(b'T', levels);

    let on = |want: u8| -> Vec<usize> {
        (0..top.ports.len())
            .filter(|&i| top.ports[i].0 == want)
            .collect()
    };
    let (lefts, rights) = (on(LEFT), on(RIGHT));
    lefts
        .iter()
        .flat_map(|&a| rights.iter().map(move |&b| (a, b)))
        .map(|(a, b)| top.dist[a][b])
        .filter(|&d| d != INF)
        .min()
}

pub fn part_one(input: &str) -> Option<u64> {
    solve(input, EXPANSIONS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_no_expansions() {
        let input = advent_of_code::template::read_file("examples", DAY);
        assert_eq!(solve(&input, 0), Some(40));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(19472200));
    }
}
