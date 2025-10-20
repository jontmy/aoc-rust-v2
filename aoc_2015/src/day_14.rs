use std::{collections::HashMap, sync::LazyLock};

use anyhow::{Result, anyhow};
use regex::Regex;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 14> for Solver {
    type Input = Vec<Reindeer>;
    type Part1 = u32;
    type Part2 = u32;

    fn parse_input(&self, input: &str) -> Self::Input {
        input.lines().map(Reindeer::from_str).collect()
    }

    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1> {
        input
            .iter()
            .map(|reindeer| reindeer.distance_after_n_seconds(2503))
            .max()
            .ok_or_else(|| anyhow!("no solution"))
    }

    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2> {
        let mut scores: HashMap<&str, u32> = input
            .iter()
            .map(|reindeer| (reindeer.name.as_ref(), 0))
            .collect();

        for i in 1..=2503 {
            let leader = &input
                .iter()
                .max_by_key(|reindeer| reindeer.distance_after_n_seconds(i))
                .unwrap()
                .name
                .as_ref();

            scores.entry(leader).and_modify(|score| *score += 1);
        }
        scores
            .values()
            .max()
            .cloned()
            .ok_or_else(|| anyhow!("no solution"))
    }
}

pub struct Reindeer {
    name: String,
    speed: u32,
    duration: u32,
    cooldown: u32,
}

impl Reindeer {
    fn from_str(s: &str) -> Self {
        static RE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"(\w+) can fly (\d+) km/s for (\d+) .*? (\d+) seconds.").unwrap()
        });
        let (_, [name, speed, duration, cooldown]) = RE.captures(s).unwrap().extract();
        Self {
            name: name.to_owned(),
            speed: speed.parse().unwrap(),
            duration: duration.parse().unwrap(),
            cooldown: cooldown.parse().unwrap(),
        }
    }

    fn distance_after_n_seconds(&self, seconds: u32) -> u32 {
        let laps = seconds / (self.duration + self.cooldown);
        let remaining_seconds = seconds % (self.duration + self.cooldown);
        self.speed * self.duration * laps + self.speed * (self.duration.min(remaining_seconds))
    }
}
