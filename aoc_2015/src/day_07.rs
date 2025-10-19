use std::{cell::RefCell, collections::HashMap};

use anyhow::Result;
use itertools::Itertools;
use utils::Solve;

type State = HashMap<String, RefCell<Operation>>;

pub struct Solver;

impl Solve<2015, 7> for Solver {
    type Input = State;
    type Part1 = u16;
    type Part2 = u16;

    fn parse_input(&self, input: &str) -> Self::Input {
        input
            .lines()
            .map(Instruction::from_str)
            .map(|ins| (ins.output, RefCell::new(ins.operation)))
            .collect()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        let mut state = input.clone();
        Ok(input.get("a").unwrap().borrow().evaluate(&mut state))
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        let mut state = input.clone();
        let a = input.get("a").unwrap().borrow().evaluate(&mut state);

        let mut state = input.clone();
        state.insert(
            "b".to_owned(),
            RefCell::new(Operation::Set(Operand::Constant(a))),
        );
        Ok(input.get("a").unwrap().borrow().evaluate(&mut state))
    }
}

#[derive(Clone)]
pub struct Instruction {
    operation: Operation,
    output: String,
}

impl Instruction {
    fn from_str(s: &str) -> Self {
        let (ops, output) = s.split(" -> ").collect_tuple().unwrap();
        let ops = ops.split_whitespace().collect_vec();
        let operation = match ops.len() {
            1 => {
                let op = Operand::from_str(ops[0]);
                Operation::Set(op)
            }
            2 => {
                let op = Operand::from_str(ops[1]);
                Operation::Not(op)
            }
            3 => {
                let op1 = Operand::from_str(ops[0]);
                let op2 = Operand::from_str(ops[2]);
                match ops[1] {
                    "AND" => Operation::And(op1, op2),
                    "OR" => Operation::Or(op1, op2),
                    "LSHIFT" => Operation::LeftShift(op1, op2),
                    "RSHIFT" => Operation::RightShift(op1, op2),
                    _ => unreachable!(),
                }
            }
            _ => unreachable!(),
        };
        Self {
            operation,
            output: output.to_owned(),
        }
    }
}

#[derive(Clone)]
pub enum Operation {
    Set(Operand),
    Not(Operand),
    And(Operand, Operand),
    Or(Operand, Operand),
    LeftShift(Operand, Operand),
    RightShift(Operand, Operand),
}

impl Operation {
    fn evaluate(&self, state: &State) -> u16 {
        match self {
            Self::Set(op) => op.evaluate(state),
            Self::Not(op) => !op.evaluate(state),
            Self::And(op1, op2) => op1.evaluate(state) & op2.evaluate(state),
            Self::Or(op1, op2) => op1.evaluate(state) | op2.evaluate(state),
            Self::LeftShift(op1, op2) => op1.evaluate(state) << op2.evaluate(state),
            Self::RightShift(op1, op2) => op1.evaluate(state) >> op2.evaluate(state),
        }
    }
}

#[derive(Clone)]
pub enum Operand {
    Constant(u16),
    Register(String),
}

impl Operand {
    fn from_str(s: &str) -> Self {
        s.parse()
            .map(|v| Self::Constant(v))
            .unwrap_or_else(|_| Self::Register(s.to_owned()))
    }

    fn evaluate(&self, state: &State) -> u16 {
        match self {
            Self::Constant(constant) => *constant,
            Self::Register(op) => {
                let val = state[op].borrow().evaluate(&state);
                state[op].replace(Operation::Set(Operand::Constant(val)));
                val
            }
        }
    }
}
