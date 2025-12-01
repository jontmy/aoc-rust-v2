use anyhow::Result;
use utils::Solve;

pub struct Solver;

impl Solve<2025, 1> for Solver {
    type Input = Vec<i32>;
    type Part1 = i32;
    type Part2 = i32;

    fn parse_input(&self, input: &str) -> Self::Input {
        input
            .lines()
            .map(|l| l.split_at(1))
            .map(|(c, d)| match c {
                "L" => -d.parse::<i32>().unwrap(),
                "R" => d.parse::<i32>().unwrap(),
                _ => panic!(),
            })
            .collect()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        let mut pos = 50;
        let mut ans = 0;
        for &d in input {
            pos += d;
            pos %= 100;
            if pos == 0 {
                ans += 1;
            }
        }
        Ok(ans)
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        let mut pos = 50;
        let mut ans = 0;
        for &d in input {
            ans += d.abs() / 100;
            for _ in 0..(d % 100).abs() {
                pos += d.signum();
                if pos < 0 {
                    pos += 100;
                }
                if pos >= 100 {
                    pos -= 100;
                }
                if pos == 0 {
                    ans += 1;
                }
            }
        }
        Ok(ans)
    }
}
