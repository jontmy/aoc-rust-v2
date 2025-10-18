use std::collections::HashMap;

use anyhow::Result;
use itertools::Itertools;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 6> for Solver {
    type Input = Vec<Instruction>;
    type Part1 = usize;
    type Part2 = i32;

    fn parse_input(&self, input: &str) -> Self::Input {
        input.lines().map(Instruction::from_str).collect()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        let mut grid: HashMap<(u32, u32), bool> = HashMap::new();
        for x in 0..=999 {
            for y in 0..=999 {
                grid.insert((x, y), false);
            }
        }
        for instruction in input {
            for x in instruction.x_min..=instruction.x_max {
                for y in instruction.y_min..=instruction.y_max {
                    let new_val = match instruction.action {
                        Action::TurnOn => true,
                        Action::TurnOff => false,
                        Action::Toggle => !grid.get(&(x, y)).unwrap(),
                    };
                    grid.insert((x, y), new_val);
                }
            }
        }
        Ok(grid.values().filter(|&&s| s).count())
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        let mut grid: HashMap<(u32, u32), i32> = HashMap::new();
        for x in 0..=999 {
            for y in 0..=999 {
                grid.insert((x, y), 0);
            }
        }
        for instruction in input {
            for x in instruction.x_min..=instruction.x_max {
                for y in instruction.y_min..=instruction.y_max {
                    let curr_val = grid.get(&(x, y)).unwrap();
                    let new_val = match instruction.action {
                        Action::TurnOn => curr_val + 1,
                        Action::TurnOff => (curr_val - 1).max(0),
                        Action::Toggle => curr_val + 2,
                    };
                    grid.insert((x, y), new_val);
                }
            }
        }
        Ok(grid.values().sum())
    }
}

pub enum Action {
    Toggle,
    TurnOn,
    TurnOff,
}

pub struct Instruction {
    action: Action,
    x_min: u32,
    y_min: u32,
    y_max: u32,
    x_max: u32,
}

impl Instruction {
    fn from_str(s: &str) -> Self {
        let (x_min, y_min, x_max, y_max) = s
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .map(|s| s.parse::<u32>().unwrap())
            .collect_tuple::<(_, _, _, _)>()
            .unwrap();

        let action = if s.starts_with("toggle") {
            Action::Toggle
        } else if s.starts_with("turn on") {
            Action::TurnOn
        } else {
            Action::TurnOff
        };

        Instruction {
            action,
            x_min,
            y_min,
            x_max,
            y_max,
        }
    }
}
