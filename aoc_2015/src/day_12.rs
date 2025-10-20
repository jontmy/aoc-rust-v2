use anyhow::Result;
use json::JsonValue;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 12> for Solver {
    type Input = JsonValue;
    type Part1 = i64;
    type Part2 = i64;

    fn parse_input(&self, input: &str) -> Self::Input {
        json::parse(input).unwrap()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        Ok(self.recurse(input, false))
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        Ok(self.recurse(input, true))
    }
}

impl Solver {
    fn recurse(&self, v: &JsonValue, ignore_red: bool) -> i64 {
        match v {
            JsonValue::Number(val) => val.as_fixed_point_i64(0).unwrap(),
            JsonValue::Object(object) => {
                if ignore_red && object.iter().any(|(_, v)| v == "red") {
                    0
                } else {
                    object
                        .iter()
                        .map(|(_, v)| self.recurse(v, ignore_red))
                        .sum()
                }
            }
            JsonValue::Array(elements) => {
                elements.iter().map(|v| self.recurse(v, ignore_red)).sum()
            }
            _ => 0,
        }
    }
}
