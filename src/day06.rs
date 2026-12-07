use aoc_runner_derive::{aoc, aoc_generator};
use itertools::Itertools;
use pathfinding::matrix::Matrix;

#[derive(PartialEq, Eq, Hash, Copy, Clone, Debug)]
pub struct LightConnection {
    lhs: u64,
    rhs: u64,
}

#[aoc_generator(day06)]
pub fn generate(s: &str) -> Matrix<u64> {
    let conns = s
        .split_ascii_whitespace()
        .filter_map(parse_light_connection)
        .flatten()
        .unique()
        .collect_vec();

    build_grid(&conns)
}

fn parse_light_connection(line: &str) -> Option<Vec<LightConnection>> {
    let mut connections = vec![];

    let (lhs, rhs) = line.split_once('-')?;
    let lhs = lhs.parse::<u64>().ok()?;

    for r in rhs.split(',') {
        let r = r.parse::<u64>().ok()?;
        connections.push(LightConnection { lhs, rhs: r });
    }

    Some(connections)
}

fn get_successors(current: u64, mapping: &[LightConnection]) -> Vec<u64> {
    mapping
        .iter()
        .filter_map(|node| {
            if node.lhs == current {
                Some(node.rhs)
            } else if node.rhs == current {
                Some(node.lhs)
            } else {
                None
            }
        })
        .collect_vec()
}

fn get_all_nodes(conns: &[LightConnection]) -> Vec<u64> {
    conns
        .iter()
        .flat_map(|n| [n.lhs, n.rhs])
        .unique()
        .collect_vec()
}

fn find_adjacent_corners(mut corners: Vec<u64>, conns: &[LightConnection]) -> [Vec<u64>; 4] {
    let start_node = corners.remove(0);

    let ab = pathfinding::prelude::bfs(
        &start_node,
        |n| get_successors(*n, conns),
        |n| corners.contains(n) && get_successors(*n, conns).len() == 2,
    )
    .expect("exists");

    corners.retain(|c| *c != ab[ab.len() - 1]);

    let ac = pathfinding::prelude::bfs(
        &start_node,
        |n| get_successors(*n, conns),
        |n| corners.contains(n) && get_successors(*n, conns).len() == 2,
    )
    .expect("exists");

    corners.retain(|c| *c != ac[ac.len() - 1]);

    let bd = pathfinding::prelude::bfs(
        ab.last().expect("exists"),
        |n| get_successors(*n, conns),
        |n| corners.contains(n) && get_successors(*n, conns).len() == 2,
    )
    .expect("exists");

    let cd = pathfinding::prelude::bfs(
        ac.last().expect("exists"),
        |n| get_successors(*n, conns),
        |n| corners.contains(n) && get_successors(*n, conns).len() == 2,
    )
    .expect("exists");

    corners.retain(|c| *c != bd[bd.len() - 1]);

    assert_eq!(corners.as_slice(), []);

    [ab, ac, bd, cd]
}

fn build_grid(conns: &[LightConnection]) -> Matrix<u64> {
    let all_nodes = get_all_nodes(conns);
    let matrix_size = all_nodes.len().isqrt();

    let node_and_succs = all_nodes
        .iter()
        .map(|&n| (n, get_successors(n, conns)))
        .collect_vec();
    let corners = node_and_succs
        .iter()
        .filter(|(_, succs)| succs.len() == 2)
        .map(|(c, _)| *c)
        .collect_vec();

    let first_corner = corners[0];

    let [ab, ac, bd, cd] = find_adjacent_corners(corners, conns);

    let mut matrix = Matrix::new_square(matrix_size, 0);

    // edge paths
    matrix[(0, 0)] = first_corner;
    for r in 1..matrix_size {
        matrix[(0, r)] = ab[r];
    }
    for c in 1..matrix_size {
        matrix[(c, 0)] = ac[c];
    }
    for c in 1..matrix_size {
        matrix[(c, matrix_size - 1)] = bd[c];
    }
    for r in 1..matrix_size {
        matrix[(matrix_size - 1, r)] = cd[r];
    }

    // rows

    for r in 1..matrix_size - 1 {
        for c in 1..matrix_size - 1 {
            let neighbours = matrix
                .neighbours((r, c), false)
                .filter(|&(nr, nc)| matrix[(nr, nc)] != 0)
                .collect_vec();

            matrix[(r, c)] = *node_and_succs
                .iter()
                .filter(|(n, _)| !matrix.values().contains(n))
                .find_map(|(n, succs)| {
                    if neighbours
                        .iter()
                        .all(|&(nr, nc)| succs.contains(&matrix[(nr, nc)]))
                    {
                        Some(n)
                    } else {
                        None
                    }
                })
                .expect("exists");
        }
    }

    matrix
}

