use std::collections::HashMap;

use anyhow::Result;
use itertools::Itertools;
use utils::Solve;

pub struct Solver;

#[derive(Debug, Clone)]
pub struct Grid {
    pub cells: HashMap<(i32, i32), bool>,
}

impl Grid {
    fn new(cells: HashMap<(i32, i32), bool>) -> Self {
        Self { cells }
    }

    fn next(self) -> Self {
        let mut next = HashMap::new();
        for y in 0..100 {
            for x in 0..100 {
                let mut c = 0;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        let nx = x + dx;
                        let ny = y + dy;
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        if let Some(true) = self.cells.get(&(nx, ny)) {
                            c += 1;
                        }
                    }
                }
                let Some(&v) = self.cells.get(&(x, y)) else {
                    continue;
                };
                if v {
                    next.insert((x, y), c == 2 || c == 3);
                } else {
                    next.insert((x, y), c == 3);
                }
            }
        }
        Self::new(next)
    }
}

impl Solve<2015, 18> for Solver {
    type Input = Grid;
    type Part1 = usize;
    type Part2 = usize;

    fn parse_input(&self, input: &str) -> Self::Input {
        let cells = input
            .lines()
            .enumerate()
            .flat_map(|(y, l)| {
                l.chars()
                    .enumerate()
                    .map(|(x, c)| ((x as i32, y as i32), c == '#'))
                    .collect_vec()
            })
            .collect();

        Grid::new(cells)
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        let mut grid = input.clone();
        for _ in 0..100 {
            grid = grid.next();
        }
        Ok(grid.cells.values().filter(|&&b| b).count())
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        let mut grid = input.clone();
        grid.cells.insert((0, 0), true);
        grid.cells.insert((0, 99), true);
        grid.cells.insert((99, 0), true);
        grid.cells.insert((99, 99), true);

        for _ in 0..100 {
            grid = grid.next();
            grid.cells.insert((0, 0), true);
            grid.cells.insert((0, 99), true);
            grid.cells.insert((99, 0), true);
            grid.cells.insert((99, 99), true);
        }
        Ok(grid.cells.values().filter(|&&b| b).count())
    }
}
