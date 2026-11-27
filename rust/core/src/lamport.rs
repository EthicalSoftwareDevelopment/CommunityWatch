//! A minimal Lamport logical clock.
//!
//! Wall clocks on phones drift and cannot be trusted across an untrusted P2P
//! network. Lamport timestamps give us a *causal* ordering that does not depend
//! on synchronised time, used to order competing bulletin-board records.

/// A monotonically increasing logical clock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct LamportClock {
    logical: u64,
}

impl LamportClock {
    /// Create a clock starting at zero.
    pub fn new() -> Self {
        Self { logical: 0 }
    }

    /// Advance the clock for a local event and return the new value.
    pub fn tick(&mut self) -> u64 {
        self.logical += 1;
        self.logical
    }

    /// Merge an observed remote timestamp, then advance. Returns the new value.
    ///
    /// `self = max(self, remote) + 1`.
    pub fn observe(&mut self, remote: u64) -> u64 {
        self.logical = self.logical.max(remote) + 1;
        self.logical
    }

    /// The current logical time.
    pub fn value(&self) -> u64 {
        self.logical
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_increments_monotonically() {
        let mut c = LamportClock::new();
        assert_eq!(c.tick(), 1);
        assert_eq!(c.tick(), 2);
        assert_eq!(c.value(), 2);
    }

    #[test]
    fn observe_takes_max_plus_one() {
        let mut c = LamportClock::new();
        c.tick(); // local = 1
        assert_eq!(c.observe(10), 11);
        // A smaller remote value still advances by one from the local max.
        assert_eq!(c.observe(3), 12);
    }

    #[test]
    fn total_order_across_nodes() {
        let mut a = LamportClock::new();
        let mut b = LamportClock::new();
        let ea = a.tick();
        let eb = b.observe(ea); // b sees a's event
        assert!(eb > ea, "event causally after must have a larger timestamp");
    }
}
