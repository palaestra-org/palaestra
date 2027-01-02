use proptest::prelude::*;

use super::*;
use crate::bits::{BitWriter, written};
use crate::update::fixtures::{
    TIME, a_client_coming_back, a_client_leaving, a_client_unchanged, a_group_from_zero,
    a_last_field_sent_again, a_new_client_of_zeros, a_position_from_zero, client_fields_sent_again,
    full_update, many_changes, no_object_then, smallest_update, the_last_field,
    unchanged_until_counters,
};
use crate::update::write;

#[test]
fn the_smallest_update_is_read() {
    // Arrange
    let (baseline, content, bytes) = smallest_update();

    // Act
    let found = read(&bytes, TIME, Some(&baseline));

    // Assert
    assert_eq!(found, Ok((content, &[][..])));
}

#[test]
fn what_follows_the_content_is_left_unread() {
    // Arrange
    let (baseline, _, bytes) = smallest_update();
    let message = [&bytes[..], &[0x0e]].concat();

    // Act
    let rest = read(&message, TIME, Some(&baseline)).map(|(_, rest)| rest);

    // Assert
    assert_eq!(rest, Ok(&[0x0e][..]));
}

#[test]
fn a_full_update_is_read() {
    // Arrange
    let (content, bytes) = full_update();

    // Act
    let found = read(&bytes, TIME, None);

    // Assert
    assert_eq!(found, Ok((content, &[][..])));
}

#[test]
fn the_removal_of_a_player_is_read() {
    // Arrange
    let (baseline, content, bytes) = a_client_leaving();

    // Act
    let found = read(&bytes, TIME, Some(&baseline));

    // Assert
    assert_eq!(found, Ok((content, &[][..])));
}

#[test]
fn a_delta_is_read_in_every_part() {
    // Arrange
    let (baseline, content, bytes) = many_changes();

    // Act
    let found = read(&bytes, TIME, Some(&baseline));

    // Assert
    assert_eq!(found, Ok((content, &[][..])));
}

#[test]
fn a_position_sent_from_zero_is_read() {
    // Arrange
    let (baseline, content, bytes) = a_position_from_zero();

    // Act
    let found = read(&bytes, TIME, Some(&baseline));

    // Assert
    assert_eq!(found, Ok((content, &[][..])));
}

#[test]
fn the_last_field_of_the_player_is_read() {
    // Arrange
    let (content, bytes) = the_last_field();

    // Act
    let found = read(&bytes, TIME, None);

    // Assert
    assert_eq!(found, Ok((content, &[][..])));
}

#[test]
fn an_update_cut_short_anywhere_is_refused() {
    // Arrange
    let (baseline, _, bytes) = many_changes();

    for length in 0..bytes.len() {
        // Act
        let found = read(&bytes[..length], TIME, Some(&baseline));

        // Assert
        assert!(found.is_err(), "{length}");
    }
}

/// From the objects to the end, with a measure.
fn no_object_then_measures(w: &mut BitWriter) {
    w.number(10, None, 1023);
    w.bits(3, 0);
    w.bytes(&[0xca, 0x75]);
    w.bits(2, 0b01);
}

/// An element of the match or of a client that says its last changed field.
fn element(w: &mut BitWriter, width: u32, last: u32) {
    w.bit(false); // not removed
    w.bit(true); // changed
    w.bit(false); // ignored
    w.bits(width, last);
}

#[test]
fn a_field_past_the_last_one_of_its_table_is_refused() {
    type Body = fn(&mut BitWriter);
    let cases: [Body; 4] = [
        // The match has 29 fields, a client 67, the player 221.
        |w| {
            w.bits(2, 0b10);
            element(w, 5, 29);
        },
        |w| {
            unchanged_until_counters(w, false);
            w.bits(6, 0);
            no_object_then(w, |w| {
                w.bit(true);
                w.number(5, None, 0);
                element(w, 7, 67);
            });
        },
        |w| {
            w.bits(2, 0b10);
            w.bits(2, 0); // the match unchanged
            w.bits(4, 0);
            w.bits(8, 222);
        },
        // A step past the last changed field that was announced.
        |w| {
            w.bits(2, 0b10);
            element(w, 5, 1);
            w.bits(3, 0b100);
        },
    ];
    for body in cases {
        // Arrange
        let bytes = written(body);

        // Act
        let found = read(&bytes, TIME, None);

        // Assert
        assert_eq!(
            found,
            Err(UpdateError::Malformed("a field past the last one"))
        );
    }
}

