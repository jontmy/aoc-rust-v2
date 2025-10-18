use anyhow::Result;
use itertools::Itertools;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 2> for Solver {
    type Input = Vec<(u32, u32, u32)>;
    type Part1 = u32;
    type Part2 = u32;

    fn parse_input(&self, input: &str) -> Self::Input {
        input
            .lines()
            .map(|line| {
                line.split('x')
                    .map(|v| v.parse::<u32>().unwrap())
                    .sorted()
                    .collect_tuple::<(_, _, _)>()
                    .unwrap()
            })
            .collect()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        Ok(input
            .into_iter()
            .map(|(w, l, h)| {
                let surface_area = 2 * l * w + 2 * w * h + 2 * h * l;
                let slack_area = l * w * h / l.max(w).max(h);
                surface_area + slack_area
            })
            .sum())
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        Ok(input
            .into_iter()
            .map(|(w, l, h)| 2 * (w + l) + (w * l * h))
            .sum())
    }
}
