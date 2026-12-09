use std::{
    fmt::Display,
    ops::{Deref, DerefMut},
    str::FromStr,
};

use itertools::Itertools;

pub fn solution(input: String) -> (String, String) {
    let mut board: Board = input.parse().unwrap();

    board.deduce();
    let part1 = board.print_cost();

    // println!("{board}");

    board.complete();
    let part2 = board.print_cost();

    (format!("{}", part1), format!("{}", part2))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Damaged,
    Obstruction,
    Vertical,
    Horizontal,
    UpperLeftCorner,
    UpperRightCorner,
    LowerLeftCorner,
    LowerRightCorner,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Board {
    grid: ndarray::Array2<Tile>,
    completed_path_length: usize,
}

type Cost = u64;

impl Tile {
    fn print_cost(&self) -> Cost {
        match self {
            Tile::Damaged => 0,
            Tile::Obstruction => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::UpperLeftCorner => 5,
            Tile::UpperRightCorner => 7,
            Tile::LowerLeftCorner => 11,
            Tile::LowerRightCorner => 13,
        }
    }

    #[inline]
    fn can_connect_from(&self, direction: Direction) -> bool {
        use Direction::*;
        match self {
            Tile::Damaged => true,
            Tile::Obstruction => false,
            Tile::Vertical => [North, South].contains(&direction),
            Tile::Horizontal => [East, West].contains(&direction),
            Tile::UpperLeftCorner => [South, East].contains(&direction),
            Tile::UpperRightCorner => [South, West].contains(&direction),
            Tile::LowerLeftCorner => [North, East].contains(&direction),
            Tile::LowerRightCorner => [North, West].contains(&direction),
        }
    }

    #[inline]
    fn must_connect_to(&self, direction: Direction) -> bool {
        use Direction::*;
        match self {
            Tile::Damaged => false,
            Tile::Obstruction => false,
            Tile::Vertical => [North, South].contains(&direction),
            Tile::Horizontal => [East, West].contains(&direction),
            Tile::UpperLeftCorner => [South, East].contains(&direction),
            Tile::UpperRightCorner => [South, West].contains(&direction),
            Tile::LowerLeftCorner => [North, East].contains(&direction),
            Tile::LowerRightCorner => [North, West].contains(&direction),
        }
    }

    #[inline]
    fn available_directions(&self) -> impl Iterator<Item = Direction> + '_ {
        use Direction::*;
        [East, West, North, South]
            .into_iter()
            .filter(|d| self.can_connect_from(*d))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    North,
    South,
    West,
    East,
}

impl Direction {
    fn flip(&self) -> Direction {
        use Direction::*;
        match self {
            North => South,
            South => North,
            West => East,
            East => West,
        }
    }
}

impl Board {
    fn print_cost(&self) -> Cost {
        self.indexed_iter()
            .map(|((x, y), t)| (1 + (y as Cost) + x as Cost * 1000) * t.print_cost())
            .sum::<Cost>()
    }

    fn deduce(&mut self) {
        loop {
            let mut write_copy = self.clone();

            // TODO there must be a better way
            let width = self.shape()[0];
            let height = self.shape()[1];

            for ((x, y), t) in write_copy.indexed_iter_mut() {
                if *t != Tile::Damaged {
                    continue;
                }

                let left = if x == 0 {
                    Tile::Obstruction
                } else {
                    self[(x - 1, y)]
                };
                let right = if x == width - 1 {
                    Tile::Obstruction
                } else {
                    self[(x + 1, y)]
                };
                let up = if y == 0 {
                    Tile::Obstruction
                } else {
                    self[(x, y - 1)]
                };
                let down = if y == height - 1 {
                    Tile::Obstruction
                } else {
                    self[(x, y + 1)]
                };

                use Direction::*;
                if !up.can_connect_from(South) && !left.can_connect_from(East) {
                    *t = Tile::UpperLeftCorner;
                }
                if !up.can_connect_from(South) && !right.can_connect_from(West) {
                    *t = Tile::UpperRightCorner;
                }
                if !down.can_connect_from(North) && !left.can_connect_from(East) {
                    *t = Tile::LowerLeftCorner;
                }
                if !down.can_connect_from(North) && !right.can_connect_from(West) {
                    *t = Tile::LowerRightCorner;
                }

                if left.must_connect_to(East) && right.must_connect_to(West) {
                    *t = Tile::Horizontal;
                }
                if up.must_connect_to(South) && down.must_connect_to(North) {
                    *t = Tile::Vertical;
                }

                if !left.can_connect_from(East) && !right.can_connect_from(West) {
                    *t = Tile::Vertical;
                }
                if !up.can_connect_from(South) && !down.can_connect_from(North) {
                    *t = Tile::Horizontal;
                }

                if down.must_connect_to(North) && right.must_connect_to(West) {
                    *t = Tile::UpperLeftCorner;
                }
                if down.must_connect_to(North) && left.must_connect_to(East) {
                    *t = Tile::UpperRightCorner;
                }
                if up.must_connect_to(South) && right.must_connect_to(West) {
                    *t = Tile::LowerLeftCorner;
                }
                if up.must_connect_to(South) && left.must_connect_to(East) {
                    *t = Tile::LowerRightCorner;
                }
            }

            if self.grid == write_copy.grid {
                return;
            }

            self.grid = write_copy.grid;
        }
    }

    fn completed(&self) -> bool {
        self.iter().all(|t| *t != Tile::Damaged)
    }

    fn complete(&mut self) {
        self.completed_path_length = self.iter().filter(|t| **t != Tile::Obstruction).count();

        use Direction::*;
        // this is a depth first search on a snake path from 0,0 to 0,0.
        // if the board is completed afterwards

        let mut path = Path::new();
        let result = self.find_path(&mut path);
        if !result {
            panic!("no path found");
        }
        // println!("completed path: {:?}", path.0);
        use itertools::Itertools;
        let mut path_copy = Path::new();
        for (a, b) in path.iter_direction().tuple_windows() {
            let t = match (a, b) {
                (North, North) => Tile::Vertical,
                (South, South) => Tile::Vertical,
                (West, West) => Tile::Horizontal,
                (East, East) => Tile::Horizontal,
                (North, West) => Tile::UpperRightCorner,
                (North, East) => Tile::UpperLeftCorner,
                (South, West) => Tile::LowerRightCorner,
                (South, East) => Tile::LowerLeftCorner,
                (West, North) => Tile::LowerLeftCorner,
                (West, South) => Tile::UpperLeftCorner,
                (East, North) => Tile::LowerRightCorner,
                (East, South) => Tile::UpperRightCorner,
                (North, South) => panic!("retrack"),
                (South, North) => panic!("retrack"),
                (West, East) => panic!("retrack"),
                (East, West) => panic!("retrack"),
            };
            path_copy.push(*a);
            self[path_copy.position()] = t;
        }
    }

    // Returns true if the path is completed
    fn find_path(&self, path: &mut Path) -> bool {
        if path.len() % 1000 == 0 {
            println!("{:?}", path.len());
        }
        let tile = self[path.position()];
        let directions = tile.available_directions();
        // println!(
        //     "available at {:?} {:?}: {:?}",
        //     path.position(),
        //     tile,
        //     directions
        // );
        // TODO there must be a better way
        let width = self.shape()[0];
        let height = self.shape()[1];
        for d in directions {
            match d {
                Direction::North => {
                    if path.position().1 == 0 {
                        continue;
                    }
                }
                Direction::South => {
                    if path.position().1 == height - 1 {
                        continue;
                    }
                }
                Direction::West => {
                    if path.position().0 == 0 {
                        continue;
                    }
                }
                Direction::East => {
                    if path.position().0 == width - 1 {
                        continue;
                    }
                }
            };

            let (nx, ny) = path.next(d);
            let next_tile = self[(nx, ny)];
            if !next_tile.can_connect_from(d.flip()) {
                // println!("{:?}", path.0);
                // println!("{},{} cannot go {:?}, there is {:?}", nx, ny, d, next_tile);
                continue;
            }

            if path.len() + 1 == self.completed_length() && path.next(d) == (0, 0) {
                if path.is_looping_with(d) {
                    path.push(d);
                    return true;
                }
            }

            // TODO do not step back
            if !path.is_looping_with(d) {
                path.push(d);
                if self.find_path(path) {
                    return true;
                }
                path.pop();
            }
        }
        false
    }

    #[inline]
    fn completed_length(&self) -> usize {
        self.completed_path_length
    }
}

struct Path(Vec<(usize, usize)>);

impl Path {
    #[inline]
    fn len(&self) -> usize {
        self.0.len() - 1
    }

    #[inline]
    fn next(&self, direction: Direction) -> (usize, usize) {
        let (mut x, mut y) = *self.0.last().unwrap();
        match direction {
            Direction::North => y -= 1,
            Direction::South => y += 1,
            Direction::West => x -= 1,
            Direction::East => x += 1,
        };
        (x, y)
    }

    #[inline]
    fn push(&mut self, direction: Direction) {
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
                (1, 0) => &Direction::East,
                (-1, 0) => &Direction::West,
                (0, 1) => &Direction::South,
                (0, -1) => &Direction::North,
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
        let mut v = Vec::with_capacity(30000);
        v.push((0, 0));
        Self(v)
    }
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'F' => Ok(Tile::UpperLeftCorner),
            '7' => Ok(Tile::UpperRightCorner),
            'J' => Ok(Tile::LowerRightCorner),
            'L' => Ok(Tile::LowerLeftCorner),
            '-' => Ok(Tile::Horizontal),
            '|' => Ok(Tile::Vertical),
            '#' => Ok(Tile::Obstruction),
            '.' => Ok(Tile::Damaged),
            _ => Err(anyhow::anyhow!("Invalid char: {}", value)),
        }
    }
}

