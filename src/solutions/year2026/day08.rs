pub fn solution(_input: String) -> (String, String) {
    let mut input = Input {
        seed: "krdhjtcf".to_string(),
        start: 1589,
        length: 16,
    };

    (input.run(), "".to_string())
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_step() {
        assert_eq!(step("abcde", 1), "abcdea");
        assert_eq!(step("abcdea", 2), "abcdeacb");
    }

    #[test]
    fn test_parse_example() {
        let mut input = Input {
            seed: "abcde".to_string(),
            start: 60,
            length: 8,
        };
        assert_eq!(input.run(), "dceacbed");
    }
}
