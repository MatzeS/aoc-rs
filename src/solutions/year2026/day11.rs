use chumsky::prelude::*;
use std::{collections::BinaryHeap, ops::Deref, str::FromStr};

pub fn solution(input: String) -> (String, String) {
    let list: InstructionList = input.parse().unwrap();
    let part1 = list.pi();
    let part2 = list.count_starts(2026);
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

    fn count_starts(&self, start: Number) -> usize {
        use itertools::Itertools;

        let mut set = BinaryHeap::new();
        set.push(start);

        for (index, instruction) in self.iter().rev().enumerate() {
            let mut output = BinaryHeap::with_capacity(set.len());

            println!("instruction: {:?}", instruction);
            println!("input set: {:?}", set);
            for i in set {
                let (out_a, out_b) = instruction.inverse(i);

                if let Some(out_a) = out_a {
                    output.push(out_a);
                }
                if let Some(out_b) = out_b {
                    output.push(out_b);
                }
            }

            // println!("unique check... {}", output.len());
            set = output.into_iter().dedup().collect::<BinaryHeap<_>>();
            println!("output set ... {:?}", set.iter().sorted());
            // set = BinaryHeap::new();
            // set.push(*output.iter().max().unwrap());
            // set.push(*output.iter().min().unwrap());

            println!(
                "elements in set: {} \t instruction, remain {}",
                set.len(),
                self.len() - index
            );
        }

        println!("{set:?}");

        set.len()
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

    fn inverse(&self, acc: Number) -> (Option<Number>, Option<Number>) {
        if let Some(condition) = self.condition {
            let inverse_candidate = self.operation.inverse(acc);

            let meets_condition_now = condition.evaluate(acc);
            let inverse_meets_condition = condition.evaluate(inverse_candidate);

            // if !meets_condition_now && inverse_meets_condition {
            //     (Some(acc), Some(inverse_candidate))
            // } else if inverse_meets_condition {
            //     (Some(inverse_candidate), None)
            // } else if meets_condition_now {
            //     (None, None)
            // } else {
            //     (Some(acc), None)
            // }

            match (meets_condition_now, inverse_meets_condition) {
                (false, true) => (Some(acc), Some(inverse_candidate)),
                (true, true) => (Some(inverse_candidate), None),
                (true, false) => (None, None),
                (false, false) => (Some(acc), None),
            }
        } else {
            // condition is none, single path
            (Some(self.operation.inverse(acc)), None)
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

    fn inverse(&self, acc: Number) -> Number {
        match self {
            Operation::Add(x) => acc - *x,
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
        assert_eq!(list.count_starts(2026), 40);
    }

    #[test]
    fn test_inverse_operation() {
        let acc = 1337;
        let o = Operation::Add(10);
        assert_eq!(acc, o.inverse(o.apply(acc)));
        let o = Operation::SubtractFrom(10000);
        assert_eq!(acc, o.inverse(o.apply(acc)));
    }

    #[test]
    fn test_inverse() {
        let instruction = Instruction {
            operation: Operation::Add(4),
            condition: Some(Condition::GreaterThan(10)),
        };
        assert_eq!(instruction.inverse(8), (Some(8), None));
        assert_eq!(instruction.inverse(16), (Some(12), None));

        let instruction = Instruction {
            operation: Operation::Add(4),
            condition: Some(Condition::LessThan(10)),
        };
        assert_eq!(instruction.inverse(8), (Some(4), None));
        assert_eq!(instruction.inverse(16), (Some(16), None));
        assert_eq!(instruction.inverse(12), (Some(12), Some(8)));

        let instruction = Instruction {
            operation: Operation::SubtractFrom(10),
            condition: None,
        };
        assert_eq!(instruction.inverse(4), (Some(6), None));
        assert_eq!(instruction.inverse(0), (Some(10), None));
        assert_eq!(instruction.inverse(12), (Some(-2), None));

        let instruction = Instruction {
            operation: Operation::SubtractFrom(10),
            condition: Some(Condition::GreaterThan(5)),
        };
        println!("inverse 4");
        assert_eq!(instruction.inverse(5), (Some(5), None));
        assert_eq!(instruction.inverse(4), (Some(4), Some(6)));
        println!("inverse 10");
        assert_eq!(instruction.inverse(10), (None, None));
        println!("inverse 0");
        assert_eq!(instruction.inverse(0), (Some(0), Some(10)));
    }
}
