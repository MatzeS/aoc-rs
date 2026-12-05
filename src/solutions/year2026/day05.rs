pub fn solution(input: String) -> (i32, i32) {
    use chumsky::prelude::*;
    let input = parser::microwave_input_panel()
        .parse(input.as_str().trim())
        .into_result()
        .unwrap();

    (part_two(input), 0)
}

fn part_one(buttons: Vec<Button>) -> i32 {
    let mut output = Vec::new();
    output.append(&mut sequences_of_length_exactly(1, buttons.as_slice()));
    output.append(&mut sequences_of_length_exactly(2, buttons.as_slice()));
    output.append(&mut sequences_of_length_exactly(3, buttons.as_slice()));
    output.append(&mut sequences_of_length_exactly(4, buttons.as_slice()));
    output.append(&mut sequences_of_length_exactly(5, buttons.as_slice()));
    output.append(&mut sequences_of_length_exactly(6, buttons.as_slice()));
    output.append(&mut sequences_of_length_exactly(7, buttons.as_slice()));
    output.append(&mut sequences_of_length_exactly(8, buttons.as_slice()));
    output.append(&mut sequences_of_length_exactly(9, buttons.as_slice()));
    output.append(&mut sequences_of_length_exactly(10, buttons.as_slice()));
    output.append(&mut sequences_of_length_exactly(11, buttons.as_slice()));
    // output.append(&mut sequences_of_length_exactly(12, buttons.as_slice()));

    let sequences = output;

    let mut reachables = Vec::new();
    for s in sequences {
        let reachable = sequence_value(&s).0;
        reachables.push(reachable);
    }

    use itertools::Itertools;
    let result = reachables.iter().unique().sum::<u64>();
    println!("final reuslt: {result}");
    result as i32
}

fn part_two(buttons: Vec<Button>) -> i32 {
    // depth first search over the button prefix graph

    let mut reachables = Vec::new();

    let mut search_queue: Vec<Vec<Button>> = Vec::new();

    for b in buttons.iter() {
        search_queue.push(vec![*b]);
    }

    while let Some(element) = search_queue.pop() {
        let current_sequence = element;
        let (value, safety) = sequence_value(current_sequence.as_slice());
        // println!(
        //     "{} {} {}",
        //     value,
        //     safety,
        //     current_sequence
        //         .iter()
        //         .map(|x| x.to_string())
        //         .collect::<Vec<_>>()
        //         .join(" ")
        // );

        let new = !reachables.iter().contains(&value);
        if new {
            println!("{value}");
            reachables.push(value);
        }

        if safety {
            continue;
        }

        if !new {
            continue;
        }

        for b in buttons.iter() {
            let mut next = current_sequence.clone();
            next.push(*b);
            search_queue.push(next);
        }
    }

    //
    // let mut current_sequence: Vec<Button> = Vec::new();
    // current_sequence.push(buttons.first().unwrap().to_owned());
    //
    // loop {
    //     let (value, safety) = sequence_value(current_sequence.as_slice());
    //     println!(
    //         "{} {} {}",
    //         value,
    //         safety,
    //         current_sequence
    //             .iter()
    //             .map(|x| x.to_string())
    //             .collect::<Vec<_>>()
    //             .join(" ")
    //     );
    //
    //     let new = !reachables.iter().contains(&value);
    //     if new {
    //         reachables.push(value);
    //     }
    //
    //     if let Some(head) = current_sequence.pop() {
    //         let index = buttons.iter().position(|&r| r == head).unwrap();
    //         let next = buttons.get(index + 1);
    //         if let Some(next) = next {
    //             // this effectively rotates the current front position
    //             current_sequence.push(*next);
    //         } else {
    //             // if the current front position has rotated through all elements
    //             // then we need to iterate
    //             continue;
    //         }
    //     } else {
    //         panic!("nothign poped");
    //     }
    //
    //     // next is reached by appending an element
    //     current_sequence.push(buttons.first().unwrap().to_owned());
    //
    //     // if the button triggered the safety, there is no point in repressing it,
    //     // so we continue
    //     // or if we repeatedly pressed the same and didnt change the state
    //     let len = current_sequence.len();
    //     let last_same = len >= 2 && current_sequence.get(len - 1) == current_sequence.get(len - 2);
    //     let rep_no_new = !new && last_same;
    //     let cont = safety || rep_no_new;
    //     dbg!(&last_same);
    //     dbg!(&rep_no_new);
    //     // if that position is valid continue
    //     if cont {
    //         // if that position is invalid, then pop it and decend by rotation the current element
    //         current_sequence.pop();
    //     }
    // }
    //
    use itertools::Itertools;
    reachables.iter().unique().sum::<u64>() as i32
}

fn sequence_value(buttons: &[Button]) -> (u64, bool) {
    let mut m = Microwave::new();
    for b in buttons.iter() {
        let safety_triggered = m.press_safe(*b);
        if safety_triggered {
            return (m.to_num(), true);
        }
    }
    (m.to_num(), false)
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

#[derive(Clone, Debug)]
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
            Append(Digit(d)) => {
                if self.display.len() == 1 && *self.display.first().unwrap() == Digit(0) {
                    self.display.pop();
                }
                self.display.push(Digit(d));
            }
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

    fn press_safe(&mut self, button: Button) -> bool {
        let backup = self.clone();
        self.press(button);
        if self.display.len() > 4 {
            *self = backup;
            return true;
        }
        return false;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Digit(u8);

// TODO move up
use std::fmt;
use std::fmt::Display;
impl Display for Digit {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Button {
    Append(Digit),                      // [A]
    Multiply(Digit),                    // [*A]
    Divide(Digit),                      // [/A]
    Replace { from: Digit, to: Digit }, // [A->B]
    Octal,                              // oct
    Backspace,                          //bksp
}

impl Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use Button::*;
        match self {
            Append(d) => write!(f, "[{}]", d),
            Multiply(d) => write!(f, "[*{}]", d),
            Divide(d) => write!(f, "[/{}]", d),
            Replace { from, to } => write!(f, "[{}->{}]", from, to),
            Octal => write!(f, "oct"),
            Backspace => write!(f, "[bksp]"),
        }
    }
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

    #[test]
    fn microwave_safety() {
        let mut m = Microwave::new();
        m.press_safe(Button::Append(Digit(8)));
        m.press_safe(Button::Append(Digit(1)));
        m.press_safe(Button::Append(Digit(1)));
        m.press_safe(Button::Append(Digit(1)));
        m.press_safe(Button::Append(Digit(1)));
        m.press_safe(Button::Multiply(Digit(2)));
        assert_eq!(m.to_num(), 8111);
    }
}
