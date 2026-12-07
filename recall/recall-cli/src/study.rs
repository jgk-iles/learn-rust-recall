//! The study loop, written against any reader and writer so it can be
//! tested without a terminal. (`impl BufRead` is explained in Chapter 8.)

use std::io::{self, BufRead, Write};

use recall_core::{Card, Rating, SessionStats};

pub fn run(
    cards: &[Card],
    input: &mut impl BufRead,
    out: &mut impl Write,
) -> io::Result<SessionStats> {
    let mut stats = SessionStats::default();
    let mut line = String::new();

    for (i, card) in cards.iter().enumerate() {
        writeln!(out, "\n[{}/{}]  {}", i + 1, cards.len(), card.front)?;
        write!(out, "  (Enter to reveal) ")?;
        out.flush()?;
        line.clear();
        if input.read_line(&mut line)? == 0 {
            break; // end of input: stop early
        }
        writeln!(out, "  {}", card.back)?;

        let rating = loop {
            write!(out, "  1 Again  2 Hard  3 Good  4 Easy > ")?;
            out.flush()?;
            line.clear();
            if input.read_line(&mut line)? == 0 {
                return Ok(stats);
            }
            if let Some(r) = line.trim().chars().next().and_then(Rating::from_key) {
                break r;
            }
        };
        stats.record(rating);
    }
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripted_session() {
        let cards = vec![Card::new("hola", "hello"), Card::new("adiós", "goodbye")];
        // reveal, bad key then Good; reveal, Again
        let mut input = io::Cursor::new("\nx\n3\n\n1\n");
        let mut out = Vec::new();
        let stats = run(&cards, &mut input, &mut out).unwrap();
        assert_eq!(stats.reviewed, 2);
        assert_eq!(stats.count(Rating::Good), 1);
        assert_eq!(stats.count(Rating::Again), 1);
        let shown = String::from_utf8(out).unwrap();
        assert!(shown.contains("[1/2]  hola"));
        assert!(shown.contains("goodbye"));
    }

    #[test]
    fn stops_at_end_of_input() {
        let cards = vec![Card::new("a", "b"), Card::new("c", "d")];
        let mut input = io::Cursor::new("\n4\n");
        let stats = run(&cards, &mut input, &mut Vec::new()).unwrap();
        assert_eq!(stats.reviewed, 1);
    }
}
