# How to use this book

Every chapter has the same four parts.

<div class="goal">

**Read**

Short explanations with small, runnable examples. Press the ▶ button on a code block to run it in the Rust Playground, or edit it first and see what the compiler says. Reading compiler errors is half of learning Rust, so break things on purpose.

</div>

<div class="exercise">

**Do**

Each chapter has an exercise crate in `exercises/chNN`. The functions are stubbed out with `todo!()`, and tests describe what they should do. You are done when this goes green:

```console
cargo test -p ch03
```

Stuck? The same crate, finished, is in `solutions/chNN`. Peek at one function, not the whole file.

</div>

<div class="recall-step">

**Build**

Then you add the chapter's piece to Recall. The reference version lives in `recall/` in the repository; yours can live wherever you like. Try to write it yourself before looking.

</div>

<div class="goal">

**Remember**

Each chapter ships a `cards/chNN.tsv` file of flashcards about what you just learned. From Chapter 7 onwards you can study them with your own Recall. With the reference Recall as of Part 2, import them once and study what is due each day:

```console
cargo run -p recall-cli -- import cards/*.tsv
cargo run -p recall-cli -- study ch03
```

Yes, you will use the app you are building to learn the language you are building it in.

</div>

## Getting the code

```console
git clone https://github.com/jgk-iles/learn-rust-recall
cd learn-rust-recall
```

The repository layout:

```text
book/        this book (mdBook)
exercises/   one crate per chapter, with todo!() for you to fill in
solutions/   the same crates, finished
recall/      the reference Recall app, as of the latest written chapter
cards/       flashcards for each chapter
```

## Reading the book locally

The book works offline. Install mdBook once, then serve it with live reload:

```console
cargo install mdbook
mdbook serve book --open
```

## Conventions

- `console` blocks are commands you type in a terminal.
- A block marked with a red ✗ in the text does not compile, on purpose. Run it to see the error.
- Boxes like this one tell you what changes in Recall:

<div class="recall-step">

**Recall**

Add a `Card` struct to `recall-core`.

</div>
