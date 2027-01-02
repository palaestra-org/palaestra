use crate::fields::Encoding::*;
use proptest::prelude::*;

use super::*;
use crate::bits::written;
use crate::tables::{CLIENT, MATCH, PLAYER};

pub(super) const TIME: u32 = 100_000;

/// A field, its old and new values, and the bytes of the change, worked out
/// by hand.
pub(super) type Case = (Field, u32, u32, Vec<u8>);

pub(super) fn case(field: Field, old: u32, new: u32, bytes: impl FnOnce(&mut BitWriter)) -> Case {
    (field, old, new, written(bytes))
}

fn times() -> Vec<Case> {
    vec![
        case(word(Time), 5, TIME - 255, |w| {
            w.bit(false);
            w.bits(8, 255);
        }),
        case(word(Time), 5, TIME + 1, |w| {
            w.bit(true);
            w.bytes(&(TIME + 1).to_le_bytes());
        }),
    ]
}

#[test]
fn a_time_is_written_as_its_age_when_that_fits_in_a_byte() {
    for (field, old, new, bytes) in times() {
        // Act
        let found = written(|w| field.write(w, old, new, TIME).unwrap());

        // Assert
        assert_eq!(found, bytes, "{field:?} from {old}");
    }
}

#[test]
fn a_time_is_read_from_its_age_or_itself() {
    for (field, old, new, bytes) in times() {
        // Act
        let read = field.read(&mut BitReader::new(&bytes), old, TIME);

        // Assert
        assert_eq!(read, Ok(new), "{field:?} from {old}");
    }
}

fn flags() -> Vec<Case> {
    vec![
        case(word(Flags), 0b101, 0b101 | 1 << 30, |w| {
            w.bit(false);
            w.bits(5, 30);
        }),
        case(word(Flags), 0, 0b11, |w| {
            w.bit(true);
            w.bits(24, 0b11);
        }),
    ]
}

#[test]
fn flags_are_written_as_the_one_bit_that_changes_or_all_of_them() {
    for (field, old, new, bytes) in flags() {
        // Act
        let found = written(|w| field.write(w, old, new, TIME).unwrap());

        // Assert
        assert_eq!(found, bytes, "{field:?} from {old}");
    }
}

#[test]
fn flags_are_read_from_the_one_bit_that_changes_or_all_of_them() {
    for (field, old, new, bytes) in flags() {
        // Act
        let read = field.read(&mut BitReader::new(&bytes), old, TIME);

        // Assert
        assert_eq!(read, Ok(new), "{field:?} from {old}");
    }
}

fn other_forms() -> Vec<Case> {
    vec![
        // The old value, plus 1, plus a signed count.
        case(half(Counter), 10, 9, |w| {
            w.count(2);
            w.signed(-2);
        }),
        case(word(Xor), 0xff, 0x0f, |w| {
            w.bytes(&0xf0_u32.to_le_bytes());
        }),
        case(word(Byte), 9, 200, |w| w.bytes(&[200])),
        case(word(Raw(26)), 9, 0x2ab_cdef, |w| w.bits(26, 0x2ab_cdef)),
        case(long(Raw(31)), 9, 0x7fff_ffff, |w| w.bits(31, 0x7fff_ffff)),
        case(word(Text), 9, 0, |w| w.bit(false)),
        case(word(Text), 0, 0x0064_6362, |w| {
            w.bit(true);
            w.bytes(b"bcd\0");
        }),
    ]
}

#[test]
fn the_other_forms_are_written_as_worked_out_by_hand() {
    for (field, old, new, bytes) in other_forms() {
        // Act
        let found = written(|w| field.write(w, old, new, TIME).unwrap());

        // Assert
        assert_eq!(found, bytes, "{field:?} from {old}");
    }
}

#[test]
fn the_other_forms_are_read_as_worked_out_by_hand() {
    for (field, old, new, bytes) in other_forms() {
        // Act
        let read = field.read(&mut BitReader::new(&bytes), old, TIME);

        // Assert
        assert_eq!(read, Ok(new), "{field:?} from {old}");
    }
}

