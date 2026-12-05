mod parser;

pub fn solution(input: String) -> (i32, i32) {
    let input: ButtonSequence = input.as_str().trim().parse().unwrap();

    (part_one(&input), part_two(&input))
}

fn part_one(buttons: &ButtonSequence) -> i32 {
    let mut output = Vec::new();
    output.append(&mut sequences_of_length_exactly(1, buttons));
    output.append(&mut sequences_of_length_exactly(2, buttons));
    output.append(&mut sequences_of_length_exactly(3, buttons));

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

fn part_two(buttons: &ButtonSequence) -> i32 {
    // depth first search over the button prefix graph

    let mut reachables = Vec::new();

    let mut search_queue: Vec<Vec<Button>> = Vec::new();

    for b in buttons.iter() {
        search_queue.push(vec![*b]);
    }

    while let Some(element) = search_queue.pop() {
        let current_sequence = element;
        let (value, safety) = sequence_value(current_sequence.as_slice());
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
    display: Vec<Number>,
}

impl Microwave {
    fn new() -> Self {
        // TODO can this be empty?
        Self { display: vec![(0)] }
    }

    fn to_num(&self) -> u64 {
        self.display.iter().fold(0, |acc, e| acc * 10 + (*e as u64))
    }

    fn set_from(&mut self, s: &str) {
        // dbg!(&s);
        self.display = s
            .chars()
            .map(|c| match c {
                //TODO add tests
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
            .collect();
    }

    fn press(&mut self, button: Button) {
        use Button::*;
        match button {
            Append(d) => {
                if self.display.len() == 1 && *self.display.first().unwrap() == (0) {
                    self.display.pop();
                }
                self.display.push(d);
            }
            Multiply(d) => {
                let new = self.to_num() * d as u64;
                self.set_from(format!("{new}").as_str());
            }
            Divide(d) => {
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

pub type Number = u8;

// TODO move up
use std::fmt;
use std::fmt::Display;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonSequence(Vec<Button>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Append(Number),                       // [A]
    Multiply(Number),                     // [*A]
    Divide(Number),                       // [/A]
    Replace { from: Number, to: Number }, // [A->B]
    Octal,                                // oct
    Backspace,                            //bksp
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

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part_one() {
        let input: ButtonSequence = EXAMPLE.parse().unwrap();
        assert_eq!(part_one(&input), 4268);
    }

    #[test]
    fn microwave_to_num() {
        let mut m = Microwave::new();
        m.display.push(3);
        m.display.push(1);
        assert_eq!(m.to_num(), 31);
    }

    #[test]
    fn microwave_safety() {
        let mut m = Microwave::new();
        m.press_safe(Button::Append(8));
        m.press_safe(Button::Append(1));
        m.press_safe(Button::Append(1));
        m.press_safe(Button::Append(1));
        m.press_safe(Button::Append(1));
        m.press_safe(Button::Multiply(2));
        assert_eq!(m.to_num(), 8111);
    }
}
