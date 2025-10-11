use anyhow::{Context, Result};
use dotenv;
use spinners::{Spinner, Spinners};
use std::{
    fmt::Display,
    fs,
    path::{Path, PathBuf},
};

pub trait Solve<const YEAR: u32, const DAY: u32> {
    type Part1: Display;
    type Part2: Display;

    fn solve_part_1(&self, input: &str) -> Result<Self::Part1>;
    fn solve_part_2(&self, input: &str) -> Result<Self::Part2>;

    fn solve(&self, file_name: Option<&str>, refetch: bool) -> Result<()> {
        let mut spinner = Spinner::new(Spinners::Dots, "Fetching input...".to_owned());
        let input = self.fetch_input(file_name, refetch)?;
        spinner.stop();

        let checkmark = ansi_term::Colour::Green.paint("✔");
        let cross = ansi_term::Colour::Red.paint("✘");

        let mut spinner = Spinner::new(Spinners::Dots, "Solving part 1...".to_owned());
        let part_1 = match self.solve_part_1(&input) {
            Ok(v) => format!("{checkmark} Part 1: {v}"),
            Err(e) => format!("{cross} Part 1: {e}"),
        };
        spinner.stop_with_message(part_1);

        let mut spinner = Spinner::new(Spinners::Dots, "Solving part 2...".to_owned());
        let part_2 = match self.solve_part_2(&input) {
            Ok(v) => format!("{checkmark} Part 2: {v}"),
            Err(e) => format!("{cross} Part 2: {e}"),
        };
        spinner.stop_with_message(part_2);

        Ok(())
    }

    fn fetch_input(&self, file_name: Option<&str>, refetch: bool) -> Result<String> {
        let file_name = file_name.unwrap_or("input");
        let input_dir = PathBuf::from(format!(".input/aoc_{YEAR}/day_{DAY:02}"));
        let input_path = input_dir.join(format!("{}.in", file_name));

        fs::create_dir_all(&input_dir)?;
        if refetch {
            self.download_input_and_write_to_file(&input_path)
        } else {
            self.read_input_from_file(&input_path)
                .or_else(|_| self.download_input_and_write_to_file(&input_path))
        }
    }

    fn read_input_from_file(&self, path: &Path) -> Result<String> {
        if path.exists() {
            let content = fs::read_to_string(path)?;
            Ok(content.trim().to_owned())
        } else {
            anyhow::bail!("input file does not exist: {}", path.display())
        }
    }

    fn download_input_and_write_to_file(&self, path: &Path) -> Result<String> {
        dotenv::dotenv().ok();
        let session_token = dotenv::var("SESSION_TOKEN")
            .with_context(|| "environment variable SESSION_TOKEN should be set")?;

        let input_url = format!("https://adventofcode.com/{YEAR}/day/{DAY}/input");
        let client = reqwest::blocking::Client::new();
        let request = client
            .get(input_url)
            .header("Cookie", format!("session={session_token}"))
            .header("User-Agent", "https://github.com/jontmy/aoc-rust by jontmy")
            .build()?;

        let response = client.execute(request)?;
        let input_text = response.text()?;
        let input_text = input_text.trim().to_owned();

        if input_text
            .starts_with("Please don't repeatedly request this endpoint before it unlocks!")
        {
            anyhow::bail!("Please wait until the puzzle unlocks before fetching the input.");
        }

        fs::write(&path, &input_text)?;
        Ok(input_text)
    }
}