impl FromStr for Board {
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
        let mut board = ndarray::Array2::from_elem((width, height), Tile::Damaged);
        for (y, line) in s.lines().enumerate() {
            for (x, tile) in line.chars().enumerate() {
                board[(x, y)] = tile.try_into()?;
            }
        }

        Ok(Self {
            grid: board,
            completed_path_length: 0,
        })
    }
}

impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tile::Damaged => write!(f, "."),
            Tile::Obstruction => write!(f, "█"),
            Tile::Vertical => write!(f, "│"),
            Tile::Horizontal => write!(f, "─"),
            Tile::UpperLeftCorner => write!(f, "┌"),
            Tile::UpperRightCorner => write!(f, "┐"),
            Tile::LowerLeftCorner => write!(f, "└"),
            Tile::LowerRightCorner => write!(f, "┘"),
        }
    }
}

impl Display for Board {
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

impl Deref for Board {
    type Target = ndarray::Array2<Tile>;

    fn deref(&self) -> &Self::Target {
        &self.grid
    }
}

impl DerefMut for Board {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.grid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "
...#..
......
F...F.
L..7..
......
...#..";

    const EXAMPLE_LARGE: &str = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

    #[test]
    fn test_parse_board() {
        let board: Board = EXAMPLE.parse().unwrap();
        assert_eq!(format!("{}", board).trim(), EXAMPLE.trim());
        assert_eq!(board[(0, 0)], Tile::Damaged);
        assert_eq!(board[(3, 0)], Tile::Obstruction);
        assert_eq!(board[(0, 2)], Tile::UpperLeftCorner);
    }

