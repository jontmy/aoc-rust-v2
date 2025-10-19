use anyhow::Result;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 8> for Solver {
    type Input = String;
    type Part1 = usize;
    type Part2 = usize;

    fn parse_input(&self, input: &str) -> Self::Input {
        input.to_owned()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        let sum = input
            .lines()
            .map(|l| {
                let mut len = 0;
                let mut i = 0;
                let chars: Vec<char> = l.chars().skip(1).take(l.len() - 2).collect();
                while i < chars.len() {
                    len += 1;
                    if chars[i] != '\\' {
                        i += 1;
                        continue;
                    }
                    match chars.get(i + 1) {
                        Some('"') | Some('\\') => i += 2,
                        Some('x') => i += 4,
                        _ => unreachable!(),
                    }
                }
                l.len() - len
            })
            .sum();

        Ok(sum)
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        let sum = input
            .lines()
            .map(|l| {
                let mut len = 0;
                for c in l.chars() {
                    match c {
                        '"' | '\\' => len += 2,
                        _ => len += 1,
                    }
                }
                len + 2 - l.len()
            })
            .sum();

        Ok(sum)
    }
}
