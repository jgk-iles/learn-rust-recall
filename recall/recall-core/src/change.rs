//! Changes with an author.
//!
//! Every write to a [`Store`](crate::Store) is recorded as a [`ChangeSet`]:
//! who made it, when, why, and exactly what changed, with enough detail to
//! put things back. That log is what makes undo possible here, and what lets
//! an agent propose changes for you to accept in Part 4.

use std::fmt;
use std::str::FromStr;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::card::{Card, Rating};
use crate::review::ReviewState;

pub type CardId = i64;

/// A card as stored: its id, deck and review state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StoredCard {
    pub id: CardId,
    pub deck: String,
    pub card: Card,
    pub state: Option<ReviewState>,
}

/// Who made a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Author {
    User,
    Agent(String),
}

impl fmt::Display for Author {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Author::User => f.write_str("user"),
            Author::Agent(name) => write!(f, "agent:{name}"),
        }
    }
}

#[derive(Debug, PartialEq, thiserror::Error)]
#[error("unknown author `{0}`: expected `user` or `agent:<name>`")]
pub struct ParseAuthorError(String);

impl FromStr for Author {
    type Err = ParseAuthorError;

    fn from_str(s: &str) -> Result<Author, ParseAuthorError> {
        match s.split_once(':') {
            None if s == "user" => Ok(Author::User),
            Some(("agent", name)) if !name.is_empty() => Ok(Author::Agent(name.to_string())),
            _ => Err(ParseAuthorError(s.to_string())),
        }
    }
}

/// One change to the collection, with what it replaced.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Change {
    Add(StoredCard),
    Delete(StoredCard),
    Edit {
        id: CardId,
        before: Card,
        after: Card,
    },
    Review {
        id: CardId,
        rating: Rating,
        before: Option<ReviewState>,
        after: ReviewState,
    },
}

impl Change {
    pub fn card_id(&self) -> CardId {
        match self {
            Change::Add(c) | Change::Delete(c) => c.id,
            Change::Edit { id, .. } | Change::Review { id, .. } => *id,
        }
    }
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Change::Add(c) => write!(f, "add #{} to {}: {}", c.id, c.deck, c.card.front),
            Change::Delete(c) => write!(f, "delete #{}: {}", c.id, c.card.front),
            Change::Edit { id, after, .. } => write!(f, "edit #{id}: {}", after.front),
            Change::Review { id, rating, .. } => write!(f, "review #{id}: {rating}"),
        }
    }
}

/// A group of changes made together, which undo treats as one.
#[derive(Debug, Clone, PartialEq)]
pub struct ChangeSet {
    pub id: i64,
    pub at: Timestamp,
    pub author: Author,
    pub message: String,
    pub changes: Vec<Change>,
    pub undone: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authors_round_trip() {
        for author in [Author::User, Author::Agent("claude".into())] {
            assert_eq!(author.to_string().parse::<Author>(), Ok(author));
        }
        assert!("agent:".parse::<Author>().is_err());
        assert!("bob".parse::<Author>().is_err());
    }

    #[test]
    fn changes_serialize() {
        let change = Change::Edit {
            id: 3,
            before: Card::new("hola", "hi"),
            after: Card::new("hola", "hello"),
        };
        let json = serde_json::to_string(&change).unwrap();
        assert!(json.starts_with(r#"{"Edit":{"id":3"#));
        assert_eq!(serde_json::from_str::<Change>(&json).unwrap(), change);
        assert_eq!(change.to_string(), "edit #3: hola");
    }
}
