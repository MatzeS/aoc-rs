use std::{fmt::Display, ops::Deref, str::FromStr};

pub fn solution(_input: String) -> (String, String) {
    unimplemented!()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Region(ndarray::Array2<Tile>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Regions(Vec<Region>);

impl Deref for Region {
    type Target = ndarray::Array2<Tile>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Deref for Regions {
    type Target = Vec<Region>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Tile::Path),
            '#' => Ok(Tile::Crystal),
            '@' => Ok(Tile::Robot),
            'S' => Ok(Tile::Shelter),
            _ => Err(anyhow::anyhow!("Invalid char: {}", value)),
        }
    }
}

impl FromStr for Region {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // TODO input must be square, which is not asserted
        let s = s.trim();
        let height = s.lines().count();
        let width = s
            .lines()
            .next()
            .ok_or(anyhow::anyhow!("Invalid input, no lines."))?
            .chars()
            .count();
        let mut area = ndarray::Array2::from_elem((width, height), Tile::Path);
        for (y, line) in s.lines().enumerate() {
            for (x, tile) in line.chars().enumerate() {
                area[(x, y)] = tile.try_into()?;
            }
        }
        Ok(Self(area))
    }
}
impl FromStr for Regions {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // TODO settle on trimmings
        let s = s.trim();
        Ok(Self(s.split("\n\n").map(|e| e.parse().unwrap()).collect()))
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Path => write!(f, "."),
            Tile::Robot => write!(f, "@"),
            Tile::Crystal => write!(f, "#"),
            Tile::Shelter => write!(f, "S"),
        }
    }
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for line in self.columns() {
            for tile in line.iter() {
                write!(f, "{}", tile)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl Display for Regions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use itertools::Itertools;
        write!(f, "{}", self.iter().join("\n"))
    }
}

type InstructionCount = u32;

impl Regions {
    fn part1(&self) -> InstructionCount {
        self.iter()
            .map(|r| r.count_instructions_to_shelter())
            .sum::<InstructionCount>()
    }
}

impl Region {
    fn count_instructions_to_shelter(&self) -> InstructionCount {
        // for robots
        // count path distance to Shelter
        // robots cannot run over each other.

        // try to match each robot to a shelter
        // run them there
        todo!()
    }

    fn find_path(&self, from: (usize, usize), to: (usize, usize)) -> usize {}
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn test_parse_input() {
        let input: Regions = EXAMPLE.parse().unwrap();
        assert_eq!(input.to_string().trim(), EXAMPLE.trim());
    }

    #[test]
    fn test_shelter_instruction_count() {
        let input: Regions = EXAMPLE.parse().unwrap();
        assert_eq!(input[0].count_instructions_to_shelter(), 28);
        assert_eq!(input.part1(), 48384);
    }
}
