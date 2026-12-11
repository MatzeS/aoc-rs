use chumsky::prelude::*;
use std::{ops::Deref, str::FromStr};

pub fn solution(input: String) -> (String, String) {
    let list: InstructionList = input.parse().unwrap();
    let part1 = list.pi();
    let part2 = 0;
    (format!("{}", part1), format!("{}", part2))
}

type Number = i64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    Add(Number),
    SubtractFrom(Number),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Condition {
    GreaterThan(Number),
    LessThan(Number),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InstructionList(Vec<Instruction>);

impl InstructionList {
    fn pi(&self) -> Number {
        self.evaluate(2026)
    }

    fn evaluate(&self, start: Number) -> Number {
        let mut acc = start;
        for instruction in self.iter() {
            acc = instruction.apply(acc);
        }
        acc
    }
}

impl Instruction {
    fn apply(&self, acc: Number) -> Number {
        if self.condition.is_none_or(|c| c.evaluate(acc)) {
            self.operation.apply(acc)
        } else {
            acc
        }
    }
}

// TODO is there something like call operator overwrite in rust?
impl Operation {
    fn apply(&self, acc: Number) -> Number {
        match self {
            Operation::Add(x) => acc + *x,
            Operation::SubtractFrom(x) => *x - acc,
        }
    }
}

impl Condition {
    fn evaluate(&self, acc: Number) -> bool {
        match self {
            Condition::GreaterThan(x) => acc > *x,
            Condition::LessThan(x) => acc < *x,
        }
    }
}

fn number<'a>() -> impl Parser<'a, &'a str, Number> {
    just('-')
        .or_not()
        .then(text::int(10).to_slice().from_str::<Number>().unwrapped())
        .map(|(minus, number)| match minus {
            Some(_) => -number,
            None => number,
        })
}

fn instruction_list_parser<'a>() -> impl Parser<'a, &'a str, InstructionList> {
    just("acc = ")
        .ignore_then(choice((
            number()
                .then_ignore(just(" - acc"))
                .map(|n| Operation::SubtractFrom(n)),
            just("acc + ")
                .ignore_then(number())
                .map(|n| Operation::Add(n)),
        )))
        .then(
            just(" if acc ")
                .ignore_then(choice((
                    just("< ")
                        .ignore_then(number())
                        .map(|n| Condition::LessThan(n)),
                    just("> ")
                        .ignore_then(number())
                        .map(|n| Condition::GreaterThan(n)),
                )))
                .or_not(),
        )
        .map(|(operation, condition)| Instruction {
            operation,
            condition,
        })
        .separated_by(just('\n'))
        .collect::<Vec<_>>()
        .map(InstructionList)
}

impl FromStr for InstructionList {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // TODO unwrap
        Ok(instruction_list_parser()
            .parse(s.trim())
            .into_result()
            .unwrap())
    }
}

impl Deref for InstructionList {
    type Target = Vec<Instruction>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test_parse_input() {
        let list: InstructionList = EXAMPLE.parse().unwrap();
        assert_eq!(list[1].operation, Operation::SubtractFrom(1538));
        assert_eq!(list[2].condition.unwrap(), Condition::GreaterThan(1055));
        assert_eq!(list.pi(), 3545);
    }
}
