use crate::card::Card;

/// Parse `front<TAB>back` lines, skipping blanks and `#` comments.
/// Returns the 1-based number of the first bad line on error.
pub fn parse_deck(text: &str) -> Result<Vec<Card>, usize> {
    let mut cards = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if is_skippable(line) {
            continue;
        }
        let (front, back) = line.split_once('\t').ok_or(i + 1)?;
        cards.push(Card::new(front.trim(), back.trim()));
    }
    Ok(cards)
}

/// A private helper: not part of the public API.
fn is_skippable(line: &str) -> bool {
    let t = line.trim();
    t.is_empty() || t.starts_with('#')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_comments_and_blanks() {
        assert!(is_skippable("   "));
        assert!(is_skippable("# note"));
        assert!(!is_skippable("a\tb"));
    }
}
