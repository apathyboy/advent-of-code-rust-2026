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

/// BFS distance from `from` to every node (-1 where unreachable).
fn distances(grid: &[Vec<usize>], from: usize) -> Vec<i32> {
    let mut dist = vec![-1; grid.len()];
    dist[from] = 0;
    let mut queue = vec![from];
    let mut head = 0;
    while let Some(&at) = queue.get(head) {
        head += 1;
        for &n in &grid[at] {
            if dist[n] < 0 {
                dist[n] = dist[at] + 1;
                queue.push(n);
            }
        }
    }
    dist
}

fn coordinates(grid: &[Vec<usize>]) -> Option<(Vec<Option<[i32; 2]>>, i32)> {
    let mut corners = (0..grid.len()).filter(|&n| grid[n].len() == 2);
    let a = corners.next()?;
    let dist_a = distances(grid, a);
    let b = corners.min_by_key(|&c| dist_a[c])?;
    let dist_b = distances(grid, b);
    let side = dist_a[b];

    let pos = dist_a
        .iter()
        .zip(&dist_b)
        .map(|(&da, &db)| (da >= 0).then(|| [(da - db + side) / 2, (da + db - side) / 2]))
        .collect();
    Some((pos, side))
}

pub fn part_one(input: &str) -> Option<usize> {
    let grid = build_grid(input);
    let (pos, side) = coordinates(&grid)?;

    let last_corner = (0..grid.len()).filter(|&n| grid[n].len() == 2).last()?;
    let centre = pos[last_corner]?.map(|c| (side + i32::from(c > 0)) / 2);
    pos.iter().position(|&p| p == Some(centre))
}

pub fn part_two(input: &str) -> Option<String> {
    const START: usize = 1;
    const REF: usize = 3;
    const TARGET: usize = 2026;
    const START_POS: [i32; 2] = [47, 30];
    const REF_OFFSET: [i32; 2] = [9, 5];

    let grid = build_grid(input);
    let (pos, _) = coordinates(&grid)?;

    let [sx, sy] = pos[START]?;
    let offset = |n: usize| pos[n].map(|[x, y]| [x - sx, y - sy]);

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
    let ref_offset = offset(REF)?;
    let orient = symmetries
        .into_iter()
        .find(|f| f(ref_offset) == REF_OFFSET)?;
    let [x, y] = orient(offset(TARGET)?);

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
}
