use std::str::FromStr;

pub fn solution(input: String) -> (String, String) {
    let mut input: PasswordInstructions = input.parse().unwrap();
    let part1 = input.clone().generate();
    input.start += 100000000000000;
    let part2 = input.generate_lazy();
    (part1, part2)
}

#[derive(Debug, Clone)]
struct PasswordInstructions {
    seed: String,
    start: usize,
    length: usize,
}

impl FromStr for PasswordInstructions {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let [seed, start, length] = s
            .lines()
            .map(|e| e.split_once(": "))
            .collect::<Option<Vec<_>>>()
            .ok_or(anyhow::anyhow!(
                "Input is malformed, not all lines are splittable at ': '."
            ))?
            .into_iter()
            .map(|e| e.1)
            .collect::<Vec<_>>()
            .try_into()
            .map_err(|e: Vec<&str>| {
                anyhow::anyhow!("Input is malformed, not three elements: {e:?}")
            })?;

        Ok(PasswordInstructions {
            seed: seed.to_string(),
            start: start.parse()?,
            length: length.parse()?,
        })
    }
}

#[derive(Debug, Clone)]
struct PasswordGenerator {
    round: usize,
    buffer: String,
}

impl From<&PasswordInstructions> for PasswordGenerator {
    fn from(value: &PasswordInstructions) -> Self {
        Self {
            round: 0,
            buffer: value.seed.clone(),
        }
    }
}

impl PasswordGenerator {
    fn append_round(&mut self) {
        self.round += 1;
        self.buffer.reserve(self.round);
        self.buffer
            .as_str()
            .chars()
            .skip(self.round - 1)
            .take(self.round)
            .collect::<Vec<_>>()
            // TODO this requries a heap allocation, which could be avoided using unsafe
            .into_iter()
            .rev()
            .for_each(|c| self.buffer.push(c));
    }
}

impl PasswordInstructions {
    fn end(&self) -> usize {
        self.start + self.length
    }

    fn read_password<'a>(&self, buffer: &'a str) -> Option<&'a str> {
        if buffer.len() < self.end() {
            return None;
        }

        Some(&buffer[(self.start - 1)..(self.end() - 1)])
    }

    fn generate(&self) -> String {
        let mut generator = PasswordGenerator::from(self);
        loop {
            if let Some(password) = self.read_password(generator.buffer.as_str()) {
                return password.to_string();
            }
            generator.append_round();
        }
    }

    fn generate_lazy(&self) -> String {
        (0..self.length)
            .map(|e| e + self.start - 1)
            .map(|e| origin(e, self.seed.len()))
            .map(|e| self.seed.get(e..=e).unwrap())
            .collect()
    }
}

fn has_been_read_from(position: usize, seed_length: usize) -> usize {
    let round = required_rounds(position, seed_length);
    round - 1 + index_in_round_copy(position, seed_length)
}

fn required_rounds(position: usize, input_length: usize) -> usize {
    for round in 0.. {
        if length_after_rounds(round, input_length) > position {
            return round;
        }
    }
    unreachable!()
}

fn length_after_rounds(rounds: usize, seed_length: usize) -> usize {
    rounds * (rounds + 1) / 2 + seed_length
}

fn index_in_round_copy(position: usize, seed_length: usize) -> usize {
    let generated_in_round = required_rounds(position, seed_length);
    let length = length_after_rounds(generated_in_round, seed_length);

    length - position - 1
}

fn origin(mut position: usize, seed_length: usize) -> usize {
    while position >= seed_length {
        position = has_been_read_from(position, seed_length);
    }
    position
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_index_in_round_copy() {
        // abcdeacbedccaed
        // 000001223334444
        // 012345678901234
        assert_eq!(index_in_round_copy(5, 5), 0);
        assert_eq!(index_in_round_copy(6, 5), 1);
        assert_eq!(index_in_round_copy(7, 5), 0);
        assert_eq!(index_in_round_copy(8, 5), 2);
    }

    #[test]
    fn test_has_been_read_from() {
        assert_eq!(has_been_read_from(5, 5), 0);

        // abcdeacbedc
        // 01234567890
        //   ^       ^
        assert_eq!(has_been_read_from(7, 5), 1);
        assert_eq!(has_been_read_from(6, 5), 2);
        assert_eq!(has_been_read_from(10, 5), 2);

        // abcdeacbedccaed
        // 012345678901234
        assert_eq!(has_been_read_from(8, 5), 4);
        assert_eq!(has_been_read_from(9, 5), 3);
    }

    #[test]
    fn test_required_rounds() {
        // abcdeacbedccaed
        // 000001223334444
        // 012345678901234
        assert_eq!(required_rounds(0, 5), 0);
        assert_eq!(required_rounds(1, 5), 0);
        assert_eq!(required_rounds(4, 5), 0);
        assert_eq!(required_rounds(5, 5), 1);
        assert_eq!(required_rounds(6, 5), 2);
        assert_eq!(required_rounds(7, 5), 2);
        assert_eq!(required_rounds(8, 5), 3);
        assert_eq!(required_rounds(9, 5), 3);
        assert_eq!(required_rounds(10, 5), 3);
        assert_eq!(required_rounds(11, 5), 4);
        assert_eq!(required_rounds(12, 5), 4);
        assert_eq!(required_rounds(13, 5), 4);
        assert_eq!(required_rounds(14, 5), 4);
        assert_eq!(required_rounds(15, 5), 5);
    }

    #[test]
    fn test_length_after_round() {
        // abcdeacbedccaed
        // 000001223334444
        // 012345678901234
        assert_eq!(length_after_rounds(0, 5), 5);
        assert_eq!(length_after_rounds(1, 5), 6);
        assert_eq!(length_after_rounds(2, 5), 8);
        assert_eq!(length_after_rounds(3, 5), 11);
        assert_eq!(length_after_rounds(4, 5), 15);
    }

    #[test]
    fn test_origin() {
        // abcdeacbedccaed
        // 012345678901234
        assert_eq!(origin(11, 5), 2);
        assert_eq!(origin(12, 5), 0);
        assert_eq!(origin(13, 5), 4);
        assert_eq!(origin(14, 5), 3);
    }

    #[test]
    fn test_append_round() {
        let mut generator = PasswordGenerator {
            round: 0,
            buffer: "abcde".to_string(),
        };
        generator.append_round();
        assert_eq!(generator.buffer, "abcdea");
        generator.append_round();
        assert_eq!(generator.buffer, "abcdeacb");
        generator.append_round();
        generator.append_round();
        assert_eq!(generator.buffer, "abcdeacbedccaed");
    }

    #[test]
    fn test_parse_example() {
        let input = PasswordInstructions {
            seed: "abcde".to_string(),
            start: 60,
            length: 8,
        };
        assert_eq!(input.generate(), "dceacbed");
        assert_eq!(input.generate_lazy(), "dceacbed");
    }

    const EXAMPLE: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8";

    #[test]
    fn test_parse_input() {
        let input: PasswordInstructions = EXAMPLE.parse().unwrap();
        assert_eq!(input.seed, "abcde");
        assert_eq!(input.start, 60);
        assert_eq!(input.length, 8);
        assert_eq!(input.end(), 68);
    }
}
