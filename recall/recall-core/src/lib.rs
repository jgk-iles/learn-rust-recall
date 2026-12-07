//! Recall's core: everything that is not input or output.
//!
//! State at the end of Part 1. Later chapters add a scheduler (8), dates
//! (9), storage (10) and change sets (12) here.

pub mod card;
pub mod deck;
pub mod parse;
pub mod stats;

pub use card::{Card, Rating};
pub use deck::Deck;
pub use parse::{DeckError, LineError, parse_deck};
pub use stats::SessionStats;
