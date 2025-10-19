use std::collections::{HashMap, HashSet};

use anyhow::{Result, anyhow};
use itertools::Itertools;
use regex::Regex;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 9> for Solver {
    type Input = Vec<u32>;
    type Part1 = u32;
    type Part2 = u32;

    fn parse_input(&self, input: &str) -> Self::Input {
        let re = Regex::new(r"(?<start>\w+) to (?<end>\w+) = (?<distance>\d+)").unwrap();

        let distances: HashMap<(String, String), u32> = input
            .lines()
            .flat_map(|l| {
                let (_, [start, end, distance]) = re.captures(l).unwrap().extract();

                let distance = distance.parse().unwrap();
                vec![
                    ((start.to_owned(), end.to_owned()), distance),
                    ((end.to_owned(), start.to_owned()), distance),
                ]
            })
            .collect();

        let locations: HashSet<String> = distances.keys().map(|(x, _)| x.to_owned()).collect();
        let num_locations = locations.len();

        let routes = locations.into_iter().permutations(num_locations);

        let route_distances = routes
            .map(|sequence| {
                sequence
                    .into_iter()
                    .tuple_windows()
                    .map(|(src, dst)| distances[&(src.to_owned(), dst.to_owned())])
                    .sum::<u32>()
            })
            .collect();

        route_distances
    }

    fn solve_part_1(&self, route_distances: &Self::Input) -> Result<Self::Part1> {
        route_distances
            .into_iter()
            .min()
            .cloned()
            .ok_or_else(|| anyhow!("no result"))
    }

    fn solve_part_2(&self, route_distances: &Self::Input) -> Result<Self::Part2> {
        route_distances
            .into_iter()
            .max()
            .cloned()
            .ok_or_else(|| anyhow!("no result"))
    }
}
