use std::collections::{HashMap, HashSet};

use anyhow::Result;
use itertools::Itertools;
use regex::Regex;
use utils::Solve;

type Preferences = HashMap<(String, String), i32>;
type Names = HashSet<String>;

pub struct Solver;

impl Solve<2015, 13> for Solver {
    type Input = (Preferences, Names);
    type Part1 = i32;
    type Part2 = i32;

    fn parse_input(&self, input: &str) -> Self::Input {
        let re = Regex::new(r"(\w+) would (\w+) (\d+) happiness units by sitting next to (\w+)")
            .unwrap();

        let preferences: Preferences = input
            .lines()
            .map(|l| {
                let cap = re.captures(l).unwrap();
                let (_, [p1, gain_or_lose, delta, p2]) = cap.extract();
                let delta = delta.parse::<i32>().unwrap()
                    * match gain_or_lose {
                        "gain" => 1,
                        "lose" => -1,
                        _ => unreachable!(),
                    };
                ((p1.to_owned(), p2.to_owned()), delta)
            })
            .collect();

        let names: Names = preferences
            .keys()
            .flat_map(|(p1, p2)| [p1.to_owned(), p2.to_owned()])
            .collect();

        (preferences, names)
    }

    fn solve_part_1(&self, (preferences, names): &Self::Input) -> Result<Self::Part1> {
        Ok(names
            .iter()
            .permutations(names.len())
            .map(|permutation| {
                permutation
                    .iter()
                    .circular_tuple_windows()
                    .map(|(p1, p2)| {
                        let l = preferences.get(&(p1.to_string(), p2.to_string())).unwrap();
                        let r = preferences.get(&(p2.to_string(), p1.to_string())).unwrap();
                        l + r
                    })
                    .sum::<i32>()
            })
            .max()
            .unwrap())
    }

    fn solve_part_2(&self, (preferences, names): &Self::Input) -> Result<Self::Part2> {
        let mut preferences = preferences.clone();
        for name in names {
            preferences.insert(("me".to_owned(), name.to_owned()), 0);
            preferences.insert((name.to_owned(), "me".to_owned()), 0);
        }
        let mut names = names.clone();
        names.insert("me".to_owned());

        Ok(names
            .iter()
            .permutations(names.len())
            .map(|permutation| {
                permutation
                    .iter()
                    .circular_tuple_windows()
                    .map(|(p1, p2)| {
                        let l = preferences.get(&(p1.to_string(), p2.to_string())).unwrap();
                        let r = preferences.get(&(p2.to_string(), p1.to_string())).unwrap();
                        l + r
                    })
                    .sum::<i32>()
            })
            .max()
            .unwrap())
    }
}
