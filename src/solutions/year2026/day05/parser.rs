use chumsky::prelude::*;
use std::str::FromStr;

use crate::solutions::year2026::day05::{Button, ButtonSequence, Digit};

impl FromStr for ButtonSequence {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // TODO unwrap
        Ok(microwave_input().parse(s).into_result().unwrap())
    }
}

impl std::ops::Deref for ButtonSequence {
    type Target = [Button];
    fn deref(&self) -> &[Button] {
        self.0.as_slice()
    }
}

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

fn microwave_input<'a>() -> impl Parser<'a, &'a str, ButtonSequence> {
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
    .map(|e| ButtonSequence(e))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KITCHEN_SINK_INPUT: &'static str = "[4] [*3] [/2] [6->7] [oct] [bksp]";

    #[test]
    fn test_parse_empty_input() {
        assert!("".parse::<ButtonSequence>().unwrap().is_empty());
    }

    #[test]
    fn test_parse_kitchen_sink() {
        let result: ButtonSequence = KITCHEN_SINK_INPUT.parse().unwrap();
        assert_eq!(result.len(), 6);
        assert_eq!(result[0], Button::Append(Digit(4)));
        assert_eq!(result[1], Button::Multiply(Digit(3)));
        assert_eq!(result[2], Button::Divide(Digit(2)));
        assert_eq!(
            result[3],
            Button::Replace {
                from: Digit(6),
                to: Digit(7)
            }
        );
        assert_eq!(result[4], Button::Octal);
        assert_eq!(result[5], Button::Backspace);
        // TODO multidigit test
    }
}
