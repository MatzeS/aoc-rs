use chumsky::prelude::*;
use std::{
    collections::BinaryHeap,
    ops::{Deref, Range},
    str::FromStr,
};

pub fn solution(input: String) -> (String, String) {
    let list: InstructionList = input.parse().unwrap();
    let part1 = list.pi();
    let part2 = list.count_starts_ranged(2026);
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

            println!("inverting instruction: {index} {:?}", instruction);
            println!("input set: {:?}", set.len());
            // dbg!(&set);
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
                println!("{e}");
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

        // println!("{set:?}");

        set.len()
    }

    fn count_starts_ranged(&self, start: Number) -> usize {
        let mut ranges = Vec::new();
        ranges.push(start..(start + 1));

        for (index, instruction) in self.iter().rev().enumerate() {
            println!("instruction: {index} {:?}", instruction);
            println!("input ranges: {:?}", ranges.len());

            let mut output = Vec::with_capacity(ranges.len());
            for i in ranges.iter() {
                let (out_a, out_b) = instruction.brute_force_inverse_range(i.clone());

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
                if ranges.last().is_some_and(|r| r.end == o.start) {
                    ranges.last_mut().unwrap().end = o.end;
                } else {
                    ranges.push(o);
                }
            }

            // for r in ranges.iter() {
            // println!("{r:?}");
            // }

            // set = output.drain_sorted().dedup().collect::<BinaryHeap<_>>();
        }

        ranges.into_iter().map(|r| r.end - r.start).sum::<i64>() as usize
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
        let alternative = self.inverse_range(acc.clone());
        return alternative;

        let mut result = Vec::new();
        for i in acc.clone() {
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
            if output.last().is_some_and(|o| o.end == r.start) {
                output.last_mut().unwrap().end = r.end;
            } else {
                output.push(r);
            }
        }
        // dbg!(&output);
        assert!(output.len() <= 2);

        let mut it = output.into_iter();
        let result = (it.next(), it.next());

        let alternative = self.inverse_range(acc.clone());
        let alternative = unify(alternative);
        let result = unify(result);

        assert_eq!(result, alternative, "DOEs NOT AGREE on {self:?} {:?}", acc);

        result
    }

    fn inverse_range(&self, acc: Range<Number>) -> (Option<Range<Number>>, Option<Range<Number>>) {
        if let Some(condition) = self.condition {
            let original = acc.clone();
            let inverse_candidate = self.operation.inverse_range(acc);

            // of those we need to cut the original to that potion, which does not fit the conditoin
            //
            // and the inverse candidate needs to be cut to that portion, whcih does ift the
            // conditoin

            let original = range_overlap(original, condition.as_inverse_range());
            // dbg!(&inverse_candidate);
            let inverse_candidate = range_overlap(inverse_candidate, condition.as_range());
            // dbg!(&inverse_candidate);

            let original = if original.is_empty() {
                None
            } else {
                Some(original)
            };
            let inverse_candidate = if inverse_candidate.is_empty() {
                None
            } else {
                Some(inverse_candidate)
            };

            (original, inverse_candidate)
        } else {
            (Some(self.operation.inverse_range(acc)), None)
        }
    }
}

fn range_overlap(a: Range<Number>, b: Range<Number>) -> Range<Number> {
    let start = std::cmp::max(a.start, b.start);
    let end = std::cmp::min(a.end, b.end);
    start..end
}

