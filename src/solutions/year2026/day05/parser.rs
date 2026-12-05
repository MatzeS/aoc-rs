use chumsky::prelude::*;
use std::str::FromStr;

use crate::solutions::year2026::day05::{Button, ButtonSequence, Number};

impl FromStr for ButtonSequence {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // TODO unwrap
        Ok(microwave_input().parse(s).into_result().unwrap())
    }
}

fn microwave_input<'a>() -> impl Parser<'a, &'a str, ButtonSequence> {
    choice((
        just('/').then(number()).map(|(_, d)| Button::Divide(d)),
        just('*').then(number()).map(|(_, d)| Button::Multiply(d)),
        number()
            .then(just("->"))
            .then(number())
            .map(|((a, _), b)| Button::Replace { from: a, to: b }),
        number().map(|d| Button::Append(d)),
        just("bksp").to(Button::Backspace),
        just("oct").to(Button::Octal),
    ))
    .delimited_by(just('['), just(']'))
    .separated_by(just(' '))
    .collect::<Vec<_>>()
    .map(|e| ButtonSequence(e))
}

fn number<'a>() -> impl Parser<'a, &'a str, Number> {
    text::int(10).to_slice().from_str().unwrapped()
}

impl std::fmt::Display for ButtonSequence {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        use itertools::Itertools;
        write!(f, "{}", self.0.iter().format(" "))
    }
}

impl std::fmt::Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        use Button::*;
        match self {
            Append(d) => write!(f, "[{}]", d),
            Multiply(d) => write!(f, "[*{}]", d),
            Divide(d) => write!(f, "[/{}]", d),
            Replace { from, to } => write!(f, "[{}->{}]", from, to),
            Octal => write!(f, "[oct]"),
            Backspace => write!(f, "[bksp]"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KITCHEN_SINK_INPUT: &'static str = "[44] [*3] [/2] [6->7] [oct] [bksp]";

    #[test]
    fn test_parse_empty_input() {
        assert!("".parse::<ButtonSequence>().unwrap().is_empty());
    }

    #[test]
    fn test_parse_kitchen_sink() {
        let result: ButtonSequence = KITCHEN_SINK_INPUT.parse().unwrap();
        assert_eq!(result.len(), 6);
        assert_eq!(result[0], Button::Append(44));
        assert_eq!(result[1], Button::Multiply(3));
        assert_eq!(result[2], Button::Divide(2));
        assert_eq!(result[3], Button::Replace { from: 6, to: 7 });
        assert_eq!(result[4], Button::Octal);
        assert_eq!(result[5], Button::Backspace);
    }

    #[test]
    fn test_parse_to_string_consistency() {
        let result: ButtonSequence = KITCHEN_SINK_INPUT.parse().unwrap();
        assert_eq!(result.to_string(), KITCHEN_SINK_INPUT);
    }
}
