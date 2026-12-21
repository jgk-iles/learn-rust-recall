use std::fmt;

use serde::{Deserialize, Serialize};

/// One flashcard.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub front: String,
    pub back: String,
    pub tags: Vec<String>,
}

impl Card {
    pub fn new(front: &str, back: &str) -> Card {
        Card {
            front: front.to_string(),
            back: back.to_string(),
            tags: Vec::new(),
        }
    }

    /// Builder-style helper: `Card::new("a", "b").with_tags(&["x"])`.
    pub fn with_tags(mut self, tags: &[&str]) -> Card {
        self.tags = tags.iter().map(|t| t.to_string()).collect();
        self
    }
}

/// How well you remembered a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rating {
    Again,
    Hard,
    Good,
    Easy,
}

impl Rating {
    pub const ALL: [Rating; 4] = [Rating::Again, Rating::Hard, Rating::Good, Rating::Easy];

    /// '1' Again, '2' Hard, '3' Good, '4' Easy.
    pub fn from_key(key: char) -> Option<Rating> {
        match key {
            '1' => Some(Rating::Again),
            '2' => Some(Rating::Hard),
            '3' => Some(Rating::Good),
            '4' => Some(Rating::Easy),
            _ => None,
        }
    }

    pub fn is_pass(self) -> bool {
        !matches!(self, Rating::Again)
    }

    /// 1 for Again up to 4 for Easy: the number FSRS's formulas use.
    pub fn grade(self) -> u8 {
        self as u8 + 1
    }

    pub fn label(self) -> &'static str {
        match self {
            Rating::Again => "Again",
            Rating::Hard => "Hard",
            Rating::Good => "Good",
            Rating::Easy => "Easy",
        }
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}  ->  {}", self.front, self.back)
    }
}

impl fmt::Display for Rating {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_round_trip() {
        for (i, r) in Rating::ALL.iter().enumerate() {
            let key = char::from_digit(i as u32 + 1, 10).unwrap();
            assert_eq!(Rating::from_key(key), Some(*r));
        }
        assert_eq!(Rating::from_key('5'), None);
    }

    #[test]
    fn displays() {
        assert_eq!(Card::new("hola", "hello").to_string(), "hola  ->  hello");
        assert_eq!(format!("{}", Rating::Good), "Good");
        assert_eq!(Rating::Easy.grade(), 4);
    }
}
