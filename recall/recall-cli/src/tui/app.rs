//! The study screen's state, with no terminal in sight.
//!
//! [`App::handle`] takes a key and returns an [`Action`] for the event loop
//! to carry out (save a review, undo, quit). Keeping the decisions here and
//! the side effects in the loop means every key can be unit tested.

use ratatui::crossterm::event::KeyCode;
use recall_core::{CardId, Rating, SessionStats, StoredCard};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    None,
    Rate(CardId, Rating),
    Undo,
    Quit,
}

#[derive(Debug)]
pub struct App {
    cards: Vec<StoredCard>,
    pos: usize,
    revealed: bool,
    ratings: Vec<Rating>,
}

impl App {
    pub fn new(cards: Vec<StoredCard>) -> App {
        App {
            cards,
            pos: 0,
            revealed: false,
            ratings: Vec::new(),
        }
    }

    /// The card being studied, or `None` once the session is over.
    pub fn current(&self) -> Option<&StoredCard> {
        self.cards.get(self.pos)
    }

    pub fn is_revealed(&self) -> bool {
        self.revealed
    }

    /// (position, total), counting from 1.
    pub fn progress(&self) -> (usize, usize) {
        ((self.pos + 1).min(self.cards.len()), self.cards.len())
    }

    pub fn stats(&self) -> SessionStats {
        let mut stats = SessionStats::default();
        for &r in &self.ratings {
            stats.record(r);
        }
        stats
    }

    pub fn handle(&mut self, key: KeyCode) -> Action {
        match key {
            KeyCode::Char('q') | KeyCode::Esc => return Action::Quit,
            KeyCode::Char('u') => return self.undo(),
            _ => {}
        }
        let Some(card) = self.current() else {
            return Action::None;
        };
        let id = card.id;
        match key {
            KeyCode::Char(' ') | KeyCode::Enter if !self.revealed => {
                self.revealed = true;
                Action::None
            }
            KeyCode::Char(c) if self.revealed => match Rating::from_key(c) {
                Some(rating) => {
                    self.ratings.push(rating);
                    self.pos += 1;
                    self.revealed = false;
                    Action::Rate(id, rating)
                }
                None => Action::None,
            },
            _ => Action::None,
        }
    }

    fn undo(&mut self) -> Action {
        if self.ratings.pop().is_none() {
            return Action::None;
        }
        self.pos -= 1;
        self.revealed = false;
        Action::Undo
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use recall_core::Card;

    fn app() -> App {
        let cards = (1..=2)
            .map(|id| StoredCard {
                id,
                deck: "d".into(),
                card: Card::new(&format!("front {id}"), &format!("back {id}")),
                state: None,
            })
            .collect();
        App::new(cards)
    }

    fn press(app: &mut App, keys: &str) -> Vec<Action> {
        keys.chars().map(|c| app.handle(KeyCode::Char(c))).collect()
    }

    #[test]
    fn reveal_then_rate() {
        let mut app = app();
        // Rating before revealing does nothing.
        assert_eq!(app.handle(KeyCode::Char('3')), Action::None);
        assert_eq!(app.handle(KeyCode::Enter), Action::None);
        assert!(app.is_revealed());
        assert_eq!(
            app.handle(KeyCode::Char('3')),
            Action::Rate(1, Rating::Good)
        );
        assert_eq!(app.current().unwrap().id, 2);
        assert!(!app.is_revealed());
    }

    #[test]
    fn finishes() {
        let mut app = app();
        press(&mut app, " 4 1");
        assert!(app.current().is_none());
        assert_eq!(app.progress(), (2, 2));
        assert_eq!(app.stats().passed(), 1);
        assert_eq!(app.handle(KeyCode::Char(' ')), Action::None);
        assert_eq!(app.handle(KeyCode::Char('q')), Action::Quit);
    }

    #[test]
    fn undo_steps_back() {
        let mut app = app();
        assert_eq!(app.handle(KeyCode::Char('u')), Action::None);
        press(&mut app, " 3");
        assert_eq!(app.handle(KeyCode::Char('u')), Action::Undo);
        assert_eq!(app.current().unwrap().id, 1);
        assert_eq!(app.stats().reviewed, 0);
    }
}
