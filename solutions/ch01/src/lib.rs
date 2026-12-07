//! Chapter 1: Hello, Recall.
//!
//! Your first functions. Each one returns a value; the tests at the bottom
//! of this file check them. Run `cargo test -p ch01` until it is green.

/// The first thing Recall ever says.
pub fn greeting() -> String {
    // ✂ return the text "Hello, Recall!" as a String
    String::from("Hello, Recall!")
    // ✂ end
}

/// Format a card as one line: `front -> back`.
///
/// `format!` works like `println!`, but gives you the String instead of
/// printing it.
pub fn card_line(front: &str, back: &str) -> String {
    // ✂ use format! to build "front -> back"
    format!("{front} -> {back}")
    // ✂ end
}

/// How many cards are in a deck of `rows` rows with `per_row` cards each?
pub fn deck_size(rows: u32, per_row: u32) -> u32 {
    // ✂ multiply the two numbers
    rows * per_row
    // ✂ end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_hello() {
        assert_eq!(greeting(), "Hello, Recall!");
    }

    #[test]
    fn formats_a_card() {
        assert_eq!(card_line("hola", "hello"), "hola -> hello");
        assert_eq!(card_line("2 + 2", "4"), "2 + 2 -> 4");
    }

    #[test]
    fn counts_cards() {
        assert_eq!(deck_size(3, 4), 12);
        assert_eq!(deck_size(0, 10), 0);
    }
}
