# Glossary

Terms in the order you meet them.

| Term | Meaning | Chapter |
| --- | --- | --- |
| Cargo | Rust's build tool and package manager | 1 |
| Crate | One unit of compilation: a library or a binary | 1, 7 |
| Macro | Code that writes code at compile time; names end in `!` | 1 |
| Expression | Code that produces a value; blocks and `if` are expressions | 2 |
| Shadowing | Declaring a new variable with an existing name | 2 |
| Owner | The variable responsible for freeing a value | 3 |
| Move | Transferring ownership; the old variable becomes unusable | 3 |
| Borrow | Using a value through a reference without owning it | 3 |
| Slice | A reference to a contiguous part of a collection (`&str`, `&[T]`) | 3 |
| Lifetime | How long a reference is valid; written `'a` when explicit | 3 |
| Struct | A type with named fields | 4 |
| Enum | A type that is one of several variants, which may carry data | 4 |
| Exhaustive | A `match` that covers every possible case | 4 |
| `Option<T>` | `Some(value)` or `None`; Rust's replacement for null | 4 |
| Closure | An anonymous function that can capture its surroundings | 5 |
| Iterator | Something that yields values one at a time, lazily | 5 |
| Panic | Stopping because of a bug | 6 |
| `Result<T, E>` | `Ok(value)` or `Err(error)`; how fallible functions return | 6 |
| `?` | Return early with the error, or unwrap the value | 6 |
| Module | A namespace inside a crate | 7 |
| Workspace | Several packages sharing one lock file and build directory | 7 |
| Integration test | A test in `tests/` that uses only the public API | 7 |

