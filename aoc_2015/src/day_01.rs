use anyhow::{Result, bail};
use utils::Solve;

pub struct Solver;

impl Solve<2015, 1> for Solver {
    type Input = Vec<i32>;
    type Part1 = i32;
    type Part2 = usize;

    fn parse_input(&self, input: &str) -> Self::Input {
        input
            .chars()
            .map(|c| match c {
                '(' => 1,
                ')' => -1,
                _ => 0,
            })
            .collect()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        Ok(input.into_iter().sum())
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        let mut floor = 0;
        for (idx, val) in input.into_iter().enumerate() {
            floor += val;
            if floor < 0 {
                return Ok(idx + 1);
            }
        }
        bail!("no solution found")
    }
}
