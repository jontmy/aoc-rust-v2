use anyhow::Result;
use itertools::Itertools;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 11> for Solver {
    type Input = Password;
    type Part1 = String;
    type Part2 = String;

    fn parse_input(&self, input: &str) -> Self::Input {
        Password::from_str(input)
    }

    fn solve_part_1(&self, password: &Self::Input) -> Result<Self::Part1> {
        Ok(password.clone().into_next_valid().into_string())
    }

    fn solve_part_2(&self, password: &Self::Input) -> Result<Self::Part2> {
        Ok(password
            .clone()
            .into_next_valid()
            .into_next_valid()
            .into_string())
    }
}

#[derive(Clone)]
pub struct Password {
    seq: Vec<u8>,
}

impl Password {
    fn from_str(s: &str) -> Self {
        let seq = s.chars().rev().map(|c| c as u8 - b'a').collect();
        Self { seq }
    }

    fn into_string(self) -> String {
        self.seq
            .into_iter()
            .rev()
            .map(|c| (c + b'a') as char)
            .join("")
    }

    fn into_next_valid(self) -> Self {
        let mut next = self.into_next();
        while !next.is_valid() {
            next = next.into_next();
        }
        next
    }

    fn into_next(mut self) -> Self {
        for i in 0..self.seq.len() {
            self.seq[i] += 1;
            if self.seq[i] > 25 {
                self.seq[i] = 0;
                assert!(i != self.seq.len() - 1);
            } else {
                break;
            }
        }
        self
    }

    fn is_valid(&self) -> bool {
        let has_letters_iol = self.seq.iter().any(|&c| c == 8 || c == 14 || c == 11);

        if has_letters_iol {
            return false;
        }

        let has_straight = self
            .seq
            .iter()
            .rev()
            .tuple_windows()
            .any(|(&l, &c, &r)| l + 2 == c + 1 && c + 1 == r);

        if !has_straight {
            return false;
        }

        let unique_pair_count = self
            .seq
            .iter()
            .tuple_windows()
            .filter(|(l, r)| l == r)
            .unique()
            .count();

        unique_pair_count >= 2
    }
}
