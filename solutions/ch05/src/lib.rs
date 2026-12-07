//! Chapter 5: Collections and iterators.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub front: String,
    pub back: String,
    pub tags: Vec<String>,
}

impl Card {
    pub fn new(front: &str, back: &str, tags: &[&str]) -> Card {
        Card {
            front: front.to_string(),
            back: back.to_string(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rating {
    Again,
    Hard,
    Good,
    Easy,
}

/// A deck owns its cards.
#[derive(Debug, Default)]
pub struct Deck {
    pub cards: Vec<Card>,
}

impl Deck {
    pub fn new() -> Deck {
        Deck { cards: Vec::new() }
    }

    pub fn add(&mut self, card: Card) {
        // ✂ push onto the Vec
        self.cards.push(card);
        // ✂ end
    }

    pub fn len(&self) -> usize {
        self.cards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    /// Every front, in order, borrowed from the deck.
    pub fn fronts(&self) -> Vec<&str> {
        // ✂ iter().map(...).collect()
        self.cards.iter().map(|c| c.front.as_str()).collect()
        // ✂ end
    }

    /// Cards whose front or back contains `query`, ignoring case.
    pub fn search(&self, query: &str) -> Vec<&Card> {
        // ✂ lower-case the query once, then filter
        let q = query.to_lowercase();
        self.cards
            .iter()
            .filter(|c| c.front.to_lowercase().contains(&q) || c.back.to_lowercase().contains(&q))
            .collect()
        // ✂ end
    }

    /// How many cards carry each tag.
    pub fn tag_counts(&self) -> HashMap<String, usize> {
        // ✂ loop over cards and tags, using the entry API
        let mut counts = HashMap::new();
        for card in &self.cards {
            for tag in &card.tags {
                *counts.entry(tag.clone()).or_insert(0) += 1;
            }
        }
        counts
        // ✂ end
    }
}

/// A summary of one study session.
#[derive(Debug, PartialEq)]
pub struct SessionStats {
    pub reviewed: usize,
    pub passed: usize,
    pub again: usize,
}

impl SessionStats {
    pub fn from_ratings(ratings: &[Rating]) -> SessionStats {
        // ✂ count with iter().filter(...).count()
        let again = ratings.iter().filter(|r| **r == Rating::Again).count();
        SessionStats {
            reviewed: ratings.len(),
            passed: ratings.len() - again,
            again,
        }
        // ✂ end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Deck {
        let mut deck = Deck::new();
        deck.add(Card::new("hola", "hello", &["spanish", "greetings"]));
        deck.add(Card::new("adiós", "goodbye", &["spanish", "greetings"]));
        deck.add(Card::new("Vec", "a growable array", &["rust"]));
        deck
    }

    #[test]
    fn adding() {
        assert_eq!(sample().len(), 3);
        assert!(Deck::new().is_empty());
    }

    #[test]
    fn fronts() {
        assert_eq!(sample().fronts(), vec!["hola", "adiós", "Vec"]);
    }

    #[test]
    fn searching() {
        let deck = sample();
        let hits = deck.search("HELLO");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].front, "hola");
        assert_eq!(deck.search("o").len(), 3);
        assert!(deck.search("zzz").is_empty());
    }

    #[test]
    fn tags() {
        let counts = sample().tag_counts();
        assert_eq!(counts["spanish"], 2);
        assert_eq!(counts["rust"], 1);
        assert_eq!(counts.len(), 3);
    }

    #[test]
    fn stats() {
        use Rating::*;
        let s = SessionStats::from_ratings(&[Good, Again, Easy, Again, Hard]);
        assert_eq!(
            s,
            SessionStats {
                reviewed: 5,
                passed: 3,
                again: 2
            }
        );
    }
}
