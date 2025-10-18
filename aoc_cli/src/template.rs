use anyhow::{Result, bail};
use utils::Solve;

pub struct Solver;

impl Solve<2015, 1> for Solver {
    type Input = String;
    type Part1 = i32;
    type Part2 = i32;

    fn parse_input(&self, input: &str) -> Self::Input {
        input.to_owned()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        bail!("not implemented")
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        bail!("not implemented")
    }
}
