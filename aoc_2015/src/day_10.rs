use anyhow::Result;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 10> for Solver {
    type Input = Vec<usize>;
    type Part1 = usize;
    type Part2 = usize;

    fn parse_input(&self, input: &str) -> Self::Input {
        input
            .chars()
            .filter_map(|c| c.to_digit(10))
            .map(|c| c as usize)
            .collect()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        let mut curr = input.clone();
        for _ in 0..40 {
            let mut next: Vec<usize> = vec![];
            let mut idx = 0;

            while idx < curr.len() {
                let val = curr[idx];
                let count = curr[idx..].into_iter().take_while(|&&v| v == val).count();
                next.push(count);
                next.push(val);
                idx += count;
            }
            curr = next;
        }
        Ok(curr.len())
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        let mut curr = input.clone();
        for _ in 0..50 {
            let mut next: Vec<usize> = vec![];
            let mut idx = 0;

            while idx < curr.len() {
                let val = curr[idx];
                let count = curr[idx..].into_iter().take_while(|&&v| v == val).count();
                next.push(count);
                next.push(val);
                idx += count;
            }
            curr = next;
        }
        Ok(curr.len())
    }
}
