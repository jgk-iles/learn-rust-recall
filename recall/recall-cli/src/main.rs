//! `recall`: study flashcards in the terminal.
//!
//! Cards live in a SQLite database (`recall.db` here, or `--db`, or
//! `$RECALL_DB`). Import TSV decks into it, then study what is due:
//!
//! ```text
//! recall import cards/*.tsv
//! recall study ch08 --tui
//! recall undo
//! ```

mod study;
mod tui;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use recall_core::review::describe_due;
use recall_core::{
    Author, Clock, Fsrs, Leitner, Scheduler, Store, SystemClock, parse_deck, review,
};

#[derive(Debug, Parser)]
#[command(name = "recall", version, about = "Study flashcards in the terminal")]
struct Cli {
    /// The database file.
    #[arg(long, env = "RECALL_DB", default_value = "recall.db", global = true)]
    db: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Check that TSV files parse, without importing them.
    Check {
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
    /// Import TSV files. Each becomes a deck named after the file.
    Import {
        #[arg(required = true)]
        files: Vec<PathBuf>,
        /// Put every card in this deck instead.
        #[arg(long)]
        deck: Option<String>,
    },
    /// List the decks, or the cards in one deck.
    List { deck: Option<String> },
    /// Find cards by text.
    Search { query: String },
    /// Count cards per tag.
    Tags,
    /// Study the cards that are due.
    Study {
        /// Only this deck.
        deck: Option<String>,
        #[arg(long, value_enum, default_value_t)]
        scheduler: SchedulerKind,
        /// At most this many cards.
        #[arg(long, default_value_t = 20)]
        limit: usize,
        /// Use the full-screen interface.
        #[arg(long)]
        tui: bool,
    },
    /// Show recent changes.
    Log {
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },
    /// Undo the most recent change.
    Undo,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, ValueEnum)]
enum SchedulerKind {
    #[default]
    Fsrs,
    Leitner,
}

