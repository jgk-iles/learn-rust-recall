//! The line-by-line study loop, written against any reader and writer so it
//! can be tested without a terminal.

use std::io::{BufRead, Write};

use anyhow::Result;
use recall_core::{Rating, SessionStats, StoredCard};

/// Show each card, ask for a rating, and hand it to `on_rate` (which saves
/// it) before moving on. Stops early at the end of input.
pub fn run(
    cards: &[StoredCard],
    input: &mut impl BufRead,
    out: &mut impl Write,
    mut on_rate: impl FnMut(&StoredCard, Rating) -> Result<()>,
) -> Result<SessionStats> {
    let mut stats = SessionStats::default();
    let mut line = String::new();

    for (i, stored) in cards.iter().enumerate() {
        writeln!(out, "\n[{}/{}]  {}", i + 1, cards.len(), stored.card.front)?;
        write!(out, "  (Enter to reveal) ")?;
        out.flush()?;
        line.clear();
        if input.read_line(&mut line)? == 0 {
            break;
        }
        writeln!(out, "  {}", stored.card.back)?;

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
        on_rate(stored, rating)?;
        stats.record(rating);
    }
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use recall_core::Card;
    use std::io::Cursor;

    fn cards() -> Vec<StoredCard> {
        [("hola", "hello"), ("adiós", "goodbye")]
            .iter()
            .enumerate()
            .map(|(i, (f, b))| StoredCard {
                id: i as i64 + 1,
                deck: "spanish".into(),
                card: Card::new(f, b),
                state: None,
            })
            .collect()
    }

    #[test]
    fn scripted_session() {
        // reveal, bad key then Good; reveal, Again
        let mut input = Cursor::new("\nx\n3\n\n1\n");
        let mut out = Vec::new();
        let mut saved = Vec::new();
        let stats = run(&cards(), &mut input, &mut out, |c, r| {
            saved.push((c.id, r));
            Ok(())
        })
        .unwrap();
        assert_eq!(stats.reviewed, 2);
        assert_eq!(saved, [(1, Rating::Good), (2, Rating::Again)]);
        let shown = String::from_utf8(out).unwrap();
        assert!(shown.contains("[1/2]  hola"));
        assert!(shown.contains("goodbye"));
    }

    #[test]
    fn stops_at_end_of_input() {
        let mut input = Cursor::new("\n4\n");
        let stats = run(&cards(), &mut input, &mut Vec::new(), |_, _| Ok(())).unwrap();
        assert_eq!(stats.reviewed, 1);
    }

    #[test]
    fn a_failed_save_stops_the_session() {
        let mut input = Cursor::new("\n3\n\n3\n");
        let result = run(&cards(), &mut input, &mut Vec::new(), |_, _| {
            anyhow::bail!("disk full")
        });
        assert_eq!(result.unwrap_err().to_string(), "disk full");
    }
}
