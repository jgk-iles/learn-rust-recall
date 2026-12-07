//! Chapter 7: Modules, crates and tests. (Solution)
//!
//! The same code as the starter, split into modules with a deliberate
//! public API.

pub mod card;
pub mod deck;
pub mod parse;

pub use card::Card;
pub use deck::Deck;
