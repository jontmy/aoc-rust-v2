use anyhow::{Result, bail};
use chrono::{Datelike, Utc};
use clap::Parser;
use paste::paste;
use utils::Solve;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short = 'd', long = "day")]
    day: Option<u32>,
    #[arg(short = 'y', long = "year")]
    year: Option<u32>,
    #[arg(short = 'r', long = "refetch")]
    refetch: bool,
    #[arg(short = 'i', long = "input")]
    file_name: Option<String>,
}

macro_rules! solve {
    ($args:expr, $year_expr:expr, $day_expr:expr; $( ($y:literal, $d:literal) ),* $(,)?) => {{
        match ($year_expr, $day_expr) {
            $(
                ($y, $d) => {
                    paste! {
                        [<aoc_ $y>]::[<day_ $d>]::Solver.solve(
                            $args.file_name.as_deref(),
                            $args.refetch
                        )
                    }
                }
            ),*
            _ => anyhow::bail!("solver not found"),
        }
    }};
}

#[allow(clippy::zero_prefixed_literal)]
fn main() -> Result<()> {
    let args = Args::parse();
    let now = Utc::now();
    let day = args.day.unwrap_or(now.day());
    let month = now.month();
    let year = args
        .year
        .unwrap_or(now.year().try_into().expect("year should be u32"));

    let is_aoc_ongoing = month == 12 && (1..=25).contains(&day);
    if !is_aoc_ongoing && (args.day.is_none() || args.year.is_none()) {
        bail!("Advent of Code hasn't started! Please specify the year (-y) and day (-d).");
    }

    let banner = ansi_term::Style::new()
        .bold()
        .paint(format!("Advent of Code {year}, Day {day}"));
    println!("{banner}");

    solve! {args, year, day;
        (2015, 01),
        (2015, 02),
        (2015, 03),
        (2015, 04),
        (2015, 05),
        (2015, 06),
        (2015, 07),
        (2015, 08),
        (2015, 09),
        (2015, 10),
        (2015, 11),
        (2015, 12),
        (2015, 13),
        (2015, 14),
        (2015, 15),
        (2015, 16),
        (2015, 17),
        (2015, 18),
        (2025, 01),
    }
}
