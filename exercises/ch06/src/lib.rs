//! Chapter 6: Errors.
//!
//! Decks are stored as TSV: one card per line, `front<TAB>back`, with an
//! optional third column of space-separated tags. Blank lines and lines
//! starting with `#` are skipped.

#![allow(unused_variables, unused_mut, unused_imports, dead_code)]

use thiserror::Error;

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub front: String,
    pub back: String,
    pub tags: Vec<String>,
}

/// Everything that can be wrong with one line.
#[derive(Debug, Error, PartialEq)]
pub enum LineError {
    #[error("missing a tab between front and back")]
    MissingBack,
    #[error("the front is empty")]
    EmptyFront,
}

/// A line error, plus which line (counting from 1) it was on.
#[derive(Debug, Error, PartialEq)]
#[error("line {line}: {source}")]
pub struct DeckError {
    pub line: usize,
    pub source: LineError,
}

/// Parse one line into a card.
pub fn parse_line(line: &str) -> Result<Card, LineError> {
    todo!("split on '\\t'; return Err(...) for each problem")
}

/// Parse a whole deck. Stop at the first bad line and say which one.
pub fn parse_deck(text: &str) -> Result<Vec<Card>, DeckError> {
    todo!("enumerate lines, skip blanks and comments, map errors into DeckError")
}

/// Read a file from disk and parse it. Two different error types can
/// happen here (I/O and parsing), so the error is boxed.
pub fn load_deck(path: &std::path::Path) -> Result<Vec<Card>, Box<dyn std::error::Error>> {
    todo!("read_to_string then parse_deck, using ? for both")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_lines() {
        let card = parse_line("hola\thello\tspanish greetings").unwrap();
        assert_eq!(card.front, "hola");
        assert_eq!(card.back, "hello");
        assert_eq!(card.tags, vec!["spanish", "greetings"]);
        assert!(parse_line("a\tb").unwrap().tags.is_empty());
    }

    #[test]
    fn bad_lines() {
        assert_eq!(parse_line("no tab here"), Err(LineError::MissingBack));
        assert_eq!(parse_line("\tback only"), Err(LineError::EmptyFront));
    }

    #[test]
    fn decks() {
        let text = "# my deck\nhola\thello\n\nadiós\tgoodbye\n";
        let cards = parse_deck(text).unwrap();
        assert_eq!(cards.len(), 2);
    }

    #[test]
    fn deck_errors_name_the_line() {
        let err = parse_deck("a\tb\noops\n").unwrap_err();
        assert_eq!(
            err,
            DeckError {
                line: 2,
                source: LineError::MissingBack
            }
        );
        assert_eq!(
            err.to_string(),
            "line 2: missing a tab between front and back"
        );
    }

    #[test]
    fn loading_files() {
        let dir = std::env::temp_dir().join(format!("ch06-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("deck.tsv");
        std::fs::write(&path, "hola\thello\n").unwrap();
        assert_eq!(load_deck(&path).unwrap().len(), 1);
        assert!(load_deck(&dir.join("missing.tsv")).is_err());
    }
}