/// The largest and smallest values that a field takes.
fn limits() -> Vec<Case> {
    vec![
        case(word(Unsigned(10)), 0, 1023, |w| {
            w.bit(true);
            w.mixed(10, 1023);
        }),
        case(word(Unsigned(32)), 0, u32::MAX, |w| {
            w.bit(true);
            w.bytes(&[0xff; 4]);
        }),
        // From -3 to 5, then from 5 to the smallest number on 16 bits.
        case(word(Signed(8)), 0xffff_fffd, 5, |w| {
            w.bit(true);
            w.mixed(8, 0xfd ^ 5);
        }),
        case(word(Signed(16)), 5, 0xffff_8000, |w| {
            w.bit(true);
            w.mixed(16, 0x8000 ^ 5);
        }),
        case(word(Signed(16)), 0, 0x7fff, |w| {
            w.bit(true);
            w.mixed(16, 0x7fff);
        }),
        case(word(Raw(26)), 0, (1 << 26) - 1, |w| {
            w.bits(26, (1 << 26) - 1);
        }),
        case(word(Byte), 0, 255, |w| w.bytes(&[255])),
        case(word(Short), 0, 0xffff, |w| w.bytes(&[0xff, 0xff])),
        case(word(Flags), 0, 0x00ff_ffff, |w| {
            w.bit(true);
            w.bits(24, 0x00ff_ffff);
        }),
        case(word(Flags), 0x0100, 0x8000_0100, |w| {
            w.bit(false);
            w.bits(5, 31);
        }),
        // The change from old plus 1: 3, none, and past the largest.
        case(half(Counter), 10, 14, |w| {
            w.count(3);
            w.bit(false);
        }),
        case(half(Counter), 10, 11, |w| w.count(0)),
        case(half(Counter), 0xffff, 0, |w| w.count(0)),
        case(word(Time), 5, TIME, |w| {
            w.bit(false);
            w.bits(8, 0);
        }),
        case(word(Time), 5, TIME - 256, |w| {
            w.bit(true);
            w.bytes(&(TIME - 256).to_le_bytes());
        }),
    ]
}

#[test]
fn the_limits_of_a_field_are_written() {
    for (field, old, new, bytes) in limits() {
        // Act
        let found = written(|w| field.write(w, old, new, TIME).unwrap());

        // Assert
        assert_eq!(found, bytes, "{field:?} from {old}");
    }
}

#[test]
fn the_limits_of_a_field_are_read() {
    for (field, old, new, bytes) in limits() {
        // Act
        let read = field.read(&mut BitReader::new(&bytes), old, TIME);

        // Assert
        assert_eq!(read, Ok(new), "{field:?} from {old}");
    }
}

#[test]
fn a_value_that_a_field_cannot_hold_is_refused() {
    let cases = [
        (word(Unsigned(10)), 1 << 10),
        (word(Signed(16)), 0x8000),
        (word(Signed(16)), 0xffff_7fff),
        (word(Flags), 0x0100_0001),
        (word(Byte), 256),
        (word(Raw(26)), 1 << 26),
        (long(Raw(31)), 1 << 31),
        (word(Short), 1 << 16),
        (word(Angle), 1 << 16),
        (half(Unsigned(8)), 1 << 16),
    ];
    for (field, value) in cases {
        // Act
        let found = field.write(&mut BitWriter::new(), 0, value, TIME);

        // Assert
        assert_eq!(found, Err(Unfit), "{field:?}");
    }
}

proptest! {
    #[test]
    fn every_field_of_the_tables_reads_back(
        values in prop::collection::vec((any::<u32>(), any::<u32>()), PLAYER.len()),
        time in any::<u32>(),
    ) {
        for table in [&PLAYER[..], &MATCH, &CLIENT] {
            for (&field, &(old, new)) in table.iter().zip(&values) {
                // Arrange
                let (old, new) = (field.held(old), field.held(new));
                let mut writer = BitWriter::new();

                // Act
                field.write(&mut writer, old, new, time).unwrap();
                let bytes = writer.into_bytes();
                let read = field.read(&mut BitReader::new(&bytes), old, time);

                // Assert
                prop_assert_eq!(read, Ok(new), "{:?} from {}", field, old);
            }
        }
    }

    #[test]
    fn no_input_panics(
        bytes in prop::collection::vec(any::<u8>(), 0..16),
        old in any::<u32>(),
    ) {
        // Act
        for &field in PLAYER.iter().chain(&MATCH).chain(&CLIENT) {
            let _ = field.read(&mut BitReader::new(&bytes), old, TIME);
        }
    }
}
