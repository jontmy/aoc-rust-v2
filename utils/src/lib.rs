use std::{
    fmt::Display,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use dotenv;

pub trait Solve<const YEAR: u32, const DAY: u32> {
    type Part1: Display;
    type Part2: Display;

    fn solve_part_1(&self, input: &str) -> Result<Self::Part1>;
    fn solve_part_2(&self, input: &str) -> Result<Self::Part2>;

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
            bail!("input file does not exist: {}", path.display())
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
            bail!("Please wait until the puzzle unlocks before fetching the input.");
        }

        fs::write(&path, &input_text)?;
        Ok(input_text)
    }
}
