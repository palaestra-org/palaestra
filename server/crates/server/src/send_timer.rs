//! When updates leave. Send times are computed from a fixed origin, never
//! from the previous send (AD-8).

use std::num::NonZeroU32;
use std::time::{Duration, Instant};

use crate::clock::Clock;

/// The send times of the updates: send time `n` is origin + `n` / rate.
#[derive(Debug)]
pub struct SendTimer {
    origin: Instant,
    rate: NonZeroU32,
    /// First send time that has not come yet.
    next: u64,
}

impl SendTimer {
    /// Takes the current time as the origin, at `rate` updates per second.
    pub fn new(rate: NonZeroU32, clock: &impl Clock) -> Self {
        Self {
            origin: clock.now(),
            rate,
            next: 0,
        }
    }

    /// When the next update is due.
    pub fn next_send_time(&self) -> Instant {
        let rate = u64::from(self.rate.get());
        self.origin
            + Duration::from_secs(self.next / rate)
            + Duration::from_secs(self.next % rate) / self.rate.get()
    }

    /// The planned time of the update to send now, if one is due.
    ///
    /// A late server sends one update, not a burst: it skips the earlier
    /// send times that have passed.
    pub fn poll(&mut self, clock: &impl Clock) -> Option<Instant> {
        let now = clock.now();
        let mut due = None;
        while self.next_send_time() <= now {
            due = Some(self.next_send_time());
            self.next += 1;
        }
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::TestClock;

    const RATE: NonZeroU32 = NonZeroU32::new(60).unwrap();

    // E01-REQ-03: each send time is within 1 ms of origin + n / rate.
    #[test]
    fn send_times_do_not_drift_over_an_hour_of_late_wake_ups() {
        let clock = TestClock::new();
        let origin = clock.now();
        let mut timer = SendTimer::new(RATE, &clock);
        // Uneven wake-ups, all shorter than the 16.7 ms between two updates.
        let mut steps = [900, 7_300, 16_000, 3_100].into_iter().cycle();

        let mut n = 0_u32;
        while n <= 60 * 3_600 {
            if let Some(planned) = timer.poll(&clock) {
                let expected = f64::from(n) / 60.0;
                let error = (planned - origin).as_secs_f64() - expected;
                assert!(error.abs() <= 0.001, "update {n} is off by {error} s");
                n += 1;
            }
            clock.advance(Duration::from_micros(steps.next().unwrap()));
        }
    }

    #[test]
    fn a_late_server_sends_one_update_and_stays_on_the_grid() {
        let clock = TestClock::new();
        let origin = clock.now();
        let mut timer = SendTimer::new(RATE, &clock);
        assert_eq!(timer.poll(&clock), Some(origin));
        assert_eq!(timer.poll(&clock), None);

        // 105 ms late: updates 1 to 6 are due, and only the latest one leaves.
        clock.advance(Duration::from_millis(105));
        assert_eq!(
            timer.poll(&clock),
            Some(origin + Duration::from_millis(100))
        );
        assert_eq!(timer.poll(&clock), None);
        // Update 7 is planned at 7 / 60 s.
        assert_eq!(
            timer.next_send_time(),
            origin + Duration::from_nanos(116_666_666)
        );
    }
}
