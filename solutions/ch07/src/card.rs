/// One flashcard.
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
