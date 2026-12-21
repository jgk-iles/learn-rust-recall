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
| Trait | A named set of methods that types can implement | 8 |
| Trait bound | A requirement on a generic type, like `T: Display` | 8 |
| Generic | Code with a type parameter, compiled separately for each type used | 8 |
| Trait object | `dyn Trait` behind a pointer; the method is chosen at run time | 8 |
| Orphan rule | You may implement a trait only if you own the trait or the type | 8 |
| Unix time | Seconds since 1970-01-01T00:00:00 UTC | 9 |
| Interior mutability | Changing a value through a shared reference, via `Cell` and friends | 9 |
| Stability (FSRS) | Days until the chance of recall falls to 90% | 9 |
| Serialization | Turning values into a format like JSON, and back | 10 |
| Transaction | A group of database statements that happen completely or not at all | 10 |
| Migration | A numbered step that upgrades a database schema | 10 |
| Raw mode | A terminal mode that delivers each key press immediately | 11 |
| Immediate mode | Redrawing the whole UI from state every frame | 11 |
| Command pattern | Representing each operation as a value that can be logged and reversed | 12 |
| Change set | Changes grouped under one author and applied as one | 12 |

