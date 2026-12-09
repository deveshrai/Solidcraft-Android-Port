//! Back presses, from either of the two ways Android hands them over: as a key in the window's
//! input queue (before Android 16, or without predictive back) and through the activity's back
//! callback. Android 16 sends one press both ways when the window leaves the key unhandled, so a
//! press that follows another within `SAME_PRESS` is the same press: counted twice, it closed
//! Messages and then left the app.

use std::time::{Duration, Instant};

/// Both deliveries of one press arrive within a frame or two of each other; a person pressing
/// twice is slower than this.
const SAME_PRESS: Duration = Duration::from_millis(200);

#[derive(Default)]
pub struct Backs {
    pending: bool,
    last: Option<Instant>,
}

impl Backs {
    /// A press arrived, by either way.
    pub fn press(&mut self, now: Instant) {
        if self.last.is_some_and(|last| now.saturating_duration_since(last) < SAME_PRESS) {
            return;
        }
        self.last = Some(now);
        self.pending = true;
    }

    /// Whether a press came since the last call.
    pub fn take(&mut self) -> bool {
        std::mem::take(&mut self.pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_press_sent_both_ways_counts_once_and_two_presses_count_twice() {
        let start = Instant::now();
        let mut backs = Backs::default();
        backs.press(start);
        assert!(backs.take());
        // The callback's copy, a frame later, after the key's press was handled.
        backs.press(start + Duration::from_millis(30));
        assert!(!backs.take(), "the second delivery of one press is dropped");
        backs.press(start + Duration::from_millis(600));
        assert!(backs.take(), "a second press is a press");
        assert!(!backs.take());
    }
}
