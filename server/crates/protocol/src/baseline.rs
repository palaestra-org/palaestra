//! The numbers of the messages sent to a client, and the update that each
//! delta is built on (AD-1).
//!
//! One number counts every message to a client, from 1, whatever the message
//! holds, and the client names the last one it received.

/// The client keeps 16 places, so a baseline is at most 15 messages old.
const MAX_BASELINE_AGE: u32 = 15;

/// A message that carries an update.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Update {
    /// Number of the message.
    pub number: u32,
    /// Number of the message whose update this one is a delta from; `None`
    /// for a full update.
    pub baseline: Option<u32>,
}

impl Update {
    /// How many messages back the baseline is, as the header of an update
    /// says it: 0 for a full update.
    pub fn distance(&self) -> u8 {
        self.baseline
            .map_or(0, |baseline| (self.number - baseline) as u8)
    }
}

/// The messages sent to one client, and what the client acknowledged.
#[derive(Debug, Default)]
pub struct MessageSequence {
    last: u32,
    /// Message `m`, if it carried an update, sits in place `m % 16`.
    updates: [Option<u32>; MAX_BASELINE_AGE as usize + 1],
    newest_acknowledged: Option<u32>,
}

impl MessageSequence {
    /// Numbers a message that carries no update.
    pub fn next_message(&mut self) -> u32 {
        self.last += 1;
        self.last
    }

    /// Numbers a message that carries an update, and chooses its baseline.
    pub fn next_update(&mut self) -> Update {
        let number = self.next_message();
        *self.place(number) = Some(number);
        Update {
            number,
            baseline: self
                .newest_acknowledged
                .filter(|acknowledged| number - acknowledged <= MAX_BASELINE_AGE),
        }
    }

    /// Records a message number that the client names.
    ///
    /// The number of a message without an update, of a message never sent,
    /// or an older one than before changes nothing.
    pub fn acknowledge(&mut self, number: u32) {
        if *self.place(number) == Some(number) {
            self.newest_acknowledged = self.newest_acknowledged.max(Some(number));
        }
    }

    fn place(&mut self, number: u32) -> &mut Option<u32> {
        let index = number as usize % self.updates.len();
        &mut self.updates[index]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A server whose message 1, an update, the client acknowledged.
    fn acknowledged_up_to_1() -> MessageSequence {
        let mut messages = MessageSequence::default();
        messages.next_update();
        messages.acknowledge(1);
        messages
    }

    /// Sends messages without an update, then the update numbered `number`.
    fn update_numbered(messages: &mut MessageSequence, number: u32) -> Update {
        while messages.next_message() + 1 < number {}
        messages.next_update()
    }

    #[test]
    fn one_number_counts_every_message_from_1() {
        let mut messages = MessageSequence::default();

        assert_eq!(messages.next_message(), 1);
        assert_eq!(messages.next_update().number, 2);
        assert_eq!(messages.next_message(), 3);
    }

    // E01-REQ-04
    #[test]
    fn a_delta_is_built_on_an_update_acknowledged_1_to_15_messages_old() {
        for age in 1..=15 {
            let mut messages = acknowledged_up_to_1();
            let update = (0..age).map(|_| messages.next_update()).last().unwrap();

            assert_eq!(update.baseline, Some(1), "age {age}");
            assert_eq!(update.distance(), age as u8);
        }
    }

    // E01-REQ-05
    #[test]
    fn a_full_update_follows_an_acknowledgement_16_messages_old() {
        let mut messages = acknowledged_up_to_1();
        // Only the second update, but 16 messages after the first.
        let update = update_numbered(&mut messages, 17);

        assert_eq!(update.baseline, None);
        assert_eq!(update.distance(), 0);
    }

    // E01-REQ-05
    #[test]
    fn a_full_update_follows_when_nothing_was_acknowledged() {
        let mut messages = MessageSequence::default();

        assert_eq!(messages.next_update().baseline, None);
        assert_eq!(messages.next_update().baseline, None);
    }

    #[test]
    fn a_late_acknowledgement_does_not_bring_back_an_older_baseline() {
        let mut messages = acknowledged_up_to_1();
        messages.next_update();
        messages.acknowledge(2);
        messages.acknowledge(1);

        assert_eq!(messages.next_update().baseline, Some(2));
    }

    #[test]
    fn a_message_without_an_update_is_never_a_baseline() {
        let mut messages = acknowledged_up_to_1();
        let number = messages.next_message();
        messages.acknowledge(number);

        assert_eq!(messages.next_update().baseline, Some(1));
    }

    #[test]
    fn an_acknowledgement_of_a_message_never_sent_is_ignored() {
        let mut messages = acknowledged_up_to_1();
        // 17 would sit in the same place as message 1.
        messages.acknowledge(17);

        assert_eq!(update_numbered(&mut messages, 10).baseline, Some(1));
    }
}