#[test]
fn clients_that_do_not_rise_below_32_are_refused() {
    // Each pair: a client that joins with nothing changed, then another.
    for (first, second) in [(5, 3), (5, 5), (31, 32)] {
        // Arrange
        let bytes = written(|w| {
            unchanged_until_counters(w, false);
            w.bits(6, 0);
            w.number(10, None, 1023);
            w.bit(true);
            w.number(5, None, first);
            w.bits(2, 0);
            w.bit(true);
            w.number(5, Some(first), second);
            w.bits(2, 0);
        });

        // Act
        let found = read(&bytes, TIME, None);

        // Assert
        let refused = Err(UpdateError::Malformed("a client out of order"));
        assert_eq!(found, refused, "{first} then {second}");
    }
}

#[test]
fn a_removed_match_is_refused() {
    // Arrange
    let bytes = written(|w| w.bits(3, 0b110));

    // Act
    let found = read(&bytes, TIME, None);

    // Assert
    assert_eq!(found, Err(UpdateError::Malformed("the match removed")));
}

#[test]
fn a_wrong_mark_after_the_glass_is_refused() {
    // Arrange
    let mut bytes = full_update().1;
    let mark = bytes.windows(2).position(|pair| pair == [0xca, 0x75]);
    bytes[mark.unwrap()] = 0xcb;

    // Act
    let found = read(&bytes, TIME, None);

    // Assert
    assert_eq!(
        found,
        Err(UpdateError::Malformed("no mark after the glass"))
    );
}

#[test]
fn a_client_that_does_not_change_is_kept() {
    // Arrange
    let (baseline, content, bytes) = a_client_unchanged();

    // Act
    let found = read(&bytes, TIME, Some(&baseline));

    // Assert
    assert_eq!(found, Ok((content, &[][..])));
}

#[test]
fn a_last_changed_field_is_not_read_again() {
    // Arrange
    let (baseline, content, bytes) = a_last_field_sent_again();

    // Act
    let found = read(&bytes, TIME, Some(&baseline));

    // Assert
    assert_eq!(found, Ok((content, &[][..])));
}

#[test]
fn the_fields_of_a_client_sent_again_are_read() {
    // Arrange
    let (baseline, content, bytes) = client_fields_sent_again();

    // Act
    let found = read(&bytes, TIME, Some(&baseline));

    // Assert
    assert_eq!(found, Ok((content, &[][..])));
}

#[test]
fn a_new_client_of_zeros_is_there() {
    // Arrange
    let (content, bytes) = a_new_client_of_zeros();

    // Act
    let found = read(&bytes, TIME, None);

    // Assert
    assert_eq!(found, Ok((content, &[][..])));
}

#[test]
fn a_client_that_left_comes_back_from_zero() {
    // Arrange
    let (before, [(gone, leaving), (back, returning)]) = a_client_coming_back();

    // Act
    let (without, _) = read(&leaving, TIME, Some(&before)).unwrap();
    let (with, _) = read(&returning, TIME, Some(&without.state)).unwrap();

    // Assert
    assert_eq!(without, gone);
    assert_eq!(with, back);
}

#[test]
fn only_the_group_sent_from_zero_goes_back_to_zero() {
    for vehicle in [false, true] {
        // Arrange
        let (baseline, content, bytes) = a_group_from_zero(vehicle);

        // Act
        let found = read(&bytes, TIME, Some(&baseline));

        // Assert
        assert_eq!(found, Ok((content, &[][..])), "vehicle: {vehicle}");
    }
}

