use spinners::{Spinner, Spinners};
use std::{fmt::Display, path::PathBuf, time::Instant};

use anyhow::{Context, Result, bail};
use std::{fs, path::Path};

pub trait Solve<const YEAR: u32, const DAY: u32> {
    type Input;
    type Part1: Display;
    type Part2: Display;

    fn parse_input(&self, input: &str) -> Self::Input;
    fn solve_part_1(&self, input: &Self::Input) -> Result<Self::Part1>;
    fn solve_part_2(&self, input: &Self::Input) -> Result<Self::Part2>;

    fn solve(&self, file_name: Option<&str>, refetch: bool) -> Result<()> {
        let mut spinner = Spinner::new(Spinners::Dots, "Fetching input...".to_owned());
        let raw_input = self.fetch_raw_input(file_name, refetch)?;
        spinner.stop();
        let parsed_input = self.parse_input(&raw_input.into_inner());

        let checkmark = ansi_term::Colour::Green.paint("✔");
        let cross = ansi_term::Colour::Red.paint("✘");

        let mut spinner = Spinner::new(Spinners::Dots, "Solving part 1...".to_owned());
        let now = Instant::now();
        let part_1 = match self.solve_part_1(&parsed_input) {
            Ok(v) => {
                let elapsed = now.elapsed();
                format!("{checkmark} Part 1: {v} ({elapsed:.2?})")
            }
            Err(e) => format!("{cross} Part 1: {e}"),
        };
        spinner.stop_with_message(part_1);

        let mut spinner = Spinner::new(Spinners::Dots, "Solving part 2...".to_owned());
        let now = Instant::now();
        let part_2 = match self.solve_part_2(&parsed_input) {
            Ok(v) => {
                let elapsed = now.elapsed();
                format!("{checkmark} Part 2: {v} ({elapsed:.2?})")
            }
            Err(e) => format!("{cross} Part 2: {e}"),
        };
        spinner.stop_with_message(part_2);

        Ok(())
    }

    fn fetch_raw_input(&self, file_name: Option<&str>, refetch: bool) -> Result<RawInput> {
        let file_name = file_name.unwrap_or("input");
        let input_dir = PathBuf::from(format!(".input/aoc_{YEAR}/day_{DAY:02}"));
        let input_path = input_dir.join(format!("{}.in", file_name));
        let input_url = format!("https://adventofcode.com/{YEAR}/day/{DAY}/input");

        if refetch {
            let input = RawInput::try_from_url(&input_url)?;
            input.write_to_file(&input_path)?;
            return Ok(input);
        }

        RawInput::try_from_file(&input_path).or_else(|_| {
            let input = RawInput::try_from_url(&input_url)?;
            input.write_to_file(&input_path)?;
            Ok(input)
        })
    }
}

pub struct RawInput(String);

impl RawInput {
    pub fn try_from_url(url: &str) -> Result<Self> {
        dotenv::dotenv().ok();
        let session_token = dotenv::var("SESSION_TOKEN")
            .with_context(|| "environment variable SESSION_TOKEN should be set")?;

        let client = reqwest::blocking::Client::new();
        let request = client
            .get(url)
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
        Ok(Self(input_text))
    }

    pub fn try_from_file(path: &Path) -> Result<Self> {
        if path.exists() {
            let content = fs::read_to_string(path)?;
            let content = content.trim().to_owned();
            Ok(Self(content))
        } else {
            anyhow::bail!("input file does not exist: {}", path.display())
        }
    }

    pub fn write_to_file(&self, path: &Path) -> Result<()> {
        if let Some(input_dir) = &path.parent() {
            fs::create_dir_all(input_dir)?;
            fs::write(path, &self.0)?;
            Ok(())
        } else {
            bail!("parent dir of path does not exist")
        }
    }

    pub fn into_inner(self) -> String {
        self.0
    }
}
