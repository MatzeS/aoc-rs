use std::str::FromStr;

use ndarray::Array2;

pub fn solution(input: String) -> (i32, i32) {
    // TODO
    (part_one(input.as_str()), part_two(input.as_str()))
}

fn part_one(input: &str) -> i32 {
    let f = Forest::from_str(input).expect("TODO");
    f.count_squares()
}

fn part_two(input: &str) -> i32 {
    let f = Forest::from_str(input).expect("TODO");
    f.count_rotated_squares()
}

// TODO rename coordinates?
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Coordinate {
    y: i32,
    x: i32,
}

impl Coordinate {
    // TODO name
    pub fn max_value(&self) -> i32 {
        std::cmp::max(self.x, self.y)
    }

    pub fn plus_x(self, x: i32) -> Coordinate {
        Coordinate {
            x: self.x + x,
            y: self.y,
        }
    }

    pub fn plus_y(self, y: i32) -> Coordinate {
        Coordinate {
            x: self.x,
            y: self.y + y,
        }
    }
}

struct Forest {
    forest: Array2<bool>,
}

impl Forest {
    pub fn count_squares(&self) -> i32 {
        let mut squares = 0;
        let size = self.size();
        for x in 0..size.x {
            for y in 0..size.y {
                squares += self.count_squares_at(Coordinate { x, y });
            }
        }
        squares
    }

    pub fn count_squares_at(&self, coordinate: Coordinate) -> i32 {
        // TODO what happens if size max is zero?
        let mut result = 0;
        for i in 1..=self.size().max_value() {
            if self.is_square_at(coordinate, i, 0) {
                result += 1;
            }
        }
        return result;
    }

    pub fn count_rotated_squares(&self) -> i32 {
        let mut squares = 0;
        let size = self.size();
        for x in 0..size.x {
            for y in 0..size.y {
                squares += self.count_rotated_squares_at(Coordinate { x, y });
            }
        }
        squares
    }

    pub fn count_rotated_squares_at(&self, coordinate: Coordinate) -> i32 {
        // TODO what happens if size max is zero?
        let mut result = 0;
        for i in 1..=self.size().max_value() {
            for rot in 0..i {
                if self.is_square_at(coordinate, i, rot) {
                    result += 1;
                }
            }
        }
        return result;
    }

    pub fn is_tree_at(&self, coordinate: Coordinate) -> bool {
        if coordinate.x >= self.size().x || coordinate.y >= self.size().y {
            return false;
        }
        self.forest[(coordinate.x as usize, coordinate.y as usize)]
    }

    pub fn size(&self) -> Coordinate {
        let s = self.forest.shape();
        // TODO no trees
        // is partial ord correct for this

        Coordinate {
            x: s[0] as i32,
            y: s[1] as i32,
        }
    }

    pub fn is_square_at(&self, coordinate: Coordinate, size: i32, rotation: i32) -> bool {
        self.is_tree_at(coordinate.plus_x(rotation))
            && self.is_tree_at(coordinate.plus_x(size).plus_y(rotation))
            && self.is_tree_at(coordinate.plus_x(size - rotation).plus_y(size))
            && self.is_tree_at(coordinate.plus_y(size).plus_y(-rotation))
    }
}

impl FromStr for Forest {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trees = s
            .trim()
            .split("\n")
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars()
                    .enumerate()
                    .map(move |(x, content)| match content {
                        '.' => None,
                        '#' => Some(Coordinate {
                            x: x as i32,
                            y: y as i32,
                        }),
                        _ => panic!("invalid char"),
                    })
            })
            .flatten()
            .collect::<Vec<_>>();

        let s = trees.iter().map(|c| c.max_value()).max().unwrap() + 1;
        let mut forest = Array2::from_elem((s as usize, s as usize), false);
        for t in trees {
            forest[(t.x as usize, t.y as usize)] = true;
        }
        Ok(Forest { forest })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tree_at() {
        let forest: Forest = "#...#\n.....\n.....\n.....\n#...#".parse().unwrap();
        assert!(forest.is_tree_at(Coordinate { y: 0, x: 0 }));
        assert!(!forest.is_tree_at(Coordinate { y: 1, x: 0 }));
        assert!(forest.is_tree_at(Coordinate { y: 4, x: 0 }));
    }

    #[test]
    fn test_example_one_square() {
        assert_eq!(part_one("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part_one(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(part_one(".....\n.....\n.##..\n.##..\n....."), 1);
        assert_eq!(part_one("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
    }

    #[test]
    fn test_example_two_squares() {
        assert_eq!(part_one("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(part_one("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(
            part_one("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
            2
        );
        assert_eq!(part_one(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
    }

    #[test]
    fn test_example_many_squares() {
        assert_eq!(part_one("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
        assert_eq!(part_one("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn test_examples_part_two() {
        assert_eq!(part_two("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part_two(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(part_two("..#..\n.....\n#...#\n.....\n..#.."), 1);
        assert_eq!(
            part_two("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."),
            1
        );
        assert_eq!(
            part_two("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"),
            6
        );
        assert_eq!(
            part_two("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
            6
        );
        assert_eq!(part_two("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);
        assert_eq!(
            part_two("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
            196
        );
    }
}
