use anyhow::{Result, bail};
use chrono::{Datelike, Utc};
use clap::Parser;
use spinners::{Spinner, Spinners};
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

fn main() -> Result<()> {
    let args = Args::parse();
    let now = Utc::now();
    let day = args.day.unwrap_or(now.day());
    let month = now.month();
    let year = args
        .year
        .unwrap_or(now.year().try_into().expect("year should be u32"));

    if month != 12 && (args.day.is_none() || args.year.is_none()) {
        bail!("It's not December yet, please specify a year and day with -y and -d.");
    }

    let banner = ansi_term::Style::new()
        .bold()
        .paint(format!("Advent of Code {year}, Day {day}"));
    println!("{banner}");

    let solver = match (year, day) {
        (2015, 01) => aoc_2015::day_01::Solver,
        _ => bail!("solver not found"),
    };

    let mut spinner = Spinner::new(Spinners::Dots, "Fetching input...".to_owned());
    let input = solver.fetch_input(args.file_name.as_deref(), args.refetch)?;
    spinner.stop();

    let checkmark = ansi_term::Colour::Green.paint("✔");
    let cross = ansi_term::Colour::Red.paint("✘");

    let mut spinner = Spinner::new(Spinners::Dots, "Solving part 1...".to_owned());
    let part_1 = match solver.solve_part_1(&input) {
        Ok(v) => format!("{checkmark} Part 1: {v}"),
        Err(e) => format!("{cross} Part 1: {e}"),
    };
    spinner.stop_with_message(part_1);

    let mut spinner = Spinner::new(Spinners::Dots, "Solving part 2...".to_owned());
    let part_2 = match solver.solve_part_2(&input) {
        Ok(v) => format!("{checkmark} Part 2: {v}"),
        Err(e) => format!("{cross} Part 2: {e}"),
    };
    spinner.stop_with_message(part_2);

    Ok(())
}
