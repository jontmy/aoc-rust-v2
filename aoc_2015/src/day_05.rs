use anyhow::Result;
use itertools::Itertools;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 5> for Solver {
    type Input = String;
    type Part1 = usize;
    type Part2 = usize;

    fn parse_input(&self, input: &str) -> Self::Input {
        input.to_owned()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        Ok(input.lines().filter(Solver::is_nice_part_1).count())
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        Ok(input.lines().filter(Solver::is_nice_part_2).count())
    }
}

impl Solver {
    fn is_nice_part_1(s: &&str) -> bool {
        for substr in vec!["ab", "cd", "pq", "xy"] {
            if s.contains(substr) {
                return false;
            }
        }
        let counts = s.chars().counts();
        let vowel_count: usize = "aeiou"
            .chars()
            .map(|vowel| counts.get(&vowel).unwrap_or(&0))
            .sum();
        if vowel_count < 3 {
            return false;
        }
        for (l, r) in s.chars().tuple_windows::<(_, _)>() {
            if l == r {
                return true;
            }
        }
        false
    }

    fn is_nice_part_2(s: &&str) -> bool {
        let pair_positions = s
            .chars()
            .tuple_windows::<(_, _)>()
            .enumerate()
            .map(|(k, v)| (v, k))
            .into_group_map();

        let has_non_overlapping_pair =
            pair_positions
                .into_iter()
                .any(|((l, r), positions)| match positions.len() {
                    1 => false,
                    2 => l != r || positions[0] + 1 != positions[1],
                    _ => true,
                });

        if !has_non_overlapping_pair {
            return false;
        }
        for (l, _, r) in s.chars().tuple_windows::<(_, _, _)>() {
            if l == r {
                return true;
            }
        }
        false
    }
}
