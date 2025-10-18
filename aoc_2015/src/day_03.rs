use std::collections::HashSet;

use anyhow::Result;
use itertools::Itertools;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 3> for Solver {
    type Input = Vec<(i32, i32)>;
    type Part1 = usize;
    type Part2 = usize;

    fn parse_input(&self, input: &str) -> Self::Input {
        input
            .chars()
            .map(|c| match c {
                '^' => (0, -1),
                '>' => (1, 0),
                'v' => (0, 1),
                '<' => (-1, 0),
                _ => unreachable!(),
            })
            .collect()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        let mut visited = HashSet::new();
        let (mut x, mut y) = (0, 0);
        visited.insert((0, 0));

        for (dx, dy) in input {
            x += dx;
            y += dy;
            visited.insert((x, y));
        }
        Ok(visited.len())
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        let mut visited = HashSet::new();
        let (mut x1, mut y1) = (0, 0);
        let (mut x2, mut y2) = (0, 0);
        visited.insert((0, 0));

        for ((dx1, dy1), (dx2, dy2)) in input.into_iter().tuples::<(_, _)>() {
            x1 += dx1;
            y1 += dy1;
            x2 += dx2;
            y2 += dy2;
            visited.insert((x1, y1));
            visited.insert((x2, y2));
        }
        Ok(visited.len())
    }
}