#[aoc(day06, part1)]
pub fn part1(inp: &Matrix<u64>) -> u64 {
    assert!(inp.is_square());

    let matrix_size = inp.rows;
    inp[(matrix_size / 2, matrix_size / 2)]
}

fn find_three_coords(m: &Matrix<u64>) -> [(usize, usize); 3] {
    let mut res = [(0, 0); 3];

    for (r, c) in m.keys() {
        match m[(r, c)] {
            1 => res[0] = (r, c),
            2 => res[1] = (r, c),
            3 => res[2] = (r, c),
            _ => {}
        }
    }

    res
}

fn is_correct_orientation(
    m: &Matrix<u64>,
    expected_coords: &[(usize, usize); 3],
) -> Option<(usize, usize)> {
    let coords = find_three_coords(m);

    let (xs, ys): (Vec<_>, Vec<_>) = coords
        .iter()
        .zip(expected_coords.iter())
        .map(|(&(fx, fy), &(ex, ey))| (fx.abs_diff(ex), fy.abs_diff(ey)))
        .unzip();

    if xs.iter().all_equal() && ys.iter().all_equal() {
        Some((xs[0], ys[0]))
    } else {
        None
    }
}

fn coords_of(m: &Matrix<u64>, target: u64) -> (usize, usize) {
    m.keys()
        .find(|&(r, c)| m[(r, c)] == target)
        .expect("target exists")
}

fn find_orientation_matching(
    matrix: &Matrix<u64>,
    expected_coords: &[(usize, usize); 3],
    target: u64,
) -> Option<String> {
    let matrix_orientations = vec![
        matrix.clone(),
        matrix.rotated_cw(1),
        matrix.rotated_cw(2),
        matrix.rotated_cw(3),
        matrix.flipped_lr(),
        matrix.flipped_lr().rotated_cw(1),
        matrix.flipped_lr().rotated_cw(2),
        matrix.flipped_lr().rotated_cw(3),
    ];

    for orientation in matrix_orientations {
        if let Some((dx, dy)) = is_correct_orientation(&orientation, expected_coords) {
            let (x, y) = coords_of(&orientation, target);
            return Some(format!("{},{}", x + dx, y + dy));
        }
    }

    None
}

#[aoc(day06, part2)]
pub fn part2(inp: &Matrix<u64>) -> Option<String> {
    // 1 -> 47,30
    // 2 -> 29,59
    // 3 -> 56,35
    find_orientation_matching(inp, &[(47, 30), (29, 59), (56, 35)], 2026)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT_P1: &str = "7-8\n\
                                 6-9,8\n\
                                 1-4,6\n\
                                 5-7,6,2\n\
                                 9-2,4\n\
                                 3-1\n\
                                 8-3";

    #[test]
    fn test_part1() {
        let data = generate(TEST_INPUT_P1);
        let res = part1(&data);
        assert_eq!(res, 6);
    }

    #[test]
    fn test_part2() {
        let data = generate(TEST_INPUT_P1);

        // 1 -> 11,20
        // 2 -> 10,22
        // 3 -> 12,20
        let res = find_orientation_matching(&data, &[(11, 20), (10, 22), (12, 20)], 7);
        assert_eq!(res, Some("12,22".to_string()));
    }
}
