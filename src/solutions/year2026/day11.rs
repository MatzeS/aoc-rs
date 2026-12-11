use chumsky::prelude::*;
use std::{
    collections::BinaryHeap,
    ops::{Deref, Range},
    str::FromStr,
};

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

            println!("instruction: {index} {:?}", instruction);
            println!("input set: {:?}", set.len());
            dbg!(&set);
            for i in set.iter() {
                let (out_a, out_b) = instruction.inverse(*i);

                if let Some(out_a) = out_a {
                    output.push(out_a);
                }
                if let Some(out_b) = out_b {
                    output.push(out_b);
                }
            }

            // println!("unique check... {}", output.len());
            let mut last = None;
            set.clear();
            while let Some(e) = output.pop() {
                if last != Some(e) {
                    set.push(e);
                    last = Some(e);
                }
            }

            let mut copy = set.clone();
            let mut last = None;
            let mut contiguous = 0;
            while let Some(e) = copy.pop() {
                // println!("{e}");
                if last == Some(e + 1) {
                    contiguous += 1;
                } else {
                    println!("contiguous: {}", contiguous);
                    contiguous = 0;
                }
                last = Some(e);
            }
            println!("contiguous {contiguous}");

            // set = output.drain_sorted().dedup().collect::<BinaryHeap<_>>();
            // println!("output set ... {:?}", set.iter().sorted());
            // set = BinaryHeap::new();
            // set.push(*output.iter().max().unwrap());
            // set.push(*output.iter().min().unwrap());

            // println!(
            //     "elements in set: {} \t instruction, remain {}",
            //     set.len(),
            //     self.len() - index
            // );
        }

        println!("{set:?}");

        set.len()
    }

    fn count_starts_ranged(&self, start: Number) -> usize {
        let mut ranges = Vec::new();
        ranges.push(start..(start + 1));

        for (index, instruction) in self.iter().rev().enumerate() {
            println!("instruction: {index} {:?}", instruction);
            println!("input ranges: {:?}", ranges);

            let mut output = Vec::with_capacity(ranges.len());
            for i in ranges.iter() {
                let (out_a, out_b) = instruction.inverse_range(i.clone());

                if let Some(out_a) = out_a {
                    output.push(out_a);
                }
                if let Some(out_b) = out_b {
                    output.push(out_b);
                }
            }

            ranges.clear();

            output.sort_by_key(|r| (r.start, r.end));
            println!("sorting");
            for o in output.into_iter() {
                if ranges.last().is_some_and(|r| r.end + 1 == o.start) {
                    ranges.last_mut().unwrap().end = o.end;
                } else {
                    ranges.push(o);
                }
            }

            for r in ranges.iter() {
                println!("{r:?}");
            }

            // set = output.drain_sorted().dedup().collect::<BinaryHeap<_>>();
        }

        ranges.into_iter().map(|r| r.end - r.start + 1).sum::<i64>() as usize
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

            match (meets_condition_now, inverse_meets_condition) {
                (false, true) => (Some(acc), Some(inverse_candidate)),
                (true, true) => (None, Some(inverse_candidate)),
                (true, false) => {
                    // println!("case: {acc}, {inverse_candidate}");
                    (None, None)
                }
                (false, false) => (Some(acc), None),
            }
        } else {
            // condition is none, single path
            (Some(self.operation.inverse(acc)), None)
        }
    }

    fn brute_force_inverse_range(
        &self,
        acc: Range<Number>,
    ) -> (Option<Range<Number>>, Option<Range<Number>>) {
        let mut result = Vec::new();
        for i in acc {
            let (a, b) = self.inverse(i);
            if let Some(a) = a {
                result.push(a);
            }
            if let Some(b) = b {
                result.push(b);
            }
        }

        result.sort();

        let result = result.into_iter().map(|e| e..(e + 1)).collect::<Vec<_>>();
        let mut output: Vec<Range<Number>> = Vec::new();
        for r in result.into_iter() {
            if output.last().is_some_and(|o| o.end + 1 == r.start) {
                output.last_mut().unwrap().end = r.end;
            } else {
                output.push(r);
            }
        }
        dbg!(&output);
        assert!(output.len() <= 2);

        let mut it = output.into_iter();
        (it.next(), it.next())
    }

    fn inverse_range(&self, acc: Range<Number>) -> (Option<Range<Number>>, Option<Range<Number>>) {
        if let Some(condition) = self.condition {
            let inverse_candidate = self.operation.inverse_range(acc.clone());

            let inverse_candidate = match condition {
                Condition::GreaterThan(g) => {
                    std::cmp::max(g + 1, inverse_candidate.start)
                        ..std::cmp::max(g + 1, inverse_candidate.end)
                }
                Condition::LessThan(l) => {
                    std::cmp::min(l, inverse_candidate.start)
                        ..std::cmp::min(l, inverse_candidate.end)
                }
            };

            let acc = match condition {
                Condition::LessThan(l) => std::cmp::max(l, acc.start)..std::cmp::max(l, acc.end),
                Condition::GreaterThan(g) => {
                    std::cmp::min(g + 1, acc.start)..std::cmp::min(g + 1, acc.end)
                }
            };

            let meets_condition_now = condition.evaluate_range(acc.clone());
            let inverse_meets_condition = condition.evaluate_range(inverse_candidate.clone());

            return match (meets_condition_now, inverse_meets_condition) {
                (false, true) => (Some(acc), Some(inverse_candidate)),
                (true, true) => (None, Some(inverse_candidate)),
                (true, false) => {
                    // println!("case: {acc}, {inverse_candidate}");
                    (None, None)
                }
                (false, false) => (Some(acc), None),
            };

            // let mut acc = Some(acc);
            // if acc.clone().is_some_and(|e| e.is_empty()) {
            //     acc = None;
            // }
            // let mut ic = Some(inverse_candidate);
            // if ic.clone().is_some_and(|e| e.is_empty()) {
            //     ic = None;
            // }
            //
            // dbg!(&acc);
            // dbg!(&ic);
            // return (acc, ic);

            //
            // if condition.splits(acc.clone()) {
            //     return self.brute_force_inverse_range(acc);
            // }
            // if condition.splits(inverse_candidate.clone()) {
            //     // panic!("splitting");
            //     return self.brute_force_inverse_range(acc);
            // }
            //
            // let meets_condition_now = condition.evaluate_range(acc.clone());
            // let inverse_meets_condition = condition.evaluate_range(inverse_candidate.clone());
            //
            // match (meets_condition_now, inverse_meets_condition) {
            //     (false, true) => (Some(acc), Some(inverse_candidate)),
            //     (true, true) => (None, Some(inverse_candidate)),
            //     (true, false) => {
            //         // println!("case: {acc}, {inverse_candidate}");
            //         (None, None)
            //     }
            //     (false, false) => (Some(acc), None),
            // }

            // there are two blocks now, acc and inverse_candiate.
            // if the split ocndition falls somewhere inbetween, they may further subdivide,
            // we now noeed to collect anyhting that falls into the interval through forward
            // projection

            // println!("instruction is {self:?}");
            // println!("range is: {acc:?}");
            // println!("inverse_candidate: {inverse_candidate:?}");

            // panic!();
            // (None, None)
        } else {
            (Some(self.operation.inverse_range(acc)), None)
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

    fn inverse_range(&self, acc: Range<Number>) -> Range<Number> {
        match self {
            Operation::Add(x) => (acc.start - *x)..(acc.end - *x),
            Operation::SubtractFrom(x) => {
                let min = std::cmp::min(*x - acc.start, *x - acc.end);
                let max = std::cmp::max(*x - acc.start, *x - acc.end);

                min..max
            }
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

    fn evaluate_range(&self, acc: Range<Number>) -> bool {
        assert_eq!(
            self.evaluate(acc.start),
            self.evaluate(acc.end),
            "splitting!"
        );
        self.evaluate(acc.start)
    }

    fn splits(&self, acc: Range<Number>) -> bool {
        self.evaluate(acc.start) != self.evaluate(acc.end)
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
        println!("=====================");
        assert_eq!(list.count_starts_ranged(2026), 40);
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
        assert_eq!(instruction.inverse(4), (Some(4), None));
        assert_eq!(instruction.inverse_range(4..8), (Some(4..8), None));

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

    #[test]
    fn test_operation_inverse_range() {
        let o = Operation::Add(10);
        assert_eq!(o.inverse_range(42..50), 32..40);

        let o = Operation::SubtractFrom(10);
        assert_eq!(o.inverse_range(8..12), -2..2);
    }
}

// In 0..10, Out 10..15, In 15..20
// Add is shift (3)
// In 3..13, Out 13...18
//
// Subtract form is flip an shift
// -20 + 5 .. -15 + 5 ...
//
// if greater
// is only applied to some section
// and then you get two
//
// if they overlap you need to merge,
// if they do not overlap you need to concat
//
