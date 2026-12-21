//! The study screen's state. `handle` turns a key into an `Action` for the
//! event loop to carry out; it never touches the terminal or the database.

use ratatui::crossterm::event::KeyCode;

use crate::{Card, Rating};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    None,
    Rate(u32, Rating),
    Undo,
    Quit,
}

#[derive(Debug)]
pub struct App {
    pub cards: Vec<Card>,
    pub pos: usize,
    pub revealed: bool,
    pub ratings: Vec<Rating>,
}

impl App {
    pub fn new(cards: Vec<Card>) -> App {
        App {
            cards,
            pos: 0,
            revealed: false,
            ratings: Vec::new(),
        }
    }

    /// The card on screen, or `None` once every card is rated.
    pub fn current(&self) -> Option<&Card> {
        self.cards.get(self.pos)
    }

    /// How many ratings passed (anything but Again).
    pub fn passed(&self) -> usize {
        self.ratings.iter().filter(|r| **r != Rating::Again).count()
    }

    /// - `q` or Esc: quit, at any time.
    /// - `u`: if anything was rated, step back one card (unrevealed), forget
    ///   that rating and return `Undo`; otherwise nothing.
    /// - Space or Enter on a hidden card: reveal it.
    /// - `1` to `4` on a revealed card: record the rating, move to the next
    ///   card (hidden) and return `Rate(card id, rating)`.
    /// - Anything else, including keys after the last card: nothing.
    pub fn handle(&mut self, key: KeyCode) -> Action {
        // ✂ match on the key, with guards on self.revealed
        match key {
            KeyCode::Char('q') | KeyCode::Esc => return Action::Quit,
            KeyCode::Char('u') => {
                if self.ratings.pop().is_none() {
                    return Action::None;
                }
                self.pos -= 1;
                self.revealed = false;
                return Action::Undo;
            }
            _ => {}
        }
        let Some(id) = self.current().map(|c| c.id) else {
            return Action::None;
        };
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
        // ✂ end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::new(vec![
            Card::new(7, "hola", "hello"),
            Card::new(8, "adiós", "goodbye"),
        ])
    }

    fn press(app: &mut App, keys: &str) -> Vec<Action> {
        keys.chars().map(|c| app.handle(KeyCode::Char(c))).collect()
    }

    #[test]
    fn reveal_then_rate() {
        let mut app = app();
        assert_eq!(press(&mut app, "3"), [Action::None]);
        assert!(!app.revealed);
        assert_eq!(app.handle(KeyCode::Enter), Action::None);
        assert!(app.revealed);
        assert_eq!(
            press(&mut app, "x3"),
            [Action::None, Action::Rate(7, Rating::Good)]
        );
        assert_eq!(app.current().unwrap().id, 8);
        assert!(!app.revealed);
    }

    #[test]
    fn to_the_end() {
        let mut app = app();
        press(&mut app, " 4 1");
        assert!(app.current().is_none());
        assert_eq!(app.passed(), 1);
        assert_eq!(press(&mut app, " 3"), [Action::None, Action::None]);
        assert_eq!(app.handle(KeyCode::Esc), Action::Quit);
    }

    #[test]
    fn undo() {
        let mut app = app();
        assert_eq!(press(&mut app, "u"), [Action::None]);
        press(&mut app, " 3 ");
        assert_eq!(press(&mut app, "u"), [Action::Undo]);
        assert_eq!(app.current().unwrap().id, 7);
        assert!(!app.revealed);
        assert!(app.ratings.is_empty());
    }
}
