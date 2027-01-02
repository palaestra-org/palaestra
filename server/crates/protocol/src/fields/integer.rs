//! A whole number, signed or not.

use crate::bits::{BitError, BitReader, BitWriter, all_ones};

/// An integer of `length` bits: a bit at 0 for 0, else the bits that differ
/// from the old value.
pub(super) fn read_integer(
    reader: &mut BitReader<'_>,
    old: u32,
    length: u32,
) -> Result<u32, BitError> {
    Ok(if reader.bit()? {
        reader.mixed(length)? ^ (old & all_ones(length))
    } else {
        0
    })
}

pub(super) fn write_integer(writer: &mut BitWriter, old: u32, new: u32, length: u32) {
    writer.bit(new != 0);
    if new != 0 {
        writer.mixed(length, new ^ (old & all_ones(length)));
    }
}

/// The signed number on `length` bits, from 1 to 32, carried to 32.
pub(super) fn extend(value: u32, length: u32) -> u32 {
    let unused = u32::BITS - length;
    ((value << unused).cast_signed() >> unused).cast_unsigned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bits::written;
    use crate::fields::Encoding::*;
    use crate::fields::tests::{Case, TIME, case};
    use crate::fields::word;

    fn integers() -> Vec<Case> {
        vec![
            case(word(Unsigned(10)), 0x3ff, 0, |w| w.bit(false)),
            case(word(Unsigned(10)), 0x0ff, 0x2a7, |w| {
                w.bit(true);
                w.mixed(10, 0x2a7 ^ 0x0ff);
            }),
            // Signed on 16 bits, kept on 4 bytes: -2.
            case(word(Signed(16)), 0, 0xffff_fffe, |w| {
                w.bit(true);
                w.mixed(16, 0xfffe);
            }),
        ]
    }

    #[test]
    fn integers_are_written_as_the_bits_that_differ_from_the_old_value() {
        for (field, old, new, bytes) in integers() {
            // Act
            let found = written(|w| field.write(w, old, new, TIME).unwrap());

            // Assert
            assert_eq!(found, bytes, "{field:?} from {old}");
        }
    }

    #[test]
    fn integers_are_read_from_the_bits_that_differ_from_the_old_value() {
        for (field, old, new, bytes) in integers() {
            // Act
            let read = field.read(&mut BitReader::new(&bytes), old, TIME);

            // Assert
            assert_eq!(read, Ok(new), "{field:?} from {old}");
        }
    }
}
