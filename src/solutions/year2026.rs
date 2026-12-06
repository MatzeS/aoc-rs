pub mod day01;
pub mod day02;
pub mod day03;
pub mod day04;
pub mod day05;
pub mod day06;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    pub fn from_char(c: char) -> Color {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("invalid input char"),
        }
    }
}