impl SchedulerKind {
    fn build(self) -> Box<dyn Scheduler> {
        match self {
            SchedulerKind::Fsrs => Box::new(Fsrs::default()),
            SchedulerKind::Leitner => Box::new(Leitner),
        }
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    run(cli, &SystemClock)
}

fn run(cli: Cli, clock: &dyn Clock) -> Result<()> {
    if let Command::Check { files } = &cli.command {
        for path in files {
            let cards = read_deck(path)?;
            println!("{}: {} cards", path.display(), cards.len());
        }
        return Ok(());
    }

    let mut store =
        Store::open(&cli.db).with_context(|| format!("opening {}", cli.db.display()))?;
    let user = Author::User;

    match cli.command {
        Command::Check { .. } => unreachable!("handled above"),
        Command::Import { files, deck } => {
            for path in &files {
                let cards = read_deck(path)?;
                let name = match &deck {
                    Some(name) => name.clone(),
                    None => deck_name(path),
                };
                let added = store.import(&name, &cards, &user, clock.now())?;
                println!("{name}: added {added} of {} cards", cards.len());
            }
        }
        Command::List { deck: None } => {
            let decks = store.decks()?;
            if decks.is_empty() {
                println!("No decks yet. Try: recall import cards/ch01.tsv");
            }
            for (name, count) in decks {
                let due = store.due(Some(&name), clock.now(), usize::MAX)?.len();
                println!("{name:<20} {count:>4} cards  {due:>4} due");
            }
        }
        Command::List { deck: Some(deck) } => {
            let now = clock.now();
            for c in store.cards(Some(&deck))? {
                let due = describe_due(c.state.as_ref(), now);
                println!("{:>5}  {due:<7} {}", c.id, c.card);
            }
        }
        Command::Search { query } => {
            let hits = store.search(&query)?;
            for c in &hits {
                println!("{:>5}  {:<10} {}", c.id, c.deck, c.card);
            }
            println!("\n{} cards match \"{query}\"", hits.len());
        }
        Command::Tags => {
            for (tag, count) in store.tag_counts()? {
                println!("{count:>4}  {tag}");
            }
        }
        Command::Study {
            deck,
            scheduler,
            limit,
            tui,
        } => {
            let scheduler = scheduler.build();
            let cards = store.due(deck.as_deref(), clock.now(), limit)?;
            if cards.is_empty() {
                println!("Nothing is due. Come back later, or import more cards.");
                return Ok(());
            }
            let stats = if tui {
                tui::run(&mut store, scheduler.as_ref(), clock, cards)?
            } else {
                let stdin = std::io::stdin();
                study::run(
                    &cards,
                    &mut stdin.lock(),
                    &mut std::io::stdout(),
                    |card, rating| {
                        let state =
                            review(scheduler.as_ref(), card.state.as_ref(), rating, clock.now());
                        store.record_review(card.id, rating, state, &user)?;
                        Ok(())
                    },
                )?
            };
            println!(
                "\nReviewed {} cards, passed {} ({:.0}%).",
                stats.reviewed,
                stats.passed(),
                stats.percent_passed()
            );
        }
        Command::Log { limit } => {
            for set in store.history(limit)? {
                let undone = if set.undone { "  (undone)" } else { "" };
                println!(
                    "#{} {} by {}: {}{undone}",
                    set.id, set.at, set.author, set.message
                );
                for change in set.changes.iter().take(5) {
                    println!("    {change}");
                }
                if set.changes.len() > 5 {
                    println!("    ...and {} more", set.changes.len() - 5);
                }
            }
        }
        Command::Undo => match store.undo()? {
            Some(set) => println!(
                "Undid #{}: {} ({} changes)",
                set.id,
                set.message,
                set.changes.len()
            ),
            None => bail!("nothing to undo"),
        },
    }
    Ok(())
}

fn read_deck(path: &Path) -> Result<Vec<recall_core::Card>> {
    let text = std::fs::read_to_string(path).with_context(|| path.display().to_string())?;
    parse_deck(&text).with_context(|| path.display().to_string())
}

fn deck_name(path: &Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("deck")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use recall_core::FixedClock;

    fn parse(args: &[&str]) -> Cli {
        Cli::try_parse_from(std::iter::once("recall").chain(args.iter().copied())).unwrap()
    }

    #[test]
    fn parses_study() {
        let cli = parse(&[
            "--db",
            "x.db",
            "study",
            "ch08",
            "--scheduler",
            "leitner",
            "--tui",
        ]);
        assert_eq!(cli.db, PathBuf::from("x.db"));
        match cli.command {
            Command::Study {
                deck,
                scheduler,
                limit,
                tui,
            } => {
                assert_eq!(deck.as_deref(), Some("ch08"));
                assert_eq!(scheduler, SchedulerKind::Leitner);
                assert_eq!(limit, 20);
                assert!(tui);
            }
            other => panic!("parsed as {other:?}"),
        }
    }

    #[test]
    fn rejects_bad_input() {
        let bad = |args: &[&str]| {
            Cli::try_parse_from(std::iter::once("recall").chain(args.iter().copied())).is_err()
        };
        assert!(bad(&["import"]));
        assert!(bad(&["study", "--scheduler", "sm2"]));
        assert!(bad(&["fly"]));
    }

    #[test]
    fn import_then_undo() {
        let dir = std::env::temp_dir().join(format!("recall-cli-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("test.db");
        let _ = std::fs::remove_file(&db);
        let deck = dir.join("spanish.tsv");
        std::fs::write(&deck, "hola\thello\nadiós\tgoodbye\n").unwrap();
        let clock = FixedClock::new("2026-01-01T09:00:00Z".parse().unwrap());
        let db_arg = db.to_str().unwrap();

        run(
            parse(&["--db", db_arg, "import", deck.to_str().unwrap()]),
            &clock,
        )
        .unwrap();
        let store = Store::open(&db).unwrap();
        assert_eq!(store.decks().unwrap(), [("spanish".to_string(), 2)]);
        drop(store);

        run(parse(&["--db", db_arg, "undo"]), &clock).unwrap();
        assert!(Store::open(&db).unwrap().cards(None).unwrap().is_empty());
        assert!(run(parse(&["--db", db_arg, "undo"]), &clock).is_err());
    }
}
