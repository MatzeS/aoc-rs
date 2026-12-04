use super::day02::Color;
use std::str::FromStr;

pub fn solution(input: String) -> (i32, i32) {
    let input = input.replace("\n", "");
    let a = input
        .as_str()
        .trim()
        .split("\n")
        .map(|e| BarCode::from_str(e).unwrap().reprint_cost())
        .sum();

    (a, 0)
}

#[derive(Debug, Clone)]
struct BarCode {
    colors: Vec<Option<Color>>,
}

impl FromStr for BarCode {
    type Err = ();
    fn from_str(input: &str) -> Result<Self, ()> {
        Ok(BarCode {
            colors: input
                .chars()
                .map(|c| match c {
                    '?' => None,
                    _ => Some(Color::from_char(c)),
                })
                .collect(),
        })
    }
}

const fn color_by_index(index: u64) -> Color {
    // TODO fix -1
    match index {
        // TOOD fix offset carbage
        0 => Color::Red,
        1 => Color::Orange,
        2 => Color::Yellow,
        3 => Color::Green,
        4 => Color::Blue,
        5 => Color::Violet,
        _ => panic!("x"),
    }
}

// in base 2
// 000
// 001 - 1 0 empty
// 010 - 1 1 a
// 011 - 1 2 b
// 100 3 aa
// 101 4 ab
// 110 5 ba
// 111 6 bb
// 1000 aaa
//
//
//

fn num_to_sequence(mut number: u64) -> Vec<Color> {
    println!("input {number}");
    let mut result = Vec::with_capacity(6);

    loop {
        let next = number % 6;
        println!("number {number}, next: {next}");
        number = (number - next) / 6;
        // TODO remove useless minus
        result.push(color_by_index(next));

        if number == 0 {
            break;
        }
    }

    result.pop();
    println!("{result:?}");
    result
}

fn sequences_of_length_exactly(length: u8) -> Vec<Vec<Color>> {
    if length == 0 {
        return vec![Vec::new()];
    }

    let base = sequences_of_length_exactly(length - 1);

    let mut output = Vec::new();

    for color in 0..6 {
        let color = color_by_index(color);
        for sequence in base.iter() {
            let mut new = sequence.clone();
            new.push(color);
            output.push(new);
        }
    }

    output
}

fn compute_lexicon() -> Vec<Vec<Color>> {
    let mut output = Vec::new();
    output.append(&mut sequences_of_length_exactly(1));
    output.append(&mut sequences_of_length_exactly(2));
    output.append(&mut sequences_of_length_exactly(3));
    output.append(&mut sequences_of_length_exactly(4));
    output.append(&mut sequences_of_length_exactly(5));
    output.append(&mut sequences_of_length_exactly(6));

    output
}

fn recurse(output: &mut Vec<Color>, remainder: u64) {
    if remainder == 0 {
        return;
    }

    let this = remainder % 6;
    let next = remainder / 6;

    output.push(color_by_index(next));
}

fn agree(a: Option<Color>, b: Option<Color>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a == b,
        (None, _) => true,
        (_, None) => true,
        (_, _) => false,
    }
}

impl BarCode {
    fn reprint_cost(&self) -> i32 {
        // generate very ordered sequence from of length n in 1..6
        // until you find one that matches

        // for e in compute_lexicon() {
        //     if self.matches(e.as_slice()) {
        //         println!("{e:?}");
        //         return e.len() as i32;
        //     }
        // }
        //
        // panic!("not found {self:?}")


        for length in 1.. {
            
            let mut print_input:Vec<Option<Color>> = std::iter::repeat_n(None, length).collect();

            for (index, tape_color) in self.colors.iter().enumerate() {
                let inner_index = index % print_input.len();
                
                let print_color = print_input.get(inner_index).unwrap();

                match (tape_color, print_color) {
                    (Some(t), Some(p)) => {
                        if t != p {
                            break; // continues outer for loop, stencil must be longer
                        }
                    },
                    (Some(t), None) => {
                        // set candidate color
                        print_input[inner_index] = Some(*t);
                    },
                    (_, _) => {}
                }

                if index + 1 == self.colors.len() {
                    return length as i32;
                }
            }

        }

        unreachable!()
    }

    fn matches(&self, sequence: &[Color]) -> bool {
        let mut index = 0;
        for e in self.colors.iter() {
            match e {
                None => {}
                Some(c) => {
                    if *c != sequence[index] {
                        return false;
                    } else {
                    }
                }
            }
            index += 1;
            if index == sequence.len() {
                index = 0;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lexicon() {
        // panic!("{:?}", sequences_of_length_exactly(2));
    }

    #[test]
    fn test_reprint() {
        assert_eq!(BarCode::from_str("rgbrgbrgbr").unwrap().reprint_cost(), 3);
        assert_eq!(BarCode::from_str("?rv").unwrap().reprint_cost(), 2);
        assert_eq!(BarCode::from_str("o??v???y").unwrap().reprint_cost(), 5);
        assert_eq!(BarCode::from_str("??bg?v??").unwrap().reprint_cost(), 4);
        assert_eq!(BarCode::from_str("??b?????").unwrap().reprint_cost(), 1);
        assert_eq!(BarCode::from_str("???").unwrap().reprint_cost(), 1);
    }

    #[test]
    fn test_part_one() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
        // TODO solution signature
        assert_eq!(solution(input.to_string()).0, 16);
    }
}
