use std::sync::LazyLock;

use anyhow::Result;
use itertools::Itertools;
use regex::Regex;
use utils::Solve;

pub struct Solver;

impl Solve<2015, 15> for Solver {
    type Input = Recipe;
    type Part1 = i32;
    type Part2 = i32;

    fn parse_input(&self, input: &str) -> Self::Input {
        assert!(input.lines().count() == 4);
        let ingredients = input
            .lines()
            .map(Ingredient::from_str)
            .collect_array()
            .unwrap();
        Recipe { ingredients }
    }

    fn solve_part_1(&self, recipe: &Self::Input) -> Result<Self::Part1> {
        let mut best_score = 0;
        for a_qty in 0..=100 {
            for b_qty in 0..=(100 - a_qty) {
                for c_qty in 0..=(100 - a_qty - b_qty) {
                    let d_qty = 100 - a_qty - b_qty - c_qty;
                    best_score = best_score.max(recipe.score(a_qty, b_qty, c_qty, d_qty));
                }
            }
        }
        Ok(best_score)
    }

    fn solve_part_2(&self, recipe: &Self::Input) -> Result<Self::Part2> {
        let mut best_score = 0;
        for a_qty in 0..=100 {
            for b_qty in 0..=(100 - a_qty) {
                for c_qty in 0..=(100 - a_qty - b_qty) {
                    let d_qty = 100 - a_qty - b_qty - c_qty;
                    if recipe.calories(a_qty, b_qty, c_qty, d_qty) != 500 {
                        continue;
                    }
                    best_score = best_score.max(recipe.score(a_qty, b_qty, c_qty, d_qty));
                }
            }
        }
        Ok(best_score)
    }
}

pub struct Recipe {
    ingredients: [Ingredient; 4],
}

impl Recipe {
    fn score(&self, a_qty: i32, b_qty: i32, c_qty: i32, d_qty: i32) -> i32 {
        let mut score = 1;
        for i in 0..4 {
            let mut property_score = 0;
            for (qty, ingredient) in [a_qty, b_qty, c_qty, d_qty].iter().zip(&self.ingredients) {
                property_score += qty * ingredient.properties[i];
            }
            if property_score < 0 {
                score = 0;
                break;
            }
            score *= property_score;
        }
        score
    }

    fn calories(&self, a_qty: i32, b_qty: i32, c_qty: i32, d_qty: i32) -> i32 {
        self.ingredients[0].calories * a_qty
            + self.ingredients[1].calories * b_qty
            + self.ingredients[2].calories * c_qty
            + self.ingredients[3].calories * d_qty
    }
}

pub struct Ingredient {
    properties: [i32; 4],
    calories: i32,
}

impl Ingredient {
    fn from_str(s: &str) -> Self {
        static RE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"\w+: capacity (-?\d+), durability (-?\d+), flavor (-?\d+), texture (-?\d+), calories (-?\d+)").unwrap()
        });
        let (_, [capacity, durability, flavor, texture, calories]) =
            RE.captures(s).unwrap().extract();
        Self {
            properties: [
                capacity.parse().unwrap(),
                durability.parse().unwrap(),
                flavor.parse().unwrap(),
                texture.parse().unwrap(),
            ],
            calories: calories.parse().unwrap(),
        }
    }
}
