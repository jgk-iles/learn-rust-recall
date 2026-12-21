# Learn Rust by Building Recall

A self-paced course that teaches Rust from absolute beginner to systems programming and agentic apps, by building **Recall**: a small flashcard app that grows a scheduler, a database, an HTTP API, an MCP server, a chat agent and an ACP client over 24 chapters.

Recall is a simplified cousin of [Nexti](https://github.com/jgk-iles/nexti).

## Start here

```console
cargo install mdbook
mdbook serve book --open
```

Then work through each chapter:

```console
cargo test -p ch01                             # exercises, until green
cargo run -p recall-cli -- import cards/*.tsv  # load the flashcards into recall.db
cargo run -p recall-cli -- study ch01 --tui    # study what is due
```

## Hosting

The book is deployed to Vercel on every push to `main` (`vercel.json` downloads mdBook and serves `book/book`). Pull requests get preview deployments.

## Layout

| Path | What |
| --- | --- |
| `book/` | The course itself (mdBook, "Quiet focus" theme, fonts bundled) |
| `exercises/chNN` | One crate per chapter with `todo!()` stubs and tests |
| `solutions/chNN` | The same crates, finished |
| `recall/` | The reference Recall app as of the latest written chapter |
| `cards/` | Flashcards for each chapter, in Recall's TSV format |
| `tools/make_exercises.py` | Regenerates exercises from solutions |

## Status

Parts 1 and 2 (Rust foundations and Building the app, chapters 1 to 12) are written. Parts 3 to 5 follow, one part at a time.

## For contributors (and agents)

- Edit solutions, not exercises. Mark the part learners write with `// ✂ hint` ... `// ✂ end`, then run `tools/make_exercises.py`. Files without markers (chapter 07, and `lib.rs` and `cli.rs` in chapter 11) are copied or written by hand.
- Every `rust` block in the book is compiled by `mdbook test book`. Mark deliberate errors `compile_fail`, panics `should_panic`, and fragments that need outside crates `ignore`.
- Before a PR: `cargo fmt --all`, `cargo clippy --workspace --all-targets --exclude 'ch??' -- -D warnings`, `cargo test --workspace --exclude 'ch??'`, `mdbook test book`.

## Licence

Code is dual-licensed under MIT or Apache-2.0, like most of the Rust ecosystem. Bundled fonts (Inter, Source Serif 4, JetBrains Mono) are under the SIL Open Font License; see `book/src/theme/fonts/licenses/`.
