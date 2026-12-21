use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

/// Study flashcards in the terminal.
#[derive(Debug, Parser)]
#[command(name = "recall", version)]
pub struct Cli {
    /// The database file.
    #[arg(long, env = "RECALL_DB", default_value = "recall.db", global = true)]
    pub db: PathBuf,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, PartialEq, Subcommand)]
pub enum Command {
    /// Import TSV files.
    Import {
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
    /// Study the cards that are due.
    Study {
        /// Only this deck.
        deck: Option<String>,
        #[arg(long, value_enum, default_value_t)]
        scheduler: SchedulerKind,
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[arg(long)]
        tui: bool,
    },
    /// Undo the most recent change.
    Undo,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, ValueEnum)]
pub enum SchedulerKind {
    #[default]
    Fsrs,
    Leitner,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Cli, clap::Error> {
        Cli::try_parse_from(std::iter::once("recall").chain(args.iter().copied()))
    }

    #[test]
    fn defaults() {
        let cli = parse(&["study"]).unwrap();
        assert_eq!(cli.db, PathBuf::from("recall.db"));
        assert_eq!(
            cli.command,
            Command::Study {
                deck: None,
                scheduler: SchedulerKind::Fsrs,
                limit: 20,
                tui: false
            }
        );
    }

    #[test]
    fn options() {
        let cli = parse(&[
            "study",
            "spanish",
            "--scheduler",
            "leitner",
            "--tui",
            "--db",
            "x.db",
        ])
        .unwrap();
        assert_eq!(cli.db, PathBuf::from("x.db"));
        assert!(matches!(
            cli.command,
            Command::Study {
                deck: Some(_),
                scheduler: SchedulerKind::Leitner,
                tui: true,
                ..
            }
        ));
    }

    #[test]
    fn errors() {
        assert!(parse(&["import"]).is_err());
        assert!(parse(&["study", "--limit", "many"]).is_err());
        let help = parse(&["--help"]).unwrap_err().to_string();
        assert!(help.contains("Study the cards that are due"));
    }
}