    const COST_EXAMPLE: &str = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    #[test]
    fn test_print_cost() {
        let board: Board = COST_EXAMPLE.parse().unwrap();
        assert_eq!(board.print_cost(), 290521);
    }

    const DEDUCTION_RESULT: &str = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    #[test]
    fn test_deduce() {
        return;
        let mut board: Board = EXAMPLE.parse().unwrap();
        board.deduce();
        let solution: Board = DEDUCTION_RESULT.parse().unwrap();
        assert_eq!(board, solution);
    }

    #[test]
    fn test_deduce2() {
        return;
        let mut board: Board = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"
        .parse()
        .unwrap();
        board.deduce();
        let solution: Board = "
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J"
            .parse()
            .unwrap();

        println!("result: \n{}", board);
        assert_eq!(board, solution);
    }

    const COMPLETED_SMALL: &str = "F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";

    const COMPLETED_LARGE: &str = "F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";

    #[test]
    fn test_complete_small() {
        let mut board: Board = EXAMPLE.parse().unwrap();
        println!("input:\n{}\n", board);
        board.deduce();
        println!("deduced:\n{}\n", board);
        board.complete();
        println!("completed:\n{}\n", board);
        let solution: Board = COMPLETED_SMALL.parse().unwrap();
        println!("solution: \n{}", solution);
        assert_eq!(board, solution);
    }

    #[test]
    fn test_complete_large() {
        let mut board: Board = EXAMPLE_LARGE.parse().unwrap();
        println!("input:\n{}\n", board);
        board.deduce();
        println!("deduced:\n{}\n", board);
        board.complete();
        println!("completed:\n{}\n", board);
        let solution: Board = COMPLETED_LARGE.parse().unwrap();
        println!("solution: \n{}", solution);
        assert_eq!(board, solution);
    }

    #[test]
    fn test_completed() {
        let board: Board = EXAMPLE.parse().unwrap();
        assert!(!board.completed());
        let board: Board = COMPLETED_SMALL.parse().unwrap();
        assert!(board.completed());
    }
}
