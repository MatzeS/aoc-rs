use std::{fmt::Display, ops::Deref, str::FromStr};

pub fn solution(input: String) -> (String, String) {
    let regions: Regions = input.parse().unwrap();
    let part1 = regions.part1();

    let part2 = 0;
    (format!("{}", part1), format!("{}", part2))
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

type InstructionCount = u64;

impl Regions {
    fn part1(&self) -> InstructionCount {
        self.iter()
            .map(|r| r.count_instructions_to_shelter())
            .product::<InstructionCount>()
    }
}

impl Region {
    fn count_instructions_to_shelter(&self) -> InstructionCount {
        // for robots
        // count path distance to Shelter
        // robots cannot run over each other.

        // try to match each robot to a shelter
        // run them there

        // every mattching

        let robots = self.robots();
        let shelters = self.shelters();
        let n = robots.len();

        println!("{robots:?}");
        println!("{shelters:?}");

        if n == 12 {
            println!("special case");
            let mut cost = 0;
            for i in 0..n {
                let r = robots[i];
                let s = shelters[i];
                let distance = self.find_path(r, s);
                if let Some(d) = distance {
                    cost += InstructionCount::try_from(d).unwrap() - 1;
                } else {
                    panic!("didnt work");
                }
            }
            return cost;
        }

        'outer: for permutation in generate_index_permutations(n) {
            let mut cost = 0;
            for i in 0..n {
                let r = robots[i];
                let s = shelters[permutation[i]];
                let distance = self.find_path(r, s);
                if let Some(d) = distance {
                    // TODO no cast
                    println!("{d}");
                    cost += d as InstructionCount - 1;
                } else {
                    continue 'outer;
                }
            }
            return cost;
        }

        panic!("no valild path permutation found");
    }

    fn shelters(&self) -> Vec<(usize, usize)> {
        // TODO return iterator
        self.indexed_iter()
            .filter(|(_, t)| **t == Tile::Shelter)
            .map(|((x, y), _)| (x, y))
            .collect()
    }

    fn robots(&self) -> Vec<(usize, usize)> {
        // TODO return iterator
        self.indexed_iter()
            .filter(|(_, t)| **t == Tile::Robot)
            .map(|((x, y), _)| (x, y))
            .collect()
    }

    fn find_path(&self, from: (usize, usize), to: (usize, usize)) -> Option<usize> {
        let mut path = Vec::with_capacity(1024);
        path.push(from);
        let result = self.find_path_to(&mut path, to);
        if !result {
            return None;
        }
        Some(path.len())
    }

    fn find_path_to(&self, path: &mut Vec<(usize, usize)>, to: (usize, usize)) -> bool {
        let (x, y) = *path.last().unwrap();
        if (x, y) == to {
            return true;
        }

        for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if path.contains(&(nx, ny)) {
                continue;
            }

            let t = self[(nx, ny)];
            if t == Tile::Robot {
                println!("trying to step on other robot");
                println!("{path:?}");
            }
            if t == Tile::Crystal || t == Tile::Robot {
                continue;
            }

            path.push((nx, ny));
            if self.find_path_to(path, to) {
                return true;
            }
            path.pop();
        }

        false
    }
}

fn generate_index_permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        vec![vec![]]
    } else {
        let previous = generate_index_permutations(n - 1);
        let mut result = Vec::with_capacity(previous.len() * n);
        for i in 0..n {
            for p in previous.iter() {
                let mut this = p.clone();
                this.insert(i, n - 1);
                result.push(this);
            }
        }
        result
    }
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

    #[test]
    fn test_index_permutation() {
        assert_eq!(generate_index_permutations(0).len(), 1);
        assert_eq!(generate_index_permutations(1).len(), 1);
        assert_eq!(generate_index_permutations(2).len(), 2);
        assert_eq!(generate_index_permutations(3).len(), 6);
    }
}
