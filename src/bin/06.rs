advent_of_code::solution!(6);

fn build_grid(input: &str) -> Vec<Vec<usize>> {
    let mut grid: Vec<Vec<usize>> = Vec::new();

    for line in input.lines() {
        let (a, bs) = line.split_once('-').expect("lines look like `a-b,c,...`");
        let a: usize = a.parse().unwrap();

        for b in bs.split(',') {
            let b: usize = b.parse().unwrap();

            let needed = a.max(b) + 1;
            if grid.len() < needed {
                grid.resize_with(needed, Vec::new);
            }
            grid[a].push(b);
            grid[b].push(a);
        }
    }

    grid
}

fn farther(a: i32, b: i32) -> i32 {
    if a.abs() > b.abs() { a } else { b }
}

pub fn part_one(input: &str) -> Option<usize> {
    let grid = build_grid(input);

    // Multi-source BFS from every node with exactly two links. Nothing is ever removed
    // from `queue`; `head` walks forward through it, so it works as a FIFO queue.
    let mut queue: Vec<usize> = (0..grid.len()).filter(|&n| grid[n].len() == 2).collect();
    let mut seen = vec![false; grid.len()];
    for &n in &queue {
        seen[n] = true;
    }

    let mut head = 0;
    while let Some(&at) = queue.get(head) {
        head += 1;
        for &next in &grid[at] {
            if !std::mem::replace(&mut seen[next], true) {
                queue.push(next);
            }
        }
    }

    // The last node dequeued is the last one pushed.
    queue.last().copied()
}

pub fn part_two(input: &str) -> Option<String> {
    const START: usize = 1;
    const REF: usize = 3;
    const TARGET: usize = 2026;
    const START_POS: [i32; 2] = [47, 30];
    const REF_OFFSET: [i32; 2] = [9, 5];

    let grid = build_grid(input);

    // Order START's neighbours so each one shares a corner node with the one before,
    // i.e. we go round START instead of jumping to the opposite side.
    let mut around = vec![grid[START][0]];
    for _ in 1..4 {
        let prev = *around.last()?;
        let next = grid[START][1..].iter().copied().find(|&n| {
            !around.contains(&n)
                && grid[n]
                    .iter()
                    .any(|&c| c != START && grid[prev].contains(&c))
        })?;
        around.push(next);
    }

    // START sits at the origin with its neighbours on the four axis directions.
    // Orientation (rotation/mirroring) is fixed at the end.
    let mut pos: Vec<Option<[i32; 2]>> = vec![None; grid.len()];
    pos[START] = Some([0, 0]);
    for (&n, dir) in around.iter().zip([[1, 0], [0, 1], [-1, 0], [0, -1]]) {
        pos[n] = Some(dir);
    }

    // BFS one layer at a time. For each new node, record how many nodes in the
    // previous layer reached it (and the first two). One parent means it's on an
    // axis; two means it's inside a quadrant.
    let mut parents: Vec<(u8, [usize; 2])> = vec![(0, [0; 2]); grid.len()];
    let mut frontier = around;
    let mut next_layer = Vec::new();

    while (pos[REF].is_none() || pos[TARGET].is_none()) && !frontier.is_empty() {
        next_layer.clear();

        for &at in &frontier {
            for &n in &grid[at] {
                if pos[n].is_some() {
                    continue;
                }
                let (count, slots) = &mut parents[n];
                if *count == 0 {
                    next_layer.push(n);
                }
                if let Some(slot) = slots.get_mut(usize::from(*count)) {
                    *slot = at;
                }
                *count += 1;
            }
        }

        for &n in &next_layer {
            let (count, [a, b]) = parents[n];
            pos[n] = match count {
                // On an axis: one more step away from the origin.
                1 => pos[a].map(|[x, y]| [x + x.signum(), y + y.signum()]),
                // In a quadrant: shares one coordinate with each parent, whichever is further out.
                2 => match (pos[a], pos[b]) {
                    (Some([ax, ay]), Some([bx, by])) => Some([farther(ax, bx), farther(ay, by)]),
                    _ => None,
                },
                _ => None,
            };
        }

        std::mem::swap(&mut frontier, &mut next_layer);
    }

    // The 8 symmetries of a square grid. Use the one that moves node 3 to its known
    // offset from START, and apply the same one to the target.
    let symmetries: [fn([i32; 2]) -> [i32; 2]; 8] = [
        |[x, y]| [x, y],
        |[x, y]| [y, x],
        |[x, y]| [-x, y],
        |[x, y]| [y, -x],
        |[x, y]| [x, -y],
        |[x, y]| [-y, x],
        |[x, y]| [-x, -y],
        |[x, y]| [-y, -x],
    ];
    let ref_pos = pos[REF]?;
    let orient = symmetries.into_iter().find(|f| f(ref_pos) == REF_OFFSET)?;
    let [x, y] = orient(pos[TARGET]?);

    Some(format!("{},{}", x + START_POS[0], y + START_POS[1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
