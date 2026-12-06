use std::path::PathBuf;

use anyhow::Result;
use reqwest::Client;

mod solutions;

#[derive(Debug, Clone, Copy)]
pub struct PuzzleId {
    pub year: u16,
    pub day: u8,
}

impl PuzzleId {
    pub fn url(&self) -> String {
        format!(
            "https://adventofcode.com/{}/day/{}/input",
            self.year, self.day
        )
    }

    pub fn input_file(&self) -> PathBuf {
        PathBuf::from(format!("./inputs/{}/{}", self.year, self.day))
    }

    pub fn test_input_file(&self) -> PathBuf {
        PathBuf::from(format!("./tests/inputs/{}/{}", self.year, self.day))
    }

    pub async fn load_input(&self) -> Result<String> {
        // TODO unify sync not sync
        Ok(tokio::fs::read_to_string(self.input_file()).await?)
    }

    pub async fn load_test_input(&self) -> Result<String> {
        // TODO unify sync not sync
        Ok(tokio::fs::read_to_string(self.test_input_file()).await?)
    }

    pub async fn download_input(&self, client: &Client) -> Result<String> {
        Ok(client.get(self.url()).send().await?.text().await?)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Part {
    One,
    Two,
}

pub type Solution = (String, String);

macro_rules! dispatch {
    ($puzzle:expr, $input:expr; $( $year:literal => [ $( $day:literal ),* $(,)? ] )*) => {
        paste::paste! {
            match ($puzzle.year, $puzzle.day) {
                $( $(
                    ($year, $day) => {
                        let (a, b) = solutions::[<year $year>]::[<day $day>]::solution($input);
                        (a.to_string(), b.to_string())
                    },
                )* )*
                (y, d) => panic!("unimplemented: year {y} day {d}"),
            }
        }
    };
}

#[allow(clippy::zero_prefixed_literal)]
pub fn solve(puzzle: PuzzleId, input: String) -> Solution {
    dispatch!(puzzle, input;
        2015 => [01, 02]
        2024=> [11]
        2026 => [01, 02, 03, 04, 05, 06, 07, 08, 09, 10, 11, 12]
    )
}
