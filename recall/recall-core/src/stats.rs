use crate::card::Rating;

/// A summary of one study session.
#[derive(Debug, Default, PartialEq)]
pub struct SessionStats {
    pub reviewed: usize,
    pub counts: [usize; 4],
}

impl SessionStats {
    pub fn record(&mut self, rating: Rating) {
        self.reviewed += 1;
        self.counts[rating as usize] += 1;
    }

    pub fn count(&self, rating: Rating) -> usize {
        self.counts[rating as usize]
    }

    pub fn passed(&self) -> usize {
        self.reviewed - self.count(Rating::Again)
    }

    /// Percent of cards passed, 0 for an empty session.
    pub fn percent_passed(&self) -> f64 {
        if self.reviewed == 0 {
            0.0
        } else {
            self.passed() as f64 / self.reviewed as f64 * 100.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records() {
        let mut s = SessionStats::default();
        for r in [Rating::Good, Rating::Again, Rating::Easy, Rating::Good] {
            s.record(r);
        }
        assert_eq!(s.reviewed, 4);
        assert_eq!(s.count(Rating::Good), 2);
        assert_eq!(s.passed(), 3);
        assert_eq!(s.percent_passed(), 75.0);
    }
}
