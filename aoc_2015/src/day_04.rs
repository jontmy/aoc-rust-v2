use anyhow::Result;
use md5;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 4> for Solver {
    type Input = String;
    type Part1 = i32;
    type Part2 = i32;

    fn parse_input(&self, input: &str) -> Self::Input {
        input.to_owned()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        for i in 0.. {
            let digest = md5::compute(format!("{input}{i}"));
            let hex_digest = format!("{:x}", digest);
            if hex_digest.starts_with("00000") {
                return Ok(i);
            }
        }
        unreachable!()
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        for i in 0.. {
            let digest = md5::compute(format!("{input}{i}"));
            let hex_digest = format!("{:x}", digest);
            if hex_digest.starts_with("000000") {
                return Ok(i);
            }
        }
        unreachable!()
    }
}
