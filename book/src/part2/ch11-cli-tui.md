# A real CLI and TUI

<div class="goal">

**In this chapter**

- Describe a command line with `clap`'s derive API: subcommands, options, defaults, help.
- `anyhow` for errors in an application, with context.
- How terminal UIs work: raw mode, the alternate screen, redrawing every frame.
- A full-screen study screen with `ratatui`, built as a state machine you can test.
- Recall gets proper commands, and `recall study --tui`.

</div>

Recall's command line is a slice pattern from Chapter 7, and it is starting to creak: there is no `--help`, a typo gives a vague error, and every new option is more hand-written matching. This chapter replaces it with the crate almost every Rust command-line tool uses, then adds a full-screen interface for studying.

## `clap`

[`clap`](https://docs.rs/clap) turns a struct into a command-line parser. With the `derive` feature, the fields *are* the arguments, and doc comments become the help text:

```console
cargo add clap --features derive,env
```

```rust,ignore
use std::path::PathBuf;
use clap::{Parser, Subcommand, ValueEnum};

/// Study flashcards in the terminal.
#[derive(Debug, Parser)]
#[command(name = "recall", version)]
struct Cli {
    /// The database file.
    #[arg(long, env = "RECALL_DB", default_value = "recall.db", global = true)]
    db: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Import TSV files. Each becomes a deck named after the file.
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

#[derive(Debug, Clone, Copy, Default, ValueEnum)]
enum SchedulerKind {
    #[default]
    Fsrs,
    Leitner,
}

fn main() {
    let cli = Cli::parse();     // exits with a helpful message on bad input
    match cli.command {
        Command::Study { deck, tui, .. } => { /* ... */ }
        _ => { /* ... */ }
    }
}
```

The field types do a lot of the work:

| Field | On the command line |
| --- | --- |
| `deck: Option<String>` | an optional positional argument |
| `files: Vec<PathBuf>` | any number of positional arguments |
| `#[arg(long)] tui: bool` | a flag: `--tui` |
| `#[arg(long, default_value_t = 20)] limit: usize` | `--limit 50`, parsed as a number, 20 if absent |
| `#[arg(long, value_enum)] scheduler: SchedulerKind` | `--scheduler leitner`; anything else is an error listing the choices |
| `#[arg(env = "RECALL_DB")]` | can also come from an environment variable |

The enum of subcommands is the same `match`-on-variants pattern you have used since Chapter 4, and the compiler checks you handle every command.

`recall --help`, `recall study --help` and `recall --version` now work, and mistakes get precise messages:

```text
error: invalid value 'sm2' for '--scheduler <SCHEDULER>'
  [possible values: fsrs, leitner]
```

### Testing a CLI

`Cli::parse()` reads the real arguments and exits on error, which is no good in a test. `try_parse_from` takes the arguments as a list and returns a `Result`:

```rust,ignore
#[test]
fn parses_study() {
    let cli = Cli::try_parse_from(["recall", "study", "spanish", "--tui"]).unwrap();
    assert!(matches!(cli.command, Command::Study { tui: true, .. }));
    assert!(Cli::try_parse_from(["recall", "study", "--limit", "many"]).is_err());
}
```

The first item is the program name, which clap skips. Even `--help` can be tested this way: it arrives as an `Err` whose text is the help.

## `anyhow` in the binary

Chapter 6 said libraries should have precise error types and applications can use something looser. `recall-core` has `StoreError`; the CLI uses [`anyhow`](https://docs.rs/anyhow), whose `anyhow::Error` holds any error and whose `Context` trait adds a line of explanation as it goes up:

```rust,ignore
use anyhow::{Context, Result, bail};

fn read_deck(path: &Path) -> Result<Vec<Card>> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("reading {}", path.display()))?;
    let cards = parse_deck(&text)
        .with_context(|| format!("parsing {}", path.display()))?;
    if cards.is_empty() {
        bail!("{} has no cards", path.display());   // return Err(anyhow!(...))
    }
    Ok(cards)
}

fn main() -> Result<()> { /* ... */ }
```

When `main` returns an `Err`, the whole chain is printed:

```text
Error: parsing cards/broken.tsv

Caused by:
    line 3: missing a tab between front and back
```

## How terminal UIs work

A terminal normally works line by line: it shows what you type, and hands it over when you press Enter. A full-screen program switches that off:

- **Raw mode** delivers each key press immediately, without echoing it.
- The **alternate screen** is a blank second buffer, which is why `vim` and `htop` leave your scrollback untouched when they exit.
- The program then draws by moving the cursor and writing characters with colour codes.

[`ratatui`](https://ratatui.rs) handles the drawing, and [`crossterm`](https://docs.rs/crossterm) (re-exported as `ratatui::crossterm`) handles raw mode and reading keys. `ratatui::init()` sets everything up and installs a panic hook that puts the terminal back if your program crashes; `ratatui::restore()` puts it back normally.

### Immediate mode

ratatui is **immediate mode**: there are no long-lived widget objects to update. Every frame, you describe the entire screen from your current state, and ratatui works out which characters actually changed. Drawing is a plain function of state:

```rust,ignore
fn draw(frame: &mut Frame, app: &App) {
    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),   // one line
        Constraint::Min(3),      // everything else
        Constraint::Length(1),
    ])
    .areas(frame.area());

    frame.render_widget(Line::from("Recall").bold(), header);
    frame.render_widget(
        Paragraph::new(app.current_text())
            .block(Block::bordered())
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        body,
    );
    frame.render_widget(Line::from("Space reveal  q quit").dim(), footer);
}
```

`Layout` splits a rectangle into smaller ones; `areas` returns them as an array you can destructure. Widgets like `Paragraph`, `Block`, `List` and `Gauge` render into a rectangle. `.bold()` and `.dim()` come from the `Stylize` trait, which ratatui implements for its text types.

### The event loop

A TUI program is a loop: draw, wait for a key, update the state, repeat.

```rust,ignore
let mut terminal = ratatui::init();
loop {
    terminal.draw(|frame| draw(frame, &app))?;
    if let Event::Key(key) = event::read()?            // blocks until something happens
        && key.kind == KeyEventKind::Press             // some terminals also send releases
    {
        match app.handle(key.code) {
            Action::Quit => break,
            Action::Rate(id, rating) => store.record_review(/* ... */)?,
            Action::Undo => { store.undo()?; }
            Action::None => {}
        }
    }
}
ratatui::restore();
```

The `if let ... && ...` is a **let chain**: pattern-match and test a condition in one `if`, available since the 2024 edition.

## A state machine you can test

Look at where the decisions are made in that loop: inside `app.handle(key)`. It looks at the key and the current state, updates the state, and returns an `Action` describing any side effect. It never draws, never reads the terminal and never touches the database:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
enum Action { None, Rate(u32, u8), Quit }

#[derive(Debug, Clone, Copy)]
enum Key { Char(char), Enter }

struct App {
    ids: Vec<u32>,
    pos: usize,
    revealed: bool,
}

impl App {
    fn handle(&mut self, key: Key) -> Action {
        if let Key::Char('q') = key {
            return Action::Quit;
        }
        let Some(&id) = self.ids.get(self.pos) else {
            return Action::None;     // session over
        };
        match key {
            Key::Char(' ') | Key::Enter if !self.revealed => {
                self.revealed = true;
                Action::None
            }
            Key::Char(c @ '1'..='4') if self.revealed => {
                self.pos += 1;
                self.revealed = false;
                Action::Rate(id, c as u8 - b'0')
            }
            _ => Action::None,
        }
    }
}

fn main() {
    let mut app = App { ids: vec![7, 8], pos: 0, revealed: false };
    assert_eq!(app.handle(Key::Char('3')), Action::None);       // not revealed yet
    assert_eq!(app.handle(Key::Enter), Action::None);
    assert_eq!(app.handle(Key::Char('3')), Action::Rate(7, 3));
    assert_eq!(app.handle(Key::Char('q')), Action::Quit);
    println!("all keys behave");
}
```

That split, state machine in the middle and side effects at the edges, makes every key press a one-line unit test. The **match guards** (`if !self.revealed`) let one `match` describe the whole screen's behaviour. And `c @ '1'..='4'` binds the matched character to `c` while checking it is in range.

Drawing is tested the same way. ratatui's `TestBackend` is an in-memory terminal: draw into it, then read its buffer as text and check what is on screen.

<div class="exercise">

**Exercise: ch11**

`cli.rs` is complete: read it, and read its tests to see how clap is tested. Your job is the study screen: `App::handle` in `app.rs` and `draw` in `ui.rs`. Their doc comments describe exactly what each key does and what each line of the screen shows.

```console
cargo test -p ch11
```

The UI tests draw into a 44 by 7 `TestBackend` and compare rows of text, so spacing matters.

</div>

<div class="recall-step">

**Recall: commands and a study screen**

Rewrite `recall-cli` with clap. The commands:

```text
recall import <files>...        load TSV decks into the database
recall check <files>...         parse TSV files without importing (handy in CI)
recall list [deck]              decks with card and due counts, or one deck's cards
recall search <query>
recall tags
recall study [deck] [--scheduler fsrs|leitner] [--limit N] [--tui]
```

with a global `--db <path>` (also read from `$RECALL_DB`). `main` returns `anyhow::Result<()>`, and `run` takes the parsed `Cli` and a `&dyn Clock` so a test can drive the whole program against a temporary database.

Then add a `tui` module with three files:

- `app.rs`: `App` and `Action`, as above, using crossterm's `KeyCode`.
- `ui.rs`: `draw(frame, &app)`, showing deck and progress, the card, and the keys.
- `mod.rs`: `run(store, scheduler, clock, cards)`, which owns the terminal and the event loop and carries out each `Action`.

Try it:

```console
cargo run -p recall-cli -- import cards/*.tsv
cargo run -p recall-cli -- study ch11 --tui
```

The `u` key returns an `Action::Undo`. For now, step back in the `App` only. Next chapter makes undo real.

</div>

## Recap

- `#[derive(Parser)]` on a struct and `#[derive(Subcommand)]` on an enum describe the whole command line; field types and `#[arg(...)]` decide how each argument is parsed.
- Test parsing with `try_parse_from`; test the program with an injected clock and a temporary database.
- Use `anyhow` in binaries: `Context` adds explanation, `bail!` returns an error, `main` can return `anyhow::Result`.
- TUIs use raw mode and the alternate screen; ratatui redraws everything from state every frame.
- Keep state and decisions in a pure `handle(key) -> Action`, side effects in the loop, and drawing in a pure function. All three are testable.

Flashcards for this chapter: `cards/ch11.tsv`.
