//! Writes the content of an update.

use std::collections::BTreeMap;

use super::{
    AFTER_GLASS, CLIENT_NUMBER, COUNTERS, Content, MAX_CLIENTS, NO_OBJECT, OBJECT_NUMBER,
    PLAYER_LAST, PLAYER_STEPS, STEPS, State, UNBUILT_PARTS, UpdateError, resent, reset,
};
use crate::bits::{BitWriter, width};
use crate::fields::Field;
use crate::tables::{CLIENT, MATCH, PLAYER};

/// Writes the content of an update.
pub fn write(
    content: &Content,
    time: u32,
    baseline: Option<&State>,
) -> Result<Vec<u8>, UpdateError> {
    let writer = &mut BitWriter::new();
    let zero = State::default();
    let old = baseline.unwrap_or(&zero);
    let new = &content.state;

    writer.bit(baseline.is_some());
    writer.number(0, None, 0);
    writer.bit(false);
    write_element(writer, &MATCH, &old.match_state, &new.match_state, time)
        .map_err(unwritable("match"))?;

    writer.bit(baseline.is_some());
    writer.bit(content.position_from_zero);
    writer.bit(content.vehicle_from_zero);
    writer.bit(false);
    let old_player = reset(
        &old.player,
        content.position_from_zero,
        content.vehicle_from_zero,
    );
    let changed = changed_fields(&old_player, &new.player);
    let past_last = changed.last().map_or(0, |&last| last as u32 + 1);
    writer.bits(PLAYER_LAST, past_last);
    write_fields(
        writer,
        &PLAYER,
        &old_player,
        &new.player,
        &changed,
        PLAYER_STEPS,
        time,
    )
    .map_err(unwritable("player"))?;
    write_counters(writer, old.counters, new.counters).map_err(unwritable("counters"))?;
    for _ in UNBUILT_PARTS {
        writer.bit(false);
    }

    writer.number(OBJECT_NUMBER, None, NO_OBJECT);
    write_clients(writer, &old.clients, &new.clients, time).map_err(unwritable("client"))?;

    // No actor and no glass.
    writer.bit(false);
    writer.bit(false);
    writer.bytes(&AFTER_GLASS);
    writer.bits(2, 0);
    Ok(std::mem::take(writer).into_bytes())
}

/// The error for the place of a table that cannot be written.
fn unwritable(table: &'static str) -> impl Fn(usize) -> UpdateError {
    move |place| UpdateError::Unwritable { table, place }
}

/// The places of the values that differ, rising.
fn changed_fields<const N: usize>(old: &[u32; N], new: &[u32; N]) -> Vec<usize> {
    let pairs = old.iter().zip(new).enumerate();
    pairs
        .filter(|(_, (old, new))| old != new)
        .map(|(place, _)| place)
        .collect()
}

fn write_element<const N: usize>(
    writer: &mut BitWriter,
    table: &[Field; N],
    old: &[u32; N],
    new: &[u32; N],
    time: u32,
) -> Result<(), usize> {
    let changed = changed_fields(old, new);
    writer.bit(!changed.is_empty());
    let Some(&last) = changed.last() else {
        return Ok(());
    };
    writer.bit(false);
    writer.bits(width(table.len() as u32), last as u32);
    write_fields(writer, table, old, new, &changed, STEPS, time)
}

fn write_fields(
    writer: &mut BitWriter,
    table: &[Field],
    old: &[u32],
    new: &[u32],
    changed: &[usize],
    group: u32,
    time: u32,
) -> Result<(), usize> {
    let mut previous = None;
    for &place in changed {
        let step = previous.map_or(place + 1, |previous| place - previous);
        writer.step(group, step as u32);
        table[place]
            .write(writer, old[place], new[place], time)
            .map_err(|_| place)?;
        previous = Some(place);
    }
    for place in previous.into_iter().flat_map(|last| resent(table, last)) {
        table[place]
            .write(writer, old[place], new[place], time)
            .map_err(|_| place)?;
    }
    Ok(())
}

fn write_counters(
    writer: &mut BitWriter,
    old: [u16; COUNTERS],
    new: [u16; COUNTERS],
) -> Result<(), usize> {
    let mut sent = 0;
    for place in 0..COUNTERS {
        sent |= u32::from(old[place] != new[place]) << place;
    }
    writer.bit(sent != 0);
    if sent == 0 {
        return Ok(());
    }
    writer.bits(COUNTERS as u32, sent);
    for (place, counter) in new.into_iter().enumerate() {
        if sent & 1 << place == 0 {
            continue;
        }
        if place + 1 == COUNTERS {
            let byte = u8::try_from(counter).map_err(|_| place)?;
            writer.bytes(&[byte]);
        } else {
            writer.bytes(&counter.to_le_bytes());
        }
    }
    Ok(())
}

