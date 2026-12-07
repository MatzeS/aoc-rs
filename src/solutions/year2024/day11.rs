use std::{collections::HashMap, str::FromStr};

type Count = usize;

// TODO u8 is blinks
type Cache = HashMap<(Stone, u8), Count>;

pub fn solution(input: String) -> (String, String) {
    let stones: Stones = input.parse().unwrap();
    let mut cache = HashMap::new();
    let a = stones.number_of_stones_after_blinks(25, &mut cache);
    let b = stones.number_of_stones_after_blinks(75, &mut cache);
    (a.to_string(), b.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Stone(u64);

impl Stone {
    fn has_even_digits(&self) -> bool {
        format!("{}", self.0).len() % 2 == 0
    }

    fn split(&self) -> (Stone, Stone) {
        let text = format!("{}", self.0);
        let (l, r) = text.split_at(text.len() / 2);
        let l = l.parse().unwrap();
        let r = r.parse().unwrap();
        (Stone(l), Stone(r))
    }

    fn blink(&self) -> (Stone, Option<Stone>) {
        if self.0 == 0 {
            (Stone(1), None)
        } else if self.has_even_digits() {
            let (l, r) = self.split();
            (l, Some(r))
        } else {
            (Stone(self.0 * 2024), None)
        }
    }

    fn number_of_stones_after_blinks(&self, blinks: u8, cache: &mut Cache) -> Count {
        if blinks == 0 {
            return 1;
        }

        if let Some(c) = cache.get(&(*self, blinks)) {
            return *c;
        }

        let (l, r) = self.blink();
        let result = l.number_of_stones_after_blinks(blinks - 1, cache)
            + r.map(|r| r.number_of_stones_after_blinks(blinks - 1, cache))
                .unwrap_or(0);

        cache.insert((*self, blinks), result);

        result
    }
}

struct Stones(Vec<Stone>);

impl Stones {
    #[allow(dead_code)]
    fn blink(&mut self) {
        let mut result = Vec::new();
        for s in self.0.iter() {
            let (a, b) = s.blink();
            result.push(a);
            if let Some(b) = b {
                result.push(b);
            }
        }

        self.0 = result;
    }

    #[allow(dead_code)]
    fn count(&mut self) -> Count {
        self.0.len()
    }

    fn number_of_stones_after_blinks(&self, blinks: u8, cache: &mut Cache) -> Count {
        self.0
            .iter()
            .map(|e| e.number_of_stones_after_blinks(blinks, cache))
            .sum()
    }
}

impl FromStr for Stones {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut stones = Vec::new();
        for e in s.trim().split(' ') {
            stones.push(Stone(e.parse().unwrap()));
        }
        Ok(Stones(stones))
    }
}

impl std::fmt::Display for Stone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::fmt::Display for Stones {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use itertools::Itertools;
        write!(f, "{}", self.0.iter().format(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_even_digits() {
        assert!(!Stone(0).has_even_digits());
        assert!(!Stone(2).has_even_digits());
        assert!(Stone(10).has_even_digits());
        assert!(!Stone(101).has_even_digits());
        assert!(Stone(1010).has_even_digits());
    }

    #[test]
    fn test_split() {
        assert_eq!(Stone(10).split(), (Stone(1), Stone(0)));
        assert_eq!(Stone(11).split(), (Stone(1), Stone(1)));
        assert_eq!(Stone(1010).split(), (Stone(10), Stone(10)));
    }

    #[test]
    fn test_blink() {
        assert_eq!(Stone(0).blink(), (Stone(1), None));
        assert_eq!(Stone(1).blink(), (Stone(2024), None));
        assert_eq!(Stone(10).blink(), (Stone(1), Some(Stone(0))));
        assert_eq!(Stone(99).blink(), (Stone(9), Some(Stone(9))));
        assert_eq!(Stone(999).blink(), (Stone(2021976), None));
    }

    const EXAMPLE: &str = "125 17";

    #[test]
    fn test_example() {
        let mut stones: Stones = EXAMPLE.parse().unwrap();
        assert_eq!(stones.to_string(), EXAMPLE);

        stones.blink();
        assert_eq!(stones.to_string(), "253000 1 7");
        stones.blink();
        assert_eq!(stones.to_string(), "253 0 2024 14168");
        stones.blink();
        assert_eq!(stones.to_string(), "512072 1 20 24 28676032");
        stones.blink();
        assert_eq!(stones.to_string(), "512 72 2024 2 0 2 4 2867 6032");
        stones.blink();
        assert_eq!(
            stones.to_string(),
            "1036288 7 2 20 24 4048 1 4048 8096 28 67 60 32"
        );
        stones.blink();
        assert_eq!(
            stones.to_string(),
            "2097446912 14168 4048 2 0 2 4 40 48 2024 40 48 80 96 2 8 6 7 6 0 3 2"
        );
    }
}
