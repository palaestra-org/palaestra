//! A client that sends nothing is lost. This tells when; removing its player and
//! freeing the slot come with the connection code.

use std::time::{Duration, Instant};

use crate::clock::Clock;

/// Silence after which a client is lost. Assumption: 30 seconds suits the game.
const SILENCE_LIMIT: Duration = Duration::from_secs(30);

/// When a client was last heard.
#[derive(Debug, Clone, Copy)]
pub struct LastHeard(Instant);

impl LastHeard {
    /// A client that is heard now.
    pub fn new(clock: &impl Clock) -> Self {
        Self(clock.now())
    }

    /// Records that the client sent something.
    pub fn heard(&mut self, clock: &impl Clock) {
        self.0 = clock.now();
    }

    /// Whether the client sent nothing for [`SILENCE_LIMIT`].
    pub fn is_lost(&self, clock: &impl Clock) -> bool {
        clock.now().duration_since(self.0) >= SILENCE_LIMIT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::TestClock;

    #[test]
    fn a_client_is_kept_just_under_30_seconds_of_silence() {
        // Arrange
        let clock = TestClock::new();
        let client = LastHeard::new(&clock);
        clock.advance(Duration::from_millis(29_999));

        // Act
        let lost = client.is_lost(&clock);

        // Assert
        assert!(!lost);
    }

    #[test]
    fn a_client_is_lost_after_30_seconds_of_silence() {
        // Arrange
        let clock = TestClock::new();
        let client = LastHeard::new(&clock);
        clock.advance(Duration::from_millis(29_999));
        clock.advance(Duration::from_millis(1));

        // Act
        let lost = client.is_lost(&clock);

        // Assert
        assert!(lost);
    }

    #[test]
    fn a_message_restarts_the_count() {
        // Arrange
        let clock = TestClock::new();
        let mut client = LastHeard::new(&clock);
        clock.advance(Duration::from_secs(20));
        client.heard(&clock);
        clock.advance(Duration::from_secs(20));

        // Act
        let lost = client.is_lost(&clock);

        // Assert
        assert!(!lost);
    }

    #[test]
    fn a_client_is_lost_30_seconds_after_its_last_message() {
        // Arrange
        let clock = TestClock::new();
        let mut client = LastHeard::new(&clock);
        clock.advance(Duration::from_secs(20));
        client.heard(&clock);
        clock.advance(Duration::from_secs(20));
        clock.advance(Duration::from_secs(10));

        // Act
        let lost = client.is_lost(&clock);

        // Assert
        assert!(lost);
    }
}
