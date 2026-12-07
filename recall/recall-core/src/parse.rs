//! The TSV deck format: `front<TAB>back[<TAB>tags]`, one card per line.
//! Blank lines and lines starting with `#` are skipped.

use thiserror::Error;

use crate::card::Card;

#[derive(Debug, Error, PartialEq)]
pub enum LineError {
    #[error("missing a tab between front and back")]
    MissingBack,
    #[error("the front is empty")]
    EmptyFront,
}

#[derive(Debug, Error, PartialEq)]
#[error("line {line}: {source}")]
pub struct DeckError {
    pub line: usize,
    pub source: LineError,
}

pub fn parse_line(line: &str) -> Result<Card, LineError> {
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
}

pub fn parse_deck(text: &str) -> Result<Vec<Card>, DeckError> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !is_skippable(line))
        .map(|(i, line)| {
            parse_line(line).map_err(|source| DeckError {
                line: i + 1,
                source,
            })
        })
        .collect()
}

fn is_skippable(line: &str) -> bool {
    let t = line.trim();
    t.is_empty() || t.starts_with('#')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_deck() {
        let cards = parse_deck("# deck\nhola\thello\tspanish\n\nVec\tgrowable array\n").unwrap();
        assert_eq!(cards.len(), 2);
        assert_eq!(cards[0].tags, ["spanish"]);
    }

    #[test]
    fn reports_the_bad_line() {
        let err = parse_deck("a\tb\n\nnope").unwrap_err();
        assert_eq!(err.line, 3);
        assert_eq!(err.source, LineError::MissingBack);
    }
}
