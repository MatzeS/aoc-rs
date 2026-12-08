pub fn solution(_input: String) -> (String, String) {
    let input = Input {
        seed: "krdhjtcf".to_string(),
        start: 1589,
        length: 16,
    };

    let part1 = input.clone().run();

    let part2 = input.run2(true);

    (part1, part2)
}

#[derive(Debug, Clone)]
struct Input {
    seed: String,
    start: usize,
    length: usize,
}

fn step(input: &str, round: usize) -> String {
    let append = input
        .chars()
        .skip(round - 1)
        .take(round)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<String>();

    format!("{input}{append}")
}

impl Input {
    fn run2(&self, large: bool) -> String {
        (0..self.length)
            .map(|e| e + self.start - 1 + if large { 100000000000000 } else { 0 })
            .map(|e| origin(e, self.seed.len()))
            .map(|e| self.seed.get(e..=e).unwrap())
            .collect()
    }

    fn run(&mut self) -> String {
        let mut round = 1;
        loop {
            if let Some(password) = self.read_password() {
                return password;
            }
            self.step(round);
            round += 1;
        }
    }

    fn read_password(&self) -> Option<String> {
        let required_length = self.start + self.length;
        if self.seed.len() < required_length {
            return None;
        }

        Some(self.seed[(self.start - 1)..(self.start + self.length - 1)].to_string())
    }

    fn step(&mut self, round: usize) {
        self.seed = step(self.seed.as_str(), round);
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

    // for round in 0.. {
    //     position -= round;
    //     if position < input_length {
    //         return round;
    //     }
    // }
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
    fn test_step() {
        assert_eq!(step("abcde", 1), "abcdea");
        assert_eq!(step("abcdea", 2), "abcdeacb");
    }

    #[test]
    fn test_parse_example() {
        let input = Input {
            seed: "abcde".to_string(),
            start: 60,
            length: 8,
        };
        assert_eq!(input.clone().run(), "dceacbed");
        assert_eq!(input.run2(false), "dceacbed");
        assert_eq!(input.run2(true), "edebcaac")
    }
}
