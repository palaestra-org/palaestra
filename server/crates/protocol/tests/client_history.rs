//! The server's baselines against a separate model of the history that the
//! client keeps (E01-REQ-53).

mod client_model;

use client_model::ClientHistory;
use protocol::baseline::{MessageSequence, Update};

/// What a run went through, to prove that it tested something.
#[derive(Default)]
struct Covered {
    deltas: u32,
    /// Full updates sent after the server had an acknowledgement.
    fallbacks: u32,
    late_updates: u32,
}

/// Sends messages through a network that loses and delays them in both
/// directions. Time is counted in message intervals.
fn play(seed: u64, covered: &mut Covered) -> Result<(), String> {
    let mut random = fastrand::Rng::with_seed(seed);
    let loss_percent = random.u8(0..40);
    // Round trips reach far beyond the 15 messages of the window.
    let max_delay = random.u32(1..20);
    // Some messages carry no update, in some runs most of them.
    let plain_percent = random.u8(0..90);

    let mut server = MessageSequence::default();
    let mut client = ClientHistory::default();
    // Arrival time, message number, and the update if the message has one.
    let mut to_client: Vec<(u32, u32, Option<Update>)> = Vec::new();
    let mut to_server: Vec<(u32, u32)> = Vec::new();
    let mut acknowledged = false;

    for now in 0..2_000 {
        for (_, number) in to_server.extract_if(.., |(arrival, _)| *arrival <= now) {
            server.acknowledge(number);
            acknowledged = true;
        }

        let update = (random.u8(0..100) >= plain_percent).then(|| server.next_update());
        let number = update.map_or_else(|| server.next_message(), |update| update.number);
        if acknowledged && update.is_some_and(|update| update.baseline.is_none()) {
            covered.fallbacks += 1;
        }
        if random.u8(0..100) >= loss_percent {
            to_client.push((now + random.u32(0..=max_delay), number, update));
        }

        for (_, number, update) in to_client.extract_if(.., |(arrival, ..)| *arrival <= now) {
            if let Some(update) = update {
                let baseline = update.baseline.map(u64::from);
                if !client.receive(number.into(), baseline)? {
                    covered.late_updates += 1;
                    continue;
                }
                if baseline.is_some() {
                    covered.deltas += 1;
                }
            }
            // The client names the message, whatever it holds.
            if random.u8(0..100) >= loss_percent {
                to_server.push((now + random.u32(0..=max_delay), number));
            }
        }
    }
    Ok(())
}

#[test]
fn every_delta_stays_in_the_client_history_despite_loss_and_reordering() {
    // Arrange
    let mut covered = Covered::default();

    // Act
    let result = (0..100).try_for_each(|seed| {
        play(seed, &mut covered).map_err(|error| format!("seed {seed}: {error}"))
    });

    // Assert
    assert_eq!(result, Ok(()));
    assert!(covered.deltas > 0);
    assert!(covered.fallbacks > 0);
    assert!(covered.late_updates > 0);
}

/// A client that received every update up to and including `last`.
fn client_up_to(last: u64) -> ClientHistory {
    let mut client = ClientHistory::default();
    for number in 0..=last {
        client.receive(number, number.checked_sub(1)).unwrap();
    }
    client
}

#[test]
fn a_baseline_17_messages_old_fails_the_run_and_names_the_update() {
    // Arrange
    // Message 16 is lost, so update 0 is still in its place: only its age
    // rules it out.
    let mut client = client_up_to(15);

    // Act
    let error = client.receive(17, Some(0)).unwrap_err();

    // Assert
    assert!(error.starts_with("update 17 is a delta from update 0,"));
}

#[test]
fn a_baseline_17_messages_old_fails_after_later_updates_too() {
    // Arrange
    let mut client = client_up_to(20);

    // Act
    let result = client.receive(17, Some(0));

    // Assert
    assert!(result.is_err());
}

#[test]
fn messages_without_an_update_count_in_the_age_of_a_baseline() {
    // Arrange
    let mut client = client_up_to(1);

    // Act
    // Only the second update after the baseline, 17 messages later.
    let result = client.receive(18, Some(1));

    // Assert
    assert!(result.is_err());
}

#[test]
fn the_client_holds_a_baseline_15_messages_old() {
    // Arrange
    let mut client = client_up_to(14);

    // Act
    let result = client.receive(15, Some(0));

    // Assert
    assert_eq!(result, Ok(true));
}

#[test]
fn the_client_does_not_hold_a_baseline_16_messages_old() {
    // Arrange
    let mut client = client_up_to(14);

    // Act
    let result = client.receive(16, Some(0));

    // Assert
    assert!(result.is_err());
}

#[test]
fn a_baseline_that_never_arrived_fails_the_run() {
    // Arrange
    let mut client = client_up_to(3);

    // Act
    // Update 4 is lost, and update 5 is built on it.
    let result = client.receive(5, Some(4));

    // Assert
    assert!(result.is_err());
}
