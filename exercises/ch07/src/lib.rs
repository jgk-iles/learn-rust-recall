//! Chapter 7: Modules, crates and tests.
//!
//! Everything below works, but it all lives in one file and nothing is
//! organised. `tests/api.rs` expects this layout:
//!
//! - `src/card.rs`  -> module `card` with `Card`
//! - `src/deck.rs`  -> module `deck` with `Deck`
//! - `src/parse.rs` -> module `parse` with `parse_deck`
//! - `Card` and `Deck` also re-exported from the crate root
//! - `is_skippable` stays private to `parse`
//!
//! Move the code, add `mod` and `pub use` lines here, and fix the paths
//! until `cargo test -p ch07` passes. Until then the integration test will
//! not even compile; that is expected.

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub front: String,
    pub back: String,
}

impl Card {
    pub fn new(front: &str, back: &str) -> Card {
        Card {
            front: front.to_string(),
            back: back.to_string(),
        }
    }
}

#[derive(Debug, Default)]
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
}

pub fn parse_deck(text: &str) -> Result<Vec<Card>, usize> {
    let mut cards = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if is_skippable(line) {
            continue;
        }
        let (front, back) = line.split_once('\t').ok_or(i + 1)?;
        cards.push(Card::new(front.trim(), back.trim()));
    }
    Ok(cards)
}

fn is_skippable(line: &str) -> bool {
    let t = line.trim();
    t.is_empty() || t.starts_with('#')
}
