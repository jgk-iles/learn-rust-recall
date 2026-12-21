# Learn Rust by Building Recall

This book teaches Rust from zero, one small step at a time, by building a real program: **Recall**, a flashcard app that schedules reviews so you remember what you study.

You do not need to know Rust, and you do not need to know systems programming. You need a computer, a terminal, and an evening or two a week.

## Where you end up

By the last chapter you will have written, yourself:

- a command-line study tool and a keyboard-driven terminal UI,
- a scheduler, starting with a simple one and then the real FSRS algorithm,
- a SQLite database layer with migrations,
- an HTTP API with tokens,
- an MCP server that lets an AI agent read and propose changes to your decks,
- a minimal agent that talks to a language model and calls tools,
- a chat interface, and
- an ACP client that pairs Recall with a coding agent.

Recall is a simplified cousin of [Nexti](https://github.com/jgk-iles/nexti), a modern Anki successor. Where Nexti handles Anki imports, HTML card templates and a desktop app, Recall keeps cards as plain text and stays in the terminal, so every line of it fits in your head.

## The shape of the course

| Part | What you learn | What Recall gains |
| --- | --- | --- |
| 1. Rust foundations | Syntax, ownership, types, errors, modules | A deck you can load, search and study |
| 2. Building the app | Traits, generics, serde, SQLite, TUI | Scheduling, storage, a real interface, undo |
| 3. Systems programming | Lifetimes, threads, processes, async | Background work and stdio protocols |
| 4. Networked Recall | HTTP with axum, auth | An API that agents can use safely |
| 5. Agentic apps | JSON-RPC, MCP, LLM tool use, ACP | An agent that studies with you |

Each chapter is roughly one evening: read, run the snippets, finish the exercises, add a piece to Recall.

> [!NOTE]
> Parts 3 to 5 are written one at a time, shaped by how the earlier parts go. Chapters that are not written yet show greyed out in the sidebar.

Ready? Start with [How to use this book](how-to-use.md).
