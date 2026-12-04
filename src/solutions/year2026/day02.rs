pub fn solution(input: String) -> (i32, i32) {
    (
        travel_distance(input.as_str().trim()),
        max_distance(input.as_str().trim()),
    )
}

fn travel_distance(input: &str) -> i32 {
    let mut result: i32 = 0;
    let start = Color::Red;
    let mut current = start;
    for c in input.chars().map(Color::from_char) {
        result += current.distance_to(c);
        current = c;
    }
    result
}
fn max_distance(input: &str) -> i32 {
    use itertools::Itertools;
    let distance = [
        Color::Red,
        Color::Violet,
        Color::Blue,
        Color::Green,
        Color::Yellow,
        Color::Orange,
    ];

    let mut color_counts = input
        .trim()
        .chars()
        .map(Color::from_char)
        // TODO not linear time
        .sorted_by_key(|e| distance.iter().position(|p| e == p).unwrap())
        .dedup_with_count()
        .peekable();

    // Initial 6 for the first red light
    let mut result: i32 = 6;
    while let Some((count, color)) = color_counts.next() {
        // TODO magic number 6
        result += ((count as i32) - 1) * 6;
        if let Some((_, next_color)) = color_counts.peek() {
            result += color.distance_to(*next_color);
        }
    }

    result
}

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

    pub fn next(&self) -> Color {
        use Color::*;
        // TODO maybe this is achievable differently based on the ordering?
        match self {
            Red => Orange,
            Orange => Yellow,
            Yellow => Green,
            Green => Blue,
            Blue => Violet,
            Violet => Red,
        }
    }

    pub fn distance_to(mut self, color: Color) -> i32 {
        self = self.next();
        let mut distance = 1;
        while self != color {
            self = self.next();
            distance += 1;
        }
        distance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance_to() {
        assert_eq!(Color::Green.distance_to(Color::Blue), 1);
        // TODO
    }

    #[test]
    fn test() {
        assert_eq!(travel_distance("roygbv"), 11);
        assert_eq!(travel_distance("vbgyor"), 30);
        assert_eq!(travel_distance("vvvvvv"), 35);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(max_distance("rybryb"), 32);
        assert_eq!(max_distance("vrvbvg"), 33);
        assert_eq!(max_distance("groovyyoyo"), 55);
        assert_eq!(max_distance("roygbvroygbvroygbv"), 103);
    }
}
