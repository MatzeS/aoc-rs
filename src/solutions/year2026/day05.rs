pub fn solution(input: String) -> (i32, i32) {
    use chumsky::prelude::*;
    let input = parser::microwave_input_panel()
        .parse(input.as_str().trim())
        .into_result()
        .unwrap();

    (part_one(input), 0)
}

fn part_one(buttons: Vec<Button>) -> i32 {
    let mut output = Vec::new();
    output.append(&mut sequences_of_length_exactly(1, buttons.as_slice()));
    output.append(&mut sequences_of_length_exactly(2, buttons.as_slice()));
    output.append(&mut sequences_of_length_exactly(3, buttons.as_slice()));

    let sequences = output;

    let mut reachables = Vec::new();
    for s in sequences {
        let mut m = Microwave::new();
        for b in s.iter() {
            m.press(*b);
        }
        let reachable = m.to_num();
        if reachable > 0 {
            println!("{s:?} {reachable}");
        }
        reachables.push(reachable);
    }
    use itertools::Itertools;
    reachables.iter().unique().sum::<u64>() as i32
}

fn sequences_of_length_exactly(length: u8, buttons: &[Button]) -> Vec<Vec<Button>> {
    if length == 0 {
        return vec![Vec::new()];
    }

    let base = sequences_of_length_exactly(length - 1, buttons);

    let mut output = Vec::new();

    for b in buttons {
        for sequence in base.iter() {
            let mut new = sequence.clone();
            new.push(*b);
            output.push(new);
        }
    }

    output
}

struct Microwave {
    display: Vec<Digit>,
}

impl Microwave {
    fn new() -> Self {
        Self {
            display: vec![Digit(0)],
        }
    }

    fn to_num(&self) -> u64 {
        self.display
            .iter()
            .map(|d| d.0)
            .fold(0, |acc, e| acc * 10 + (e as u64))
    }

    fn set_from(&mut self, s: &str) {
        // dbg!(&s);
        self.display = s
            .chars()
            .map(|c| match c {
                '0' => 0,
                '1' => 1,
                '2' => 2,
                '3' => 3,
                '4' => 4,
                '5' => 5,
                '6' => 6,
                '7' => 7,
                '8' => 8,
                '9' => 9,
                _ => panic!("invalid digit"),
            })
            .map(|e| Digit(e))
            .collect();
    }

    fn press(&mut self, button: Button) {
        use Button::*;
        match button {
            Append(Digit(d)) => self.display.push(Digit(d)),
            Multiply(Digit(d)) => {
                let new = self.to_num() * d as u64;
                self.set_from(format!("{new}").as_str());
            }
            Divide(Digit(d)) => {
                let new = self.to_num() / d as u64;
                self.set_from(format!("{new}").as_str());
            }
            Replace { from, to } => {
                for e in self.display.iter_mut() {
                    if *e == from {
                        *e = to;
                    }
                }
            }
            Octal => {
                let octal = format!("{:o}", self.to_num());
                self.set_from(octal.as_str());
            }
            Backspace => {
                self.display.pop();
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Digit(u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Button {
    Append(Digit),                      // [A]
    Multiply(Digit),                    // [*A]
    Divide(Digit),                      // [/A]
    Replace { from: Digit, to: Digit }, // [A->B]
    Octal,                              // oct
    Backspace,                          //bksp
}

mod parser {
    use super::*;

    use chumsky::prelude::*;

    fn digit<'a>() -> impl Parser<'a, &'a str, Digit> {
        choice((
            just('0').to(0),
            just('1').to(1),
            just('2').to(2),
            just('3').to(3),
            just('4').to(4),
            just('5').to(5),
            just('6').to(6),
            just('7').to(7),
            just('8').to(8),
            just('9').to(9),
        ))
        .map(|e| Digit(e))
    }

    // TODO no pub
    pub fn microwave_input_panel<'a>() -> impl Parser<'a, &'a str, Vec<Button>> {
        choice((
            just('/').then(digit()).map(|(_, d)| Button::Divide(d)),
            just('*').then(digit()).map(|(_, d)| Button::Multiply(d)),
            digit()
                .then(just("->"))
                .then(digit())
                .map(|((a, _), b)| Button::Replace { from: a, to: b }),
            digit().map(|d| Button::Append(d)),
            just("bksp").to(Button::Backspace),
            just("oct").to(Button::Octal),
        ))
        .delimited_by(just('['), just(']'))
        .separated_by(just(' '))
        .collect::<Vec<_>>()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test() {
            assert!(
                microwave_input_panel()
                    .parse("")
                    .into_result()
                    .unwrap()
                    .is_empty()
            );

            assert_eq!(
                microwave_input_panel().parse("[1]").into_result().unwrap(),
                vec![Button::Append(Digit(1))]
            );

            assert_eq!(
                microwave_input_panel()
                    .parse("[1] [1]")
                    .into_result()
                    .unwrap(),
                vec![Button::Append(Digit(1)), Button::Append(Digit(1)),]
            );

            assert_eq!(
                microwave_input_panel().parse("[*3]").into_result().unwrap(),
                vec![Button::Multiply(Digit(3))]
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        assert_eq!(
            solution("[9] [*9] [/2] [1->9] [oct] [bksp]".to_string()).0,
            4268
        );
    }

    #[test]
    fn microwave_to_num() {
        let mut m = Microwave::new();
        m.display.push(Digit(3));
        m.display.push(Digit(1));
        assert_eq!(m.to_num(), 31);
    }
}
