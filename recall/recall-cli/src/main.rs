//! `recall`: study a TSV deck in the terminal.
//!
//! ```text
//! recall list   <deck.tsv>           show every card
//! recall search <deck.tsv> <query>   find cards by text
//! recall tags   <deck.tsv>           count cards per tag
//! recall study  <deck.tsv>           run a study session
//! ```
//!
//! Arguments are parsed by hand for now; Chapter 11 swaps in `clap`.

mod study;

use std::path::Path;
use std::process::ExitCode;

use recall_core::{Deck, parse_deck};

const USAGE: &str = "usage: recall <list|search|tags|study> <deck.tsv> [query]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("recall: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let (command, path) = match args {
        [command, path, ..] => (command.as_str(), Path::new(path)),
        _ => return Err(USAGE.to_string()),
    };
    let deck = load(path)?;

    match command {
        "list" => {
            for card in deck.cards() {
                println!("{}  ->  {}", card.front, card.back);
            }
            println!("\n{} cards in {}", deck.len(), deck.name);
        }
        "search" => {
            let query = args.get(2).ok_or("search needs a query")?;
            let hits = deck.search(query);
            for card in &hits {
                println!("{}  ->  {}", card.front, card.back);
            }
            println!("\n{} of {} cards match \"{query}\"", hits.len(), deck.len());
        }
        "tags" => {
            for (tag, count) in deck.tag_counts() {
                println!("{count:>4}  {tag}");
            }
        }
        "study" => {
            let stdin = std::io::stdin();
            let stats = study::run(deck.cards(), &mut stdin.lock(), &mut std::io::stdout())
                .map_err(|e| e.to_string())?;
            println!(
                "\nReviewed {} cards, passed {} ({:.0}%).",
                stats.reviewed,
                stats.passed(),
                stats.percent_passed()
            );
        }
        other => return Err(format!("unknown command `{other}`\n{USAGE}")),
    }
    Ok(())
}

fn load(path: &Path) -> Result<Deck, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let cards = parse_deck(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("deck");
    Ok(Deck::from_cards(name, cards))
}
