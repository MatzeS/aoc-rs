use std::collections::HashMap;

use chumsky::prelude::*;
use itertools::Itertools;

pub fn solution(input: String) -> (String, String) {
    let input = parse_input(input.as_str());
    let shovel = input.locate("SHOVEL").unwrap();
    let x = input.find_giant_x();

    (
        format!("{},{}", shovel.0, shovel.1),
        format!("{},{}", x.0, x.1),
    )
}

type Coordinates = (i32, i32);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Instruction {
    location: String,
    reference: Reference,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Reference {
    At(Coordinates),
    From(Coordinates, String),
    Between(String, String),
}

#[derive(Debug, Clone)]
struct InstructionList(Vec<Instruction>);

impl InstructionList {
    fn locate(&self, location: &str) -> Option<Coordinates> {
        let instruction = self.0.iter().find(|i| i.location == location)?;
        match instruction.reference {
            Reference::At(c) => Some(c),
            Reference::From((dx, dy), ref l) => {
                let (x, y) = self.locate(l.as_str())?;
                Some((x + dx, y + dy))
            }
            Reference::Between(ref a, ref b) => {
                let (ax, ay) = self.locate(a)?;
                let (bx, by) = self.locate(b)?;

                let dx = bx - ax;
                let dy = by - ay;

                Some((ax + dx / 2, ay + dy / 2))
            }
        }
    }

    fn find_giant_x(&self) -> Coordinates {
        let points: HashMap<String, usize> = self
            .0
            .iter()
            .flat_map(|i| match &i.reference {
                Reference::At(_) => vec![i.location.clone()],
                Reference::From(_, l) => vec![i.location.clone(), l.clone()],
                Reference::Between(a, b) => vec![i.location.clone(), a.clone(), b.clone()],
            })
            .sorted()
            .unique()
            .enumerate()
            .map(|(index, name)| (name.clone(), index))
            .collect();

        let instructions = &self.0;
        let rows = instructions.len();
        let cols = points.len();
        let mut matrix = nalgebra::DMatrix::<f32>::zeros(rows, cols);
        let mut vector = nalgebra::DMatrix::<f32>::zeros(rows, 2);

        for (index, instruction) in instructions.iter().enumerate() {
            let instruction_location_column = points[&instruction.location];

            match &instruction.reference {
                Reference::At(c) => {
                    matrix[(index, instruction_location_column)] = 1.0;
                    vector[(index, 0)] = c.0 as f32;
                    vector[(index, 1)] = c.1 as f32;
                }
                Reference::From((dx, dy), f) => {
                    matrix[(index, instruction_location_column)] = 1.0;
                    let f_col = points[f];
                    matrix[(index, f_col)] = -1.0;
                    // TODO sign
                    vector[(index, 0)] = *dx as f32;
                    vector[(index, 1)] = *dy as f32;
                }
                Reference::Between(a, b) => {
                    matrix[(index, instruction_location_column)] = 2.0;
                    let a_col = points[a];
                    matrix[(index, a_col)] = -1.0;
                    let b_col = points[b];
                    matrix[(index, b_col)] = -1.0;
                }
            }
        }

        let svd = matrix.svd(true, true);
        let solution = svd.solve(&vector, f32::EPSILON).unwrap();

        let x_index = points["X"];
        let (x, y) = (solution[(x_index, 0)], solution[(x_index, 1)]);
        // println!("{:?}", (x, y));
        let (x, y) = (x.round() as i32, y.round() as i32);
        (x, y)
    }
}

fn location_name<'a>() -> impl Parser<'a, &'a str, String> {
    none_of(" \n")
        .repeated()
        .at_least(1)
        .to_slice()
        .map(str::to_string)
}

fn number<'a>() -> impl Parser<'a, &'a str, i32> {
    just('-')
        .or(just('+'))
        .or_not()
        .then(text::int(10))
        .to_slice()
        .from_str()
        .unwrapped()
}

fn coordinates<'a>() -> impl Parser<'a, &'a str, (i32, i32)> {
    number().then_ignore(just(',')).then(number())
}

fn instruction_list<'a>() -> impl Parser<'a, &'a str, InstructionList> {
    location_name()
        .then_ignore(just(' '))
        .then(choice((
            // E is at 10379,13888
            // G is +0,-0 from H
            // SHOVEL is between F and C
            just("is at ").ignore_then(coordinates()).map(Reference::At),
            just("is ")
                .ignore_then(coordinates())
                .then_ignore(just(" from "))
                .then(location_name())
                .map(|(c, l)| Reference::From(c, l)),
            just("is between ")
                .ignore_then(location_name())
                .then_ignore(just(" and "))
                .then(location_name())
                .map(|(a, b)| Reference::Between(a, b)),
        )))
        .map(|(location, reference)| Instruction {
            location: location.to_string(),
            reference,
        })
        .separated_by(just('\n'))
        .collect::<Vec<_>>()
        .map(InstructionList)
}

// //  TODO you could build this as str references instead of small strings
fn parse_input(input: &str) -> InstructionList {
    // TODO lines iterator
    instruction_list()
        .parse(input.trim())
        .into_result()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    // const EXAMPLE: &str = "A is at 10606,13707\nG is 0,0 from H\nF is at 9960,13817";

    #[test]
    fn test_parse_example() {
        let input = parse_input(EXAMPLE);
        // TODO deref accessor
        assert_eq!(input.0[0].location, "A");
        assert_eq!(input.0[0].reference, Reference::At((10606, 13707)));
        assert_eq!(input.0[1].location, "B");
        assert_eq!(
            input.0[1].reference,
            Reference::From((17, -161), "A".to_string())
        );
        assert_eq!(input.0[4].location, "SHOVEL");
        assert_eq!(
            input.0[4].reference,
            Reference::Between("F".to_string(), "C".to_string())
        );
    }

    #[test]
    fn test_example() {
        let input = parse_input(EXAMPLE);
        let (x, y) = input.locate("SHOVEL").unwrap();
        assert_eq!(x, 10185);
        assert_eq!(y, 13797);
    }
}
