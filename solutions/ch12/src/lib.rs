//! Chapter 12: Changes with an author.
//!
//! Every edit to a collection is a `Change` value. Changes are grouped into
//! change sets with an author, applied all-or-nothing, and kept in a history
//! that can undo and redo.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub front: String,
    pub back: String,
}

impl Card {
    pub fn new(front: &str, back: &str) -> Card {
        Card {
            front: front.into(),
            back: back.into(),
        }
    }
}

// ---- authors ------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Author {
    User,
    Agent(String),
}

/// `user`, or `agent:<name>`.
impl fmt::Display for Author {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // ✂ match self
        match self {
            Author::User => f.write_str("user"),
            Author::Agent(name) => write!(f, "agent:{name}"),
        }
        // ✂ end
    }
}

#[derive(Debug, PartialEq, Error)]
#[error("unknown author `{0}`")]
pub struct BadAuthor(pub String);

/// The inverse of `Display`. An agent must have a non-empty name.
impl FromStr for Author {
    type Err = BadAuthor;

    fn from_str(s: &str) -> Result<Author, BadAuthor> {
        // ✂ match on s.split_once(':') with guards
        match s.split_once(':') {
            None if s == "user" => Ok(Author::User),
            Some(("agent", name)) if !name.is_empty() => Ok(Author::Agent(name.to_string())),
            _ => Err(BadAuthor(s.to_string())),
        }
        // ✂ end
    }
}

// ---- changes ------------------------------------------------------------

pub type Id = u32;

#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Add { id: Id, card: Card },
    Delete { id: Id, card: Card },
    Edit { id: Id, before: Card, after: Card },
}

impl Change {
    /// The change that puts things back.
    pub fn inverse(&self) -> Change {
        // ✂ Add and Delete swap; Edit swaps before and after
        match self {
            Change::Add { id, card } => Change::Delete {
                id: *id,
                card: card.clone(),
            },
            Change::Delete { id, card } => Change::Add {
                id: *id,
                card: card.clone(),
            },
            Change::Edit { id, before, after } => Change::Edit {
                id: *id,
                before: after.clone(),
                after: before.clone(),
            },
        }
        // ✂ end
    }
}

#[derive(Debug, PartialEq, Error)]
pub enum ApplyError {
    #[error("card {0} already exists")]
    Exists(Id),
    #[error("no card {0}")]
    Missing(Id),
    #[error("card {0} has changed since this change was made")]
    Conflict(Id),
}

/// Cards by id.
#[derive(Debug, Default, PartialEq)]
pub struct Collection {
    pub cards: BTreeMap<Id, Card>,
}

impl Collection {
    /// Apply one change, refusing anything that does not match the current
    /// state: adding an id that exists, deleting or editing one that does
    /// not, or deleting or editing a card that is not what the change
    /// expects (a conflict).
    pub fn apply(&mut self, change: &Change) -> Result<(), ApplyError> {
        // ✂ match the change; check the current card first, then insert/remove
        match change {
            Change::Add { id, card } => {
                if self.cards.contains_key(id) {
                    return Err(ApplyError::Exists(*id));
                }
                self.cards.insert(*id, card.clone());
            }
            Change::Delete { id, card }
            | Change::Edit {
                id, before: card, ..
            } => {
                let current = self.cards.get(id).ok_or(ApplyError::Missing(*id))?;
                if current != card {
                    return Err(ApplyError::Conflict(*id));
                }
                match change {
                    Change::Edit { after, .. } => {
                        self.cards.insert(*id, after.clone());
                    }
                    _ => {
                        self.cards.remove(id);
                    }
                }
            }
        }
        Ok(())
        // ✂ end
    }

    /// The next free id.
    pub fn next_id(&self) -> Id {
        self.cards.keys().next_back().map_or(1, |id| id + 1)
    }
}

// ---- change sets and history -------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct ChangeSet {
    pub author: Author,
    pub message: String,
    pub changes: Vec<Change>,
}

impl ChangeSet {
    /// The set that undoes this one: every change inverted, in reverse order.
    pub fn inverse(&self) -> ChangeSet {
        // ✂ iter().rev().map(Change::inverse)
        ChangeSet {
            author: self.author.clone(),
            message: format!("undo: {}", self.message),
            changes: self.changes.iter().rev().map(Change::inverse).collect(),
        }
        // ✂ end
    }

    /// Apply every change, or none: if one fails, undo the ones already
    /// applied (in reverse) and return the error.
    pub fn apply(&self, collection: &mut Collection) -> Result<(), ApplyError> {
        // ✂ remember how many succeeded; on error, apply their inverses backwards
        for (i, change) in self.changes.iter().enumerate() {
            if let Err(e) = collection.apply(change) {
                for done in self.changes[..i].iter().rev() {
                    collection
                        .apply(&done.inverse())
                        .expect("inverting a change that just applied cannot fail");
                }
                return Err(e);
            }
        }
        Ok(())
        // ✂ end
    }
}

