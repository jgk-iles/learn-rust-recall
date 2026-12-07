//! Chapter 6: Errors.
//!
//! Decks are stored as TSV: one card per line, `front<TAB>back`, with an
//! optional third column of space-separated tags. Blank lines and lines
//! starting with `#` are skipped.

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
    // ✂ split on '\t'; return Err(...) for each problem
    let mut parts = line.split('\t');
    let front = parts.next().unwrap_or("").trim();
    let back = parts.next().ok_or(LineError::MissingBack)?.trim();
    if front.is_empty() {
        return Err(LineError::EmptyFront);
    }
    let tags = parts
        .next()
        .map(|t| t.split_whitespace().map(String::from).collect())
        .unwrap_or_default();
    Ok(Card {
        front: front.to_string(),
        back: back.to_string(),
        tags,
    })
    // ✂ end
}

/// Parse a whole deck. Stop at the first bad line and say which one.
pub fn parse_deck(text: &str) -> Result<Vec<Card>, DeckError> {
    // ✂ enumerate lines, skip blanks and comments, map errors into DeckError
    let mut cards = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let card = parse_line(line).map_err(|source| DeckError {
            line: i + 1,
            source,
        })?;
        cards.push(card);
    }
    Ok(cards)
    // ✂ end
}

/// Read a file from disk and parse it. Two different error types can
/// happen here (I/O and parsing), so the error is boxed.
pub fn load_deck(path: &std::path::Path) -> Result<Vec<Card>, Box<dyn std::error::Error>> {
    // ✂ read_to_string then parse_deck, using ? for both
    let text = std::fs::read_to_string(path)?;
    Ok(parse_deck(&text)?)
    // ✂ end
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
