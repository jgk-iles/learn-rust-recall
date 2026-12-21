use super::{Memory, Scheduler};
use crate::card::Rating;

/// The Leitner system: cards move between boxes, and each box is reviewed
/// half as often as the one before it.
///
/// Good moves a card up one box, Easy up two, Hard keeps it where it is and
/// Again sends it back to the first box.
#[derive(Debug, Clone, Copy, Default)]
pub struct Leitner;

/// The interval, in days, of each box.
pub const BOXES: [u32; 7] = [1, 2, 4, 8, 16, 32, 64];

impl Leitner {
    /// Which box a memory is in, from its interval.
    pub fn box_of(memory: Memory) -> usize {
        BOXES
            .iter()
            .position(|&days| f64::from(days) >= memory.stability)
            .unwrap_or(BOXES.len() - 1)
    }
}

impl Scheduler for Leitner {
    fn name(&self) -> &'static str {
        "leitner"
    }

    fn review(&self, memory: Option<Memory>, _elapsed_days: f64, rating: Rating) -> Memory {
        let current = memory.map(Leitner::box_of);
        let next = match (current, rating) {
            (_, Rating::Again) => 0,
            (None, Rating::Hard | Rating::Good) => 0,
            (None, Rating::Easy) => 1,
            (Some(b), Rating::Hard) => b,
            (Some(b), Rating::Good) => b + 1,
            (Some(b), Rating::Easy) => b + 2,
        }
        .min(BOXES.len() - 1);
        Memory {
            stability: f64::from(BOXES[next]),
            difficulty: memory.map_or(5.0, |m| m.difficulty),
        }
    }

    fn interval_days(&self, memory: Memory) -> u32 {
        BOXES[Leitner::box_of(memory)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Rating::*;

    fn run(ratings: &[Rating]) -> Vec<u32> {
        let mut memory = None;
        ratings
            .iter()
            .map(|&r| {
                let m = Leitner.review(memory, 0.0, r);
                memory = Some(m);
                Leitner.interval_days(m)
            })
            .collect()
    }

    #[test]
    fn climbs_and_falls() {
        assert_eq!(run(&[Good, Good, Good, Hard, Easy]), [1, 2, 4, 4, 16]);
        assert_eq!(run(&[Easy, Good, Again, Good]), [2, 4, 1, 2]);
    }

    #[test]
    fn tops_out() {
        assert_eq!(*run(&[Easy; 10]).last().unwrap(), 64);
    }
}
