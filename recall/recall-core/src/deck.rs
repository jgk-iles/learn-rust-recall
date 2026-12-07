use std::collections::BTreeMap;

use crate::card::Card;

/// A named collection of cards.
#[derive(Debug, Default, Clone)]
pub struct Deck {
    pub name: String,
    cards: Vec<Card>,
}

impl Deck {
    pub fn new(name: &str) -> Deck {
        Deck {
            name: name.to_string(),
            cards: Vec::new(),
        }
    }

    pub fn from_cards(name: &str, cards: Vec<Card>) -> Deck {
        Deck {
            name: name.to_string(),
            cards,
        }
    }

    pub fn add(&mut self, card: Card) {
        self.cards.push(card);
    }

    pub fn cards(&self) -> &[Card] {
        &self.cards
    }

    pub fn len(&self) -> usize {
        self.cards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }

    /// Cards whose front or back contains `query`, ignoring case.
    pub fn search(&self, query: &str) -> Vec<&Card> {
        let q = query.to_lowercase();
        self.cards
            .iter()
            .filter(|c| c.front.to_lowercase().contains(&q) || c.back.to_lowercase().contains(&q))
            .collect()
    }

    /// How many cards carry each tag, sorted by tag name.
    pub fn tag_counts(&self) -> BTreeMap<&str, usize> {
        let mut counts = BTreeMap::new();
        for tag in self.cards.iter().flat_map(|c| &c.tags) {
            *counts.entry(tag.as_str()).or_insert(0) += 1;
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Deck {
        let mut deck = Deck::new("sample");
        deck.add(Card::new("hola", "hello").with_tags(&["spanish"]));
        deck.add(Card::new("Vec", "a growable array").with_tags(&["rust", "std"]));
        deck.add(Card::new("String", "an owned, growable string").with_tags(&["rust"]));
        deck
    }

    #[test]
    fn search_ignores_case() {
        let deck = sample();
        assert_eq!(deck.search("GROWABLE").len(), 2);
        assert!(deck.search("nothing").is_empty());
    }

    #[test]
    fn counts_tags() {
        let deck = sample();
        let counts = deck.tag_counts();
        assert_eq!(counts.get("rust"), Some(&2));
        assert_eq!(
            counts.keys().copied().collect::<Vec<_>>(),
            ["rust", "spanish", "std"]
        );
    }
}
