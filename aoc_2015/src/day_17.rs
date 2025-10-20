use anyhow::{Result, bail};
use itertools::Itertools;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 17> for Solver {
    type Input = Vec<i32>;
    type Part1 = usize;
    type Part2 = usize;

    fn parse_input(&self, input: &str) -> Self::Input {
        input.lines().map(|l| l.parse().unwrap()).collect()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        let mut n_combinations = 0;
        for len in 1..=input.len() {
            n_combinations += input
                .iter()
                .combinations(len)
                .filter(|combination| combination.iter().cloned().sum::<i32>() == 150)
                .count();
        }
        Ok(n_combinations)
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        for len in 1..=input.len() {
            let n_combinations = input
                .iter()
                .combinations(len)
                .filter(|combination| combination.iter().cloned().sum::<i32>() == 150)
                .count();
            if n_combinations > 0 {
                return Ok(n_combinations);
            }
        }
        bail!("no solution")
    }
}
