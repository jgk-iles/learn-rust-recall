//! Chapter 4: Structs, enums and match.

/// One flashcard.
#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub front: String,
    pub back: String,
}

impl Card {
    /// Build a card from two string slices.
    pub fn new(front: &str, back: &str) -> Card {
        // ✂ fill both fields with owned Strings
        Card {
            front: front.to_string(),
            back: back.to_string(),
        }
        // ✂ end
    }

    /// A new card with front and back swapped. `self` is borrowed, so the
    /// original card is untouched.
    pub fn reversed(&self) -> Card {
        // ✂ clone the fields into a new Card the other way round
        Card {
            front: self.back.clone(),
            back: self.front.clone(),
        }
        // ✂ end
    }
}

/// How well you remembered a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rating {
    Again,
    Hard,
    Good,
    Easy,
}

impl Rating {
    /// Map a key press to a rating: '1' Again, '2' Hard, '3' Good, '4' Easy.
    /// Anything else is `None`.
    pub fn from_key(key: char) -> Option<Rating> {
        // ✂ match on the char, with a `_` arm for everything else
        match key {
            '1' => Some(Rating::Again),
            '2' => Some(Rating::Hard),
            '3' => Some(Rating::Good),
            '4' => Some(Rating::Easy),
            _ => None,
        }
        // ✂ end
    }

    /// Did you remember it at all? Everything except Again is a pass.
    pub fn is_pass(self) -> bool {
        // ✂ matches! or a match with two arms
        !matches!(self, Rating::Again)
        // ✂ end
    }
}

/// Where a card is in its life.
#[derive(Debug, Clone, PartialEq)]
pub enum CardState {
    New,
    Learning { step: u8 },
    Review { interval_days: u32 },
}

impl CardState {
    /// A short description for the UI:
    /// - New: "new"
    /// - Learning: "learning (step N)"
    /// - Review with interval 1: "review in 1 day"
    /// - Review otherwise: "review in N days"
    pub fn describe(&self) -> String {
        // ✂ match on &self and pull the data out of each variant
        match self {
            CardState::New => String::from("new"),
            CardState::Learning { step } => format!("learning (step {step})"),
            CardState::Review { interval_days: 1 } => String::from("review in 1 day"),
            CardState::Review { interval_days } => format!("review in {interval_days} days"),
        }
        // ✂ end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards() {
        let card = Card::new("hola", "hello");
        assert_eq!(card.front, "hola");
        let rev = card.reversed();
        assert_eq!(rev, Card::new("hello", "hola"));
        assert_eq!(card.back, "hello"); // the original is still usable
    }

    #[test]
    fn keys_to_ratings() {
        assert_eq!(Rating::from_key('1'), Some(Rating::Again));
        assert_eq!(Rating::from_key('3'), Some(Rating::Good));
        assert_eq!(Rating::from_key('4'), Some(Rating::Easy));
        assert_eq!(Rating::from_key('x'), None);
    }

    #[test]
    fn passes() {
        assert!(!Rating::Again.is_pass());
        assert!(Rating::Hard.is_pass());
        assert!(Rating::Easy.is_pass());
    }

    #[test]
    fn states() {
        assert_eq!(CardState::New.describe(), "new");
        assert_eq!(
            CardState::Learning { step: 2 }.describe(),
            "learning (step 2)"
        );
        assert_eq!(
            CardState::Review { interval_days: 1 }.describe(),
            "review in 1 day"
        );
        assert_eq!(
            CardState::Review { interval_days: 12 }.describe(),
            "review in 12 days"
        );
    }
}
