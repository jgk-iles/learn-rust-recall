//! Chapter 2: Values, types and functions.

/// Percentage of correct answers in a session, from 0.0 to 100.0.
/// A session with no answers counts as 0%.
pub fn percent_correct(correct: u32, total: u32) -> f64 {
    // ✂ guard against total == 0, then convert both to f64 with `as`
    if total == 0 {
        return 0.0;
    }
    correct as f64 / total as f64 * 100.0
    // ✂ end
}

/// A friendly label for a study streak.
///
/// - 0 days: "start today"
/// - 1 day: "1 day"
/// - 2 to 6 days: "N days"
/// - 7 or more: "N days, keep it up!"
pub fn streak_label(days: u32) -> String {
    // ✂ an if / else if / else chain that returns a String
    if days == 0 {
        String::from("start today")
    } else if days == 1 {
        String::from("1 day")
    } else if days < 7 {
        format!("{days} days")
    } else {
        format!("{days} days, keep it up!")
    }
    // ✂ end
}

/// Total minutes spent if every card takes `seconds_per_card` seconds,
/// rounded down to whole minutes.
pub fn minutes_for(cards: u32, seconds_per_card: u32) -> u32 {
    // ✂ integer division rounds down for you
    cards * seconds_per_card / 60
    // ✂ end
}

/// Add up the review counts for the last `days` days, where day `d`
/// had `d * 2` reviews (day 1 had 2, day 2 had 4, ...). Use a loop.
pub fn reviews_over(days: u32) -> u32 {
    // ✂ a for loop over 1..=days with a mutable total
    let mut total = 0;
    for d in 1..=days {
        total += d * 2;
    }
    total
    // ✂ end
}

/// A card as a tuple of (front, back). Return it flipped: (back, front).
pub fn flip(card: (&'static str, &'static str)) -> (&'static str, &'static str) {
    // ✂ destructure the tuple with let (a, b) = card;
    let (front, back) = card;
    (back, front)
    // ✂ end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent() {
        assert_eq!(percent_correct(3, 4), 75.0);
        assert_eq!(percent_correct(0, 0), 0.0);
        assert_eq!(percent_correct(10, 10), 100.0);
    }

    #[test]
    fn streaks() {
        assert_eq!(streak_label(0), "start today");
        assert_eq!(streak_label(1), "1 day");
        assert_eq!(streak_label(4), "4 days");
        assert_eq!(streak_label(30), "30 days, keep it up!");
    }

    #[test]
    fn minutes() {
        assert_eq!(minutes_for(20, 9), 3);
        assert_eq!(minutes_for(1, 59), 0);
    }

    #[test]
    fn loops() {
        assert_eq!(reviews_over(0), 0);
        assert_eq!(reviews_over(3), 12);
    }

    #[test]
    fn tuples() {
        assert_eq!(flip(("hola", "hello")), ("hello", "hola"));
    }
}
