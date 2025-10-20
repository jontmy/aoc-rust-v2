use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

use anyhow::{Result, anyhow};
use itertools::Itertools;
use regex::Regex;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 16> for Solver {
    type Input = Vec<Sue>;
    type Part1 = u32;
    type Part2 = u32;

    fn parse_input(&self, input: &str) -> Self::Input {
        input.lines().map(Sue::from_str).collect()
    }

    fn solve_part_1(&self, sues: &Self::Input) -> Result<Self::Part1> {
        sues.iter()
            .max_by_key(|sue| sue.count_matching_properties())
            .map(|sue| sue.number)
            .ok_or_else(|| anyhow!("no solution"))
    }

    fn solve_part_2(&self, sues: &Self::Input) -> Result<Self::Part2> {
        sues.iter()
            .max_by_key(|sue| sue.count_matching_range_properties())
            .map(|sue| sue.number)
            .ok_or_else(|| anyhow!("no solution"))
    }
}

pub struct Sue {
    number: u32,
    properties: HashSet<(String, u32)>,
}

impl Sue {
    fn from_str(s: &str) -> Self {
        static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"Sue (\d+): (.*)").unwrap());

        let (_, [number, properties]) = RE.captures(s).unwrap().extract();

        let properties = properties
            .split(", ")
            .map(|prop| {
                let (key, val) = prop.split(": ").collect_tuple().unwrap();
                (key.to_owned(), val.parse().unwrap())
            })
            .collect();

        Self {
            number: number.parse().unwrap(),
            properties,
        }
    }

    fn count_matching_properties(&self) -> usize {
        static PROPERTIES: LazyLock<HashSet<(String, u32)>> = LazyLock::new(|| {
            [
                ("children", 3),
                ("cats", 7),
                ("samoyeds", 2),
                ("pomeranians", 3),
                ("akitas", 0),
                ("vizslas", 0),
                ("goldfish", 5),
                ("trees", 3),
                ("cars", 2),
                ("perfumes", 1),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect()
        });
        PROPERTIES.intersection(&self.properties).count()
    }

    fn count_matching_range_properties(&self) -> usize {
        static PROPERTIES: LazyLock<HashSet<(String, u32)>> = LazyLock::new(|| {
            [
                ("children", 3),
                ("samoyeds", 2),
                ("akitas", 0),
                ("vizslas", 0),
                ("cars", 2),
                ("perfumes", 1),
            ]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect()
        });
        let exact_matching_count = PROPERTIES.intersection(&self.properties).count();

        let properties: HashMap<&str, u32> = self
            .properties
            .iter()
            .map(|(k, v)| (k.as_str(), *v))
            .collect();

        let mut matching_count = exact_matching_count;
        if let Some(&cats) = properties.get("cats")
            && cats > 7
        {
            matching_count += 1;
        }
        if let Some(&trees) = properties.get("trees")
            && trees > 3
        {
            matching_count += 1;
        }
        if let Some(&pomeranians) = properties.get("pomeranians")
            && pomeranians < 3
        {
            matching_count += 1;
        }
        if let Some(&goldfish) = properties.get("goldfish")
            && goldfish < 5
        {
            matching_count += 1;
        }
        matching_count
    }
}