fn unify(
    (a, b): (Option<Range<Number>>, Option<Range<Number>>),
) -> (Option<Range<Number>>, Option<Range<Number>>) {
    match (a, b) {
        (None, None) => (None, None),
        (Some(a), Some(b)) => {
            let smaller = if a.start < b.start {
                a.clone()
            } else {
                b.clone()
            };
            let larger = if a.start < b.start { b } else { a };

            if larger.start <= smaller.end {
                (Some(smaller.start..larger.end), None)
            } else {
                (Some(smaller), Some(larger))
            }
        }
        (None, a) => (a, None),
        (a, None) => (a, None),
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
                let start = *x - acc.end + 1;
                let end = *x - acc.start + 1;

                start..end
                // let min = std::cmp::min(*x - acc.start, *x - acc.end);
                // let max = std::cmp::max(*x - acc.start, *x - acc.end);
                // min..max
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

    fn as_range(&self) -> Range<Number> {
        match self {
            // TODO MAX constant is ugly here
            Condition::GreaterThan(g) => (g + 1)..Number::MAX,
            Condition::LessThan(l) => Number::MIN..*l,
        }
    }

    // TODO as naming
    fn as_inverse_range(&self) -> Range<Number> {
        match self {
            // TODO MAX constant is ugly here
            // TODO these are wrong because MAX is not contined
            Condition::GreaterThan(g) => Number::MIN..(g + 1),
            Condition::LessThan(l) => *l..Number::MAX,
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
        // assert_eq!(list[1].operation, Operation::SubtractFrom(1538));
        // assert_eq!(list[2].condition.unwrap(), Condition::GreaterThan(1055));
        // assert_eq!(list.pi(), 3545);
        assert_eq!(list.count_starts(2026), 40);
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

        assert_eq!(instruction.inverse(16), (None, Some(12)));

        let instruction = Instruction {
            operation: Operation::Add(4),
            condition: Some(Condition::LessThan(10)),
        };
        assert_eq!(instruction.inverse(8), (None, Some(4)));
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
        assert_eq!(instruction.inverse(5), (Some(5), None));
        assert_eq!(instruction.inverse(4), (Some(4), Some(6)));
        assert_eq!(instruction.inverse(10), (None, None));
        assert_eq!(instruction.inverse(0), (Some(0), Some(10)));
    }

    #[test]
    fn test_operation_inverse_range() {
        let o = Operation::Add(10);
        assert_eq!(o.inverse_range(42..50), 32..40);

        let o = Operation::SubtractFrom(10);
        assert_eq!(o.inverse_range(9..13), -2..2);
        // assert_eq!(o.inverse_range(10..11), 0..1);
        // assert_eq!(o.inverse_range(10..11), 0..1);
    }

    #[test]
    fn test_instruction_inverse_range() {
        let i = Instruction {
            operation: Operation::Add(10),
            condition: Some(Condition::LessThan(20)),
        };
        assert_eq!(i.brute_force_inverse_range(0..1), (Some(-10..-9), None));
        assert_eq!(i.brute_force_inverse_range(5..6), (Some(-5..-4), None));
        assert_eq!(i.brute_force_inverse_range(10..19), (Some(0..9), None));
        assert_eq!(
            i.brute_force_inverse_range(20..21),
            (Some(10..11), Some(20..21))
        );
        assert_eq!(i.brute_force_inverse_range(10..30), (Some(0..30), None));
        assert_eq!(i.brute_force_inverse_range(10..30), (Some(0..30), None));

        // TODO use parsing in tests
        // if < 20, then -1
        let i = Instruction {
            operation: Operation::Add(-1),
            condition: Some(Condition::LessThan(20)),
        };
        // numbers below 20 are reduced by one
        assert_eq!((Some(1..11), None), i.brute_force_inverse_range(0..10));
        // numbers above 20 are not changed
        assert_eq!((Some(30..40), None), i.brute_force_inverse_range(30..40));
        // crazy case
        assert_eq!((Some(19..20), None), i.brute_force_inverse_range(18..19));
        assert_eq!((Some(20..21), None), i.brute_force_inverse_range(20..21));
        assert_eq!((Some(21..22), None), i.brute_force_inverse_range(21..22));
        assert_eq!((Some(19..22), None), i.brute_force_inverse_range(18..22));

        let i = Instruction {
            operation: Operation::SubtractFrom(0),
            condition: None,
        };
        assert_eq!(
            (Some(-123..456), None),
            i.brute_force_inverse_range(-455..124)
        );

        // if < 10, then 0 - acc
        let i = Instruction {
            operation: Operation::SubtractFrom(0),
            condition: Some(Condition::LessThan(10)),
        };
        assert_eq!(i.inverse(0), (None, Some(0)));
        assert_eq!(i.inverse(1), (None, Some(-1)));
        assert_eq!(i.inverse(-1), (None, Some(1)));
        assert_eq!(i.inverse(10), (Some(10), Some(-10)));
        assert_eq!(i.inverse(-9), (None, Some(9)));
        assert_eq!(i.inverse(-10), (None, None));
        // numbers below 20 are reduced by one
        // assert_eq!((Some(-19), None), i.inverse(19));
        assert_eq!((Some(0..1), None), i.brute_force_inverse_range(0..1));
        assert_eq!((Some(-1..1), None), i.brute_force_inverse_range(0..2));
        assert_eq!((Some(0..10), None), i.brute_force_inverse_range(-9..1));
        assert_eq!((Some(0..10), None), i.brute_force_inverse_range(-20..1));
        assert_eq!(
            (Some(-11..-9), Some(10..12)),
            i.brute_force_inverse_range(10..12)
        );

        println!("-----------------------------");
        let i = Instruction {
            operation: Operation::Add(1),
            condition: Some(Condition::GreaterThan(2380)),
        };
        assert_eq!(i.inverse(2380), (Some(2380), None));
        assert_eq!(i.inverse(2381), (None, None));
        assert_eq!(i.inverse(2384), (None, Some(2383)));
        assert_eq!(i.inverse(2385), (None, Some(2384)));
        assert_eq!(
            i.brute_force_inverse_range(2380..2382),
            (Some(2380..2381), None)
        );
        assert_eq!(
            i.brute_force_inverse_range(2384..2386),
            (Some(2383..2385), None)
        );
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
