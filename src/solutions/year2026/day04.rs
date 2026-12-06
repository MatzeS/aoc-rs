use std::str::FromStr;

use super::Color;

pub fn solution(input: String) -> (i32, i32) {
    (
        input
            .as_str()
            .trim()
            .split("\n")
            .map(|line| line.chars().collect::<BarCode>().reprint_cost())
            .sum(),
        input
            .as_str()
            .trim()
            .chars()
            .filter(|e| *e != '\n')
            .collect::<BarCode>()
            .reprint_cost(),
    )
}

#[derive(Debug, Clone)]
struct BarCode {
    colors: Vec<Option<Color>>,
}

impl FromIterator<char> for BarCode {
    fn from_iter<I: IntoIterator<Item = char>>(iter: I) -> Self {
        BarCode {
            colors: iter
                .into_iter()
                .map(|c| match c {
                    '?' => None,
                    _ => Some(Color::from_char(c)),
                })
                .collect(),
        }
    }
}

impl FromStr for BarCode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(s.chars().collect())
    }
}

impl BarCode {
    fn reprint_cost(&self) -> i32 {
        for length in 1.. {
            let mut print_input: Vec<Option<Color>> = std::iter::repeat_n(None, length).collect();

            for (index, tape_color) in self.colors.iter().enumerate() {
                let inner_index = index % print_input.len();

                let print_color = print_input.get(inner_index).unwrap();

                match (tape_color, print_color) {
                    (Some(t), Some(p)) => {
                        if t != p {
                            break; // continues outer for loop, stencil must be longer
                        }
                    }
                    (Some(t), None) => {
                        // set candidate color
                        print_input[inner_index] = Some(*t);
                    }
                    (_, _) => {}
                }

                if index + 1 == self.colors.len() {
                    return length as i32;
                }
            }
        }

        unreachable!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reprint() {
        assert_eq!(BarCode::from_str("rgbrgbrgbr").unwrap().reprint_cost(), 3);
        assert_eq!(BarCode::from_str("?rv").unwrap().reprint_cost(), 2);
        assert_eq!(BarCode::from_str("o??v???y").unwrap().reprint_cost(), 5);
        assert_eq!(BarCode::from_str("??bg?v??").unwrap().reprint_cost(), 4);
        assert_eq!(BarCode::from_str("??b?????").unwrap().reprint_cost(), 1);
        assert_eq!(BarCode::from_str("???").unwrap().reprint_cost(), 1);
    }
}
