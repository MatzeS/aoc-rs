use std::{
    fmt::Display,
    ops::{Deref, DerefMut},
    str::FromStr,
};

use itertools::Itertools;

pub fn solution(input: String) -> (String, String) {
    let regions: Regions = input.parse().unwrap();
    let part1 = regions.part1();

    let part2 = regions.part2();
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

    fn part2(&self) -> InstructionCount {
        self.iter()
            .map(|r| r.count_broadcast_instructions_to_shelter())
            .product::<InstructionCount>()
    }
}

impl Region {
    fn count_instructions_to_shelter(&self) -> InstructionCount {
        self.paths()
            .into_iter()
            .map(|e| {
                println!("path length: {}", e.len());
                e.len() as InstructionCount - 1
            })
            .sum()
    }

    fn paths(&self) -> Vec<Path> {
        let mut paths = Vec::new();

        let robots = self.robots();
        let shelters = self.shelters();
        let n = robots.len();

        for i in 0..n {
            let r = robots[i];
            let s = shelters[i];
            let path = self.find_path(r, s);
            paths.push(path.unwrap());
        }

        paths
    }

    fn count_broadcast_instructions_to_shelter(&self) -> InstructionCount {
        // ----D----DDD-RR--RR--
        // RRRR-----DDDD*-UU--DD
        // RRRR-LLLLDDDDRRUURRDD
        // RRRRDLLLLDDDDRRUURRDD

        let mut broadcast: Vec<()> = Vec::new();

        let mut paths = self.paths();

        println!("Paths:");
        for p in paths.iter() {
            println!("{p}");
        }

        while paths.iter().any(|p| !p.is_empty()) {
            let majority_vote_step = *paths
                .iter()
                .flat_map(|p| p.iter_direction().next())
                .sorted()
                .dedup_with_count()
                .max_by_key(|(count, _)| *count)
                .map(|(_, e)| e)
                .unwrap();

            println!("next step: {majority_vote_step:?}");

            for p in paths.iter_mut() {
                if p.iter_direction().next() == Some(&majority_vote_step) {
                    // path agrees
                    p.remove(0);
                } else {
                    // path disagrees
                    let robot_position = p.first().unwrap();
                    let new = majority_vote_step.apply(*robot_position);
                    if self[new] != Tile::Crystal {
                        p.insert(0, new);
                    }
                }
            }

            // if not everybody agrees, then take the step which is least harmfull
        }

        println!("found broadcast solution");
        println!("{broadcast:?}");

        broadcast.len() as InstructionCount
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

    fn find_path(&self, from: (usize, usize), to: (usize, usize)) -> Option<Path> {
        let mut path = Path(Vec::with_capacity(1024));
        path.push(from);
        let result = self.find_path_to(&mut path, to);
        if !result {
            return None;
        }
        Some(path)
    }

    fn find_path_to(&self, path: &mut Path, to: (usize, usize)) -> bool {
        // TODO is thsi guaranteed to be the shortetst paht? no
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn flip(&self) -> Direction {
        use Direction::*;
        match self {
            Up => Down,
            Down => Up,
            Left => Right,
            Right => Left,
        }
    }

    fn apply(&self, (mut x, mut y): (usize, usize)) -> (usize, usize) {
        match self {
            Direction::Up => y -= 1,
            Direction::Down => y += 1,
            Direction::Left => x -= 1,
            Direction::Right => x += 1,
        };
        (x, y)
    }
}

impl Display for Direction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Direction::Up => write!(f, "U"),
            Direction::Down => write!(f, "D"),
            Direction::Left => write!(f, "L"),
            Direction::Right => write!(f, "R"),
        }
    }
}

#[derive(Debug, Clone)]
struct Path(Vec<(usize, usize)>);

impl Path {
    #[inline]
    fn len(&self) -> usize {
        self.0.len()
    }

    #[inline]
    fn next(&self, direction: Direction) -> (usize, usize) {
        let (mut x, mut y) = *self.0.last().unwrap();
        match direction {
            Direction::Up => y -= 1,
            Direction::Down => y += 1,
            Direction::Left => x -= 1,
            Direction::Right => x += 1,
        };
        (x, y)
    }

    #[inline]
    fn push_direction(&mut self, direction: Direction) {
        self.0.push(self.next(direction));
    }

    #[inline]
    fn pop(&mut self) {
        self.0.pop();
    }

    #[inline]
    fn iter_direction(&self) -> impl Iterator<Item = &'_ Direction> {
        self.0.iter().tuple_windows().map(|((ax, ay), (bx, by))| {
            let dx = (*bx as i16) - (*ax as i16);
            let dy = (*by as i16) - (*ay as i16);
            match (dx, dy) {
                (1, 0) => &Direction::Right,
                (-1, 0) => &Direction::Left,
                (0, 1) => &Direction::Down,
                (0, -1) => &Direction::Up,
                (_, _) => panic!("invalid offset"),
            }
        })
    }

    #[inline]
    fn position(&self) -> (usize, usize) {
        *self.0.last().unwrap()
    }

    #[inline]
    fn is_looping_with(&self, direction: Direction) -> bool {
        self.is_looping(self.next(direction))
    }

    #[inline]
    fn is_looping(&self, on: (usize, usize)) -> bool {
        // self.0.contains(&on)
        self.0.iter().rev().any(|e| e == &on)
    }

    fn new() -> Self {
        let mut v = Vec::with_capacity(1024);
        v.push((0, 0));
        Self(v)
    }
}

impl Deref for Path {
    type Target = Vec<(usize, usize)>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Path {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Display for Path {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        //TODO there must be a better way
        for d in self.iter_direction() {
            write!(f, "{}", d)?;
        }
        Ok(())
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
        assert_eq!(input[0].count_broadcast_instructions_to_shelter(), 21);
    }

    #[test]
    fn test_index_permutation() {
        assert_eq!(generate_index_permutations(0).len(), 1);
        assert_eq!(generate_index_permutations(1).len(), 1);
        assert_eq!(generate_index_permutations(2).len(), 2);
        assert_eq!(generate_index_permutations(3).len(), 6);
    }
}
