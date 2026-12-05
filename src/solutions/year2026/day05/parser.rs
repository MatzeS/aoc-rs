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
