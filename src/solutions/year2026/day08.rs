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
            .map(|e| self.origin(e))
            .map(|e| self.seed.get(e..=e).unwrap())
            .collect()
    }

    fn seed_length(&self) -> usize {
        self.seed.len()
    }

    fn read_from(&self, position: usize) -> usize {
        let round = self.required_rounds(position);
        round - 1 + self.index_in_round_copy(position)
    }

    fn required_rounds(&self, position: usize) -> usize {
        for round in 0.. {
            if self.length_after_rounds(round) > position {
                return round;
            }
        }
        unreachable!()
    }

    fn length_after_rounds(&self, rounds: usize) -> usize {
        rounds * (rounds + 1) / 2 + self.seed_length()
    }

    fn index_in_round_copy(&self, position: usize) -> usize {
        let generated_in_round = self.required_rounds(position);
        let length = self.length_after_rounds(generated_in_round);

        length - position - 1
    }

    fn origin(&self, mut position: usize) -> usize {
        while position >= self.seed_length() {
            position = self.read_from(position);
        }
        position
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_index_in_round_copy() {
        let input: PasswordInstructions = EXAMPLE.parse().unwrap();
        // abcdeacbedccaed
        // 000001223334444
        // 012345678901234
        assert_eq!(input.index_in_round_copy(5), 0);
        assert_eq!(input.index_in_round_copy(6), 1);
        assert_eq!(input.index_in_round_copy(7), 0);
        assert_eq!(input.index_in_round_copy(8), 2);
    }

    #[test]
    fn test_has_been_read_from() {
        let input: PasswordInstructions = EXAMPLE.parse().unwrap();
        assert_eq!(input.read_from(5), 0);

        // abcdeacbedc
        // 01234567890
        //   ^       ^
        assert_eq!(input.read_from(7), 1);
        assert_eq!(input.read_from(6), 2);
        assert_eq!(input.read_from(10), 2);

        // abcdeacbedccaed
        // 012345678901234
        assert_eq!(input.read_from(8), 4);
        assert_eq!(input.read_from(9), 3);
    }

    #[test]
    fn test_required_rounds() {
        let input: PasswordInstructions = EXAMPLE.parse().unwrap();
        // abcdeacbedccaed
        // 000001223334444
        // 012345678901234
        assert_eq!(input.required_rounds(0), 0);
        assert_eq!(input.required_rounds(1), 0);
        assert_eq!(input.required_rounds(4), 0);
        assert_eq!(input.required_rounds(5), 1);
        assert_eq!(input.required_rounds(6), 2);
        assert_eq!(input.required_rounds(7), 2);
        assert_eq!(input.required_rounds(8), 3);
        assert_eq!(input.required_rounds(9), 3);
        assert_eq!(input.required_rounds(10), 3);
        assert_eq!(input.required_rounds(11), 4);
        assert_eq!(input.required_rounds(12), 4);
        assert_eq!(input.required_rounds(13), 4);
        assert_eq!(input.required_rounds(14), 4);
        assert_eq!(input.required_rounds(15), 5);
    }

    #[test]
    fn test_length_after_round() {
        let input: PasswordInstructions = EXAMPLE.parse().unwrap();
        // abcdeacbedccaed
        // 000001223334444
        // 012345678901234
        assert_eq!(input.length_after_rounds(0), 5);
        assert_eq!(input.length_after_rounds(1), 6);
        assert_eq!(input.length_after_rounds(2), 8);
        assert_eq!(input.length_after_rounds(3), 11);
        assert_eq!(input.length_after_rounds(4), 15);
    }

    #[test]
    fn test_origin() {
        let input: PasswordInstructions = EXAMPLE.parse().unwrap();
        // abcdeacbedccaed
        // 012345678901234
        assert_eq!(input.origin(11), 2);
        assert_eq!(input.origin(12), 0);
        assert_eq!(input.origin(13), 4);
        assert_eq!(input.origin(14), 3);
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
        assert_eq!(input.seed_length(), 5);
    }
}