#[test]
fn a_client_removed_that_is_not_there_is_refused() {
    // Arrange
    // Client 4 leaves, from a baseline without it.
    let (_, _, bytes) = a_client_leaving();

    // Act
    let found = read(&bytes, TIME, Some(&State::default()));

    // Assert
    let refused = UpdateError::Malformed("a client removed that is not there");
    assert_eq!(found, Err(refused));
}

#[test]
fn a_value_in_a_range_is_the_same_step_on_both_sides() {
    // Arrange
    // The server keeps 0.296; a reader holds the nearest step, 0.30.
    let mut first = Content::default();
    first.state.player[37] = 0.296_f32.to_bits();
    let mut second = Content::default();
    second.state.player[37] = 60.0_f32.to_bits();
    let sent_first = write(&first, TIME, None).unwrap();
    let sent_second = write(&second, TIME, Some(&first.state)).unwrap();

    // Act
    let (held, _) = read(&sent_first, TIME, None).unwrap();
    let (then, _) = read(&sent_second, TIME, Some(&held.state)).unwrap();

    // Assert
    assert_eq!(held.state.player[37], 0.3_f32.to_bits());
    assert_eq!(then.state.player[37], 60.0_f32.to_bits());
}

#[test]
fn what_is_not_built_is_refused() {
    type Part = fn(&mut BitWriter);
    let start = |w: &mut BitWriter| unchanged_until_counters(w, false);
    let cases: [(&str, Part); 9] = [
        ("weapons", |w| w.bits(2, 0b10)),
        ("ammunition", |w| w.bits(3, 0b100)),
        ("ammunition", |w| w.bits(4, 0b1000)),
        ("objectives", |w| w.bits(5, 0b1_0000)),
        ("screen elements", |w| w.bits(6, 0b10_0000)),
        ("objects", |w| {
            w.bits(6, 0);
            w.number(10, None, 7);
        }),
        ("actors", |w| {
            w.bits(6, 0);
            w.number(10, None, 1023);
            w.bits(2, 0b10);
        }),
        ("glass", |w| {
            w.bits(6, 0);
            w.number(10, None, 1023);
            w.bits(3, 0b100);
        }),
        ("measures", |w| {
            w.bits(6, 0);
            no_object_then_measures(w);
        }),
    ];
    for (part, rest) in cases {
        // Arrange
        let bytes = written(|w| {
            start(w);
            rest(w);
        });

        // Act
        let found = read(&bytes, TIME, None);

        // Assert
        assert_eq!(found, Err(UpdateError::NotBuilt(part)));
    }
}

#[test]
fn the_form_1_of_a_player_is_refused() {
    // Arrange
    let bytes = written(|w| {
        w.bit(false);
        w.bit(true);
        w.bits(2, 0);
        w.bit(false);
        w.bits(3, 0b100);
    });

    // Act
    let found = read(&bytes, TIME, None);

    // Assert
    assert_eq!(found, Err(UpdateError::NotBuilt("set of changed fields")));
}

#[test]
fn a_delta_without_its_baseline_is_refused() {
    // Arrange
    let bytes = [0x13, 0x01, 0x29, 0x00, 0xfe, 0x0f, 0xca, 0x75, 0x00];

    // Act
    let found = read(&bytes, TIME, None);

    // Assert
    assert_eq!(found, Err(UpdateError::Malformed("no baseline")));
}

proptest! {
    #[test]
    fn no_damaged_update_panics(
        at in any::<prop::sample::Index>(),
        byte in any::<u8>(),
        tail in prop::collection::vec(any::<u8>(), 0..40),
    ) {
        // Arrange
        let (baseline, _, mut bytes) = many_changes();
        let at = at.index(bytes.len());
        bytes[at] = byte;
        bytes.truncate(at + 1);
        bytes.extend(tail);

        // Act
        let _ = read(&bytes, TIME, Some(&baseline));
    }

    #[test]
    fn no_input_panics(bytes in prop::collection::vec(any::<u8>(), 0..400)) {
        // Act
        let _ = read(&bytes, TIME, None);
        let _ = read(&bytes, TIME, Some(&State::default()));
    }
}
