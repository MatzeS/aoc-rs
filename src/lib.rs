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

pub type Solution = (i32, i32);

pub fn solve(puzzle: PuzzleId, input: String) -> Solution {
    // TODO generic over puzzle input
    if puzzle.year == 2026 {
        match puzzle.day {
            1 => solutions::year2026::day01::solution(input),
            2 => solutions::year2026::day02::solution(input),
            3 => solutions::year2026::day03::solution(input),
            4 => solutions::year2026::day04::solution(input),
            5 => solutions::year2026::day05::solution(input),
            6 => solutions::year2026::day06::solution(input),
            _ => panic!("unimplemented"),
        }
    } else {
        match puzzle.day {
            1 => solutions::year2015::day01::solution(input),
            2 => solutions::year2015::day02::solution(input),
            _ => panic!("unimplemented"),
        }
    }
}