#[derive(Debug, Default)]
pub struct History {
    done: Vec<ChangeSet>,
    undone: Vec<ChangeSet>,
}

impl History {
    /// Apply a set and remember it. A new change clears the redo stack.
    pub fn commit(
        &mut self,
        collection: &mut Collection,
        set: ChangeSet,
    ) -> Result<(), ApplyError> {
        // ✂ apply, then push onto done and clear undone
        set.apply(collection)?;
        self.done.push(set);
        self.undone.clear();
        Ok(())
        // ✂ end
    }

    /// Undo the latest set. Returns it, or `None` if there is nothing to undo.
    pub fn undo(&mut self, collection: &mut Collection) -> Result<Option<&ChangeSet>, ApplyError> {
        // ✂ pop from done, apply its inverse, push onto undone
        let Some(set) = self.done.pop() else {
            return Ok(None);
        };
        if let Err(e) = set.inverse().apply(collection) {
            self.done.push(set);
            return Err(e);
        }
        self.undone.push(set);
        Ok(self.undone.last())
        // ✂ end
    }

    /// Redo the latest undone set.
    pub fn redo(&mut self, collection: &mut Collection) -> Result<Option<&ChangeSet>, ApplyError> {
        // ✂ the mirror image of undo
        let Some(set) = self.undone.pop() else {
            return Ok(None);
        };
        if let Err(e) = set.apply(collection) {
            self.undone.push(set);
            return Err(e);
        }
        self.done.push(set);
        Ok(self.done.last())
        // ✂ end
    }

    /// Who made each change set still in effect, oldest first.
    pub fn authors(&self) -> Vec<&Author> {
        self.done.iter().map(|s| &s.author).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(id: Id, front: &str) -> Change {
        Change::Add {
            id,
            card: Card::new(front, "back"),
        }
    }

    fn set(author: Author, changes: Vec<Change>) -> ChangeSet {
        ChangeSet {
            author,
            message: "test".into(),
            changes,
        }
    }

    #[test]
    fn authors() {
        let claude = Author::Agent("claude".into());
        assert_eq!(claude.to_string(), "agent:claude");
        assert_eq!("agent:claude".parse(), Ok(claude));
        assert_eq!("user".parse(), Ok(Author::User));
        assert_eq!("agent:".parse::<Author>(), Err(BadAuthor("agent:".into())));
        assert!("root".parse::<Author>().is_err());
    }

    #[test]
    fn inverses() {
        let edit = Change::Edit {
            id: 1,
            before: Card::new("a", "1"),
            after: Card::new("a", "2"),
        };
        assert_eq!(edit.inverse().inverse(), edit);
        assert!(matches!(
            add(1, "a").inverse(),
            Change::Delete { id: 1, .. }
        ));
    }

    #[test]
    fn applying_checks_the_state() {
        let mut c = Collection::default();
        c.apply(&add(1, "a")).unwrap();
        assert_eq!(c.apply(&add(1, "b")), Err(ApplyError::Exists(1)));
        assert_eq!(c.apply(&add(2, "b").inverse()), Err(ApplyError::Missing(2)));
        let stale = Change::Edit {
            id: 1,
            before: Card::new("zzz", "back"),
            after: Card::new("b", "back"),
        };
        assert_eq!(c.apply(&stale), Err(ApplyError::Conflict(1)));
        assert_eq!(c.next_id(), 2);
    }

    #[test]
    fn sets_are_all_or_nothing() {
        let mut c = Collection::default();
        let bad = set(
            Author::User,
            vec![add(1, "a"), add(2, "b"), add(1, "again")],
        );
        assert_eq!(bad.apply(&mut c), Err(ApplyError::Exists(1)));
        assert_eq!(c, Collection::default());
    }

    #[test]
    fn undo_and_redo() {
        let mut c = Collection::default();
        let mut h = History::default();
        h.commit(&mut c, set(Author::User, vec![add(1, "a"), add(2, "b")]))
            .unwrap();
        let edit = Change::Edit {
            id: 1,
            before: Card::new("a", "back"),
            after: Card::new("A", "back"),
        };
        h.commit(&mut c, set(Author::Agent("claude".into()), vec![edit]))
            .unwrap();
        assert_eq!(
            h.authors(),
            [&Author::User, &Author::Agent("claude".into())]
        );

        let undone = h.undo(&mut c).unwrap().unwrap();
        assert_eq!(undone.author, Author::Agent("claude".into()));
        assert_eq!(c.cards[&1].front, "a");

        h.redo(&mut c).unwrap();
        assert_eq!(c.cards[&1].front, "A");

        h.undo(&mut c).unwrap();
        h.undo(&mut c).unwrap();
        assert!(c.cards.is_empty());
        assert!(h.undo(&mut c).unwrap().is_none());

        // A new commit clears what could have been redone.
        h.commit(&mut c, set(Author::User, vec![add(5, "e")]))
            .unwrap();
        assert!(h.redo(&mut c).unwrap().is_none());
    }
}
