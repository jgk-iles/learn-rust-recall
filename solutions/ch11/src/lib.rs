//! Chapter 11: A real CLI and TUI.
//!
//! `cli` describes the command line with clap (done for you: read it, then
//! read its tests). `app` is the study screen's state machine and `ui` draws
//! it with ratatui. Both are pure, so they are tested without a terminal.

pub mod app;
pub mod cli;
pub mod ui;

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub id: u32,
    pub front: String,
    pub back: String,
}

impl Card {
    pub fn new(id: u32, front: &str, back: &str) -> Card {
        Card {
            id,
            front: front.into(),
            back: back.into(),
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

impl Rating {
    pub fn from_key(key: char) -> Option<Rating> {
        match key {
            '1' => Some(Rating::Again),
            '2' => Some(Rating::Hard),
            '3' => Some(Rating::Good),
            '4' => Some(Rating::Easy),
            _ => None,
        }
    }
}
