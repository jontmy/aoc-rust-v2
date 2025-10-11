use anyhow::Result;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 1> for Solver {
    type Part1 = i32;
    type Part2 = usize;

    fn solve_part_1(&self, input: &str) -> Result<Self::Part1> {
        let total = input
            .chars()
            .map(|c| match c {
                '(' => 1,
                ')' => -1,
                _ => 0,
            })
            .sum();

        Ok(total)
    }

    fn solve_part_2(&self, input: &str) -> Result<Self::Part2> {
        let pos = input
            .chars()
            .map(|c| match c {
                '(' => 1,
                ')' => -1,
                _ => 0,
            })
            .scan(0, |acc, x| {
                *acc += x;
                Some(*acc)
            })
            .position(|x| x < 0)
            .unwrap();

        Ok(pos + 1)
    }
}
