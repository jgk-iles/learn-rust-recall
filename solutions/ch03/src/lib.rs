//! Chapter 3: Ownership and borrowing.
//!
//! Pay attention to each signature: who owns the data going in, and who
//! owns what comes out?

/// Borrow a string and return a new, owned, upper-case copy.
pub fn shout(text: &str) -> String {
    // ✂ str has a method that returns an upper-case String
    text.to_uppercase()
    // ✂ end
}

/// Add a hint to the back of a card, in place: "back (hint: ...)".
/// The caller keeps ownership; you only get a mutable borrow.
pub fn add_hint(back: &mut String, hint: &str) {
    // ✂ push_str onto the borrowed String
    back.push_str(" (hint: ");
    back.push_str(hint);
    back.push(')');
    // ✂ end
}

/// Return the first word of `text` as a slice of the original string.
/// No allocation: the result borrows from `text`.
pub fn first_word(text: &str) -> &str {
    // ✂ split_whitespace().next(), or "" if there is no word
    text.split_whitespace().next().unwrap_or("")
    // ✂ end
}

/// Take ownership of a front, and give back the front together with its
/// length in characters (not bytes).
pub fn measure(front: String) -> (String, usize) {
    // ✂ count chars before you move `front` into the tuple
    let len = front.chars().count();
    (front, len)
    // ✂ end
}

/// Return whichever of two fronts is longer (by characters). If they tie,
/// return the first. The result borrows from one of the inputs, which is
/// why the signature needs the lifetime `'a` (Chapter 13 explains it fully).
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    // ✂ compare chars().count() of both
    if b.chars().count() > a.chars().count() {
        b
    } else {
        a
    }
    // ✂ end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shouting_borrows() {
        let original = String::from("hola");
        let loud = shout(&original);
        assert_eq!(loud, "HOLA");
        assert_eq!(original, "hola"); // still ours
    }

    #[test]
    fn hints_mutate_in_place() {
        let mut back = String::from("hello");
        add_hint(&mut back, "a greeting");
        assert_eq!(back, "hello (hint: a greeting)");
    }

    #[test]
    fn first_words() {
        assert_eq!(first_word("el gato negro"), "el");
        assert_eq!(first_word("   spaced out"), "spaced");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn measuring_moves_and_returns() {
        let (front, len) = measure(String::from("café"));
        assert_eq!(front, "café");
        assert_eq!(len, 4);
    }

    #[test]
    fn longest() {
        assert_eq!(longer("perro", "gato"), "perro");
        assert_eq!(longer("sol", "luna"), "luna");
        assert_eq!(longer("uno", "dos"), "uno");
    }
}
