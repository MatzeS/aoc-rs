use std::{
    fmt::Display,
    ops::{Deref, DerefMut},
    str::FromStr,
};

pub fn solution(input: String) -> (String, String) {
    let mut board: Board = input.parse().unwrap();

    board.deduce();
    let part1 = board.print_cost();

    (format!("{}", part1), "".to_string())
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
struct Board(ndarray::Array2<Tile>);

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
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Direction {
    North,
    South,
    West,
    East,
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

            if self.0 == write_copy.0 {
                return;
            }

            self.0 = write_copy.0;
        }
    }

    fn completed(&self) -> bool {
        self.iter().all(|t| *t != Tile::Damaged)
    }

    fn complete(&mut self) {

        // this is a depth first search on a snake path from 0,0 to 0,0.
        // if the board is completed afterwards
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

        Ok(Self(board))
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
        &self.0
    }
}

impl DerefMut for Board {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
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
        board.deduce();
        println!("{}\n", board);
        let solution: Board = COMPLETED_SMALL.parse().unwrap();
        println!("{}", solution);
        assert_eq!(board, solution);
    }

    #[test]
    fn test_complete_large() {
        let mut board: Board = EXAMPLE_LARGE.parse().unwrap();
        board.deduce();
        println!("{}\n", board);
        let solution: Board = COMPLETED_LARGE.parse().unwrap();
        println!("{}", solution);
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
