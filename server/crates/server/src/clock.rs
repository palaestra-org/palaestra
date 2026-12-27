//! The game server reads time only from a [`Clock`], which a test replaces
//! (E01-REQ-52).

use std::time::Instant;

/// Where the server reads the time.
pub trait Clock {
    fn now(&self) -> Instant;
}

/// The monotonic clock of the machine.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    // The one place that reads the machine's clock.
    #[expect(clippy::disallowed_methods)]
    fn now(&self) -> Instant {
        Instant::now()
    }
}

/// A clock that moves only when a test tells it to.
#[cfg(test)]
pub(crate) struct TestClock(std::cell::Cell<Instant>);

#[cfg(test)]
impl TestClock {
    pub(crate) fn new() -> Self {
        Self(std::cell::Cell::new(SystemClock.now()))
    }

    pub(crate) fn advance(&self, by: std::time::Duration) {
        self.0.set(self.0.get() + by);
    }
}

#[cfg(test)]
impl Clock for TestClock {
    fn now(&self) -> Instant {
        self.0.get()
    }
}