fn write_clients(
    writer: &mut BitWriter,
    old: &BTreeMap<u8, [u32; CLIENT.len()]>,
    new: &BTreeMap<u8, [u32; CLIENT.len()]>,
    time: u32,
) -> Result<(), usize> {
    let zero = [0; CLIENT.len()];
    let mut last = None;
    for number in 0..MAX_CLIENTS {
        let (old, new) = (old.get(&number), new.get(&number));
        if old == new {
            continue;
        }
        writer.bit(true);
        writer.number(CLIENT_NUMBER, last, number.into());
        last = Some(number.into());
        writer.bit(new.is_none());
        if let Some(new) = new {
            write_element(writer, &CLIENT, old.unwrap_or(&zero), new, time)?;
        }
    }
    writer.bit(false);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::fixtures::{
        TIME, a_client_coming_back, a_client_leaving, a_client_unchanged, a_group_from_zero,
        a_last_field_sent_again, a_new_client_of_zeros, a_position_from_zero,
        client_fields_sent_again, full_update, many_changes, smallest_update, the_last_field,
    };

    #[test]
    fn the_smallest_update_holds_one_changed_field() {
        // Arrange
        let (baseline, content, bytes) = smallest_update();

        // Act
        let found = write(&content, TIME, Some(&baseline));

        // Assert
        assert_eq!(found.as_deref(), Ok(&bytes[..]));
    }

    #[test]
    fn a_full_update_brings_the_match_the_counters_and_a_client() {
        // Arrange
        let (content, bytes) = full_update();

        // Act
        let found = write(&content, TIME, None);

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn a_player_who_leaves_is_removed() {
        // Arrange
        let (baseline, content, bytes) = a_client_leaving();

        // Act
        let found = write(&content, TIME, Some(&baseline));

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn a_delta_writes_every_part_that_changed() {
        // Arrange
        let (baseline, content, bytes) = many_changes();

        // Act
        let found = write(&content, TIME, Some(&baseline));

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn a_position_sent_from_zero_is_written_whole() {
        // Arrange
        let (baseline, content, bytes) = a_position_from_zero();

        // Act
        let found = write(&content, TIME, Some(&baseline));

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn the_last_field_of_the_player_is_written() {
        // Arrange
        let (content, bytes) = the_last_field();

        // Act
        let found = write(&content, TIME, None);

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn a_client_that_does_not_change_is_not_sent() {
        // Arrange
        let (baseline, content, bytes) = a_client_unchanged();

        // Act
        let found = write(&content, TIME, Some(&baseline));

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn a_last_changed_field_is_not_written_again() {
        // Arrange
        let (baseline, content, bytes) = a_last_field_sent_again();

        // Act
        let found = write(&content, TIME, Some(&baseline));

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn the_fields_of_a_client_sent_again_are_written() {
        // Arrange
        let (baseline, content, bytes) = client_fields_sent_again();

        // Act
        let found = write(&content, TIME, Some(&baseline));

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn a_new_client_of_zeros_is_announced() {
        // Arrange
        let (content, bytes) = a_new_client_of_zeros();

        // Act
        let found = write(&content, TIME, None);

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn a_client_that_comes_back_is_written_from_zero() {
        // Arrange
        let (_, [(gone, _), (back, bytes)]) = a_client_coming_back();

        // Act
        let found = write(&back, TIME, Some(&gone.state));

        // Assert
        assert_eq!(found, Ok(bytes));
    }

    #[test]
    fn only_the_group_sent_from_zero_is_left_out() {
        for vehicle in [false, true] {
            // Arrange
            let (baseline, content, bytes) = a_group_from_zero(vehicle);

            // Act
            let found = write(&content, TIME, Some(&baseline));

            // Assert
            assert_eq!(found, Ok(bytes), "vehicle: {vehicle}");
        }
    }

    #[test]
    fn a_value_that_cannot_be_written_is_named_by_its_table_and_place() {
        type Wrong = fn(&mut Content);
        let cases: [(&str, usize, Wrong); 4] = [
            ("match", 0, |c| c.state.match_state[0] = 2),
            // Bits 0 and 30 of the flags of the player, from 0.
            ("player", 20, |c| c.state.player[20] = 1 | 1 << 30),
            ("counters", 3, |c| c.state.counters[3] = 256),
            ("client", 1, |c| c.state.client_mut(0).unwrap()[1] = 64),
        ];
        for (table, place, wrong) in cases {
            // Arrange
            let mut content = Content::default();
            wrong(&mut content);

            // Act
            let result = write(&content, TIME, None);

            // Assert
            assert_eq!(result, Err(UpdateError::Unwritable { table, place }));
        }
    }

    #[test]
    fn one_bit_past_the_24th_of_the_flags_is_written_alone() {
        // Arrange
        let mut content = Content::default();
        content.state.player[20] = 1 << 30;

        // Act
        let result = write(&content, TIME, None);

        // Assert
        assert!(result.is_ok());
    }

    #[test]
    fn the_error_of_a_value_that_cannot_be_written_holds_no_value() {
        // Arrange
        let error = UpdateError::Unwritable {
            table: "player",
            place: 20,
        };

        // Act
        let printed = error.to_string();

        // Assert
        assert_eq!(printed, "field 20 of the player cannot hold its value");
    }
}
