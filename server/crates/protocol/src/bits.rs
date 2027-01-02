//! The stream that holds the content of updates and the input of a player,
//! where single bits and whole bytes share the same bytes.
//!
//! A whole number of bytes is little-endian and comes at the end of what has
//! been read. A bit comes from the current bit byte, lowest first; once its 8
//! bits are used, the next bit opens a new byte at the end. Whole bytes read in
//! between leave the bit byte open.

use std::fmt;

use crate::bytes::CutShort;

mod reading;
mod writing;

pub use reading::BitReader;
pub use writing::BitWriter;

/// Why a stream cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitError {
    /// The stream ends before what it announces.
    Truncated,
    /// A number that does not fit in 32 bits.
    TooLarge,
}

impl From<CutShort> for BitError {
    fn from(_: CutShort) -> Self {
        Self::Truncated
    }
}

impl fmt::Display for BitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Truncated => f.write_str("the stream ends too early"),
            Self::TooLarge => f.write_str("the stream holds a number too large"),
        }
    }
}

impl std::error::Error for BitError {}

/// The number of bits needed to write `n`: 0 for 0.
pub fn width(n: u32) -> u32 {
    u32::BITS - n.leading_zeros()
}

/// The length of the numbers that have a short form for a near one.
const LONG_LIST: u32 = 10;

/// The bits of that short form.
const NEAR: u32 = 4;

/// `length` bits all at 1; all 32 of them from 32 up.
pub(crate) fn all_ones(length: u32) -> u32 {
    1_u32.checked_shl(length).map_or(u32::MAX, |one| one - 1)
}

/// The bytes of the stream that `write` fills.
#[cfg(test)]
pub(crate) fn written(write: impl FnOnce(&mut BitWriter)) -> Vec<u8> {
    let mut writer = BitWriter::new();
    write(&mut writer);
    writer.into_bytes()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[derive(Debug, Clone)]
    enum Value {
        Bit(bool),
        Bytes(u32),
        Bits(u32, u32),
        Mixed(u32, u32),
        Count(u32),
        Split(u32, u32),
        Signed(i64),
        Step(u32, u32),
        Number(u32, Option<u32>, u32),
    }

    /// The `length` lowest bits of `value`.
    fn low(length: u32, value: u32) -> u32 {
        value.checked_shr(u32::BITS - length).unwrap_or(0)
    }

    fn value() -> impl Strategy<Value = Value> {
        prop_oneof![
            any::<bool>().prop_map(Value::Bit),
            any::<u32>().prop_map(Value::Bytes),
            (0..=32_u32, any::<u32>()).prop_map(|(n, v)| Value::Bits(n, low(n, v))),
            (0..=32_u32, any::<u32>()).prop_map(|(n, v)| Value::Mixed(n, low(n, v))),
            (0..u32::MAX).prop_map(Value::Count),
            (0..=10_u32, 0..2000_u32).prop_map(|(n, v)| Value::Split(n, v)),
            (-1000..1000_i64).prop_map(Value::Signed),
            (1..=4_u32, 1..2000_u32).prop_map(|(k, d)| Value::Step(k, d)),
            (0..1024_u32).prop_map(|v| Value::Number(10, None, v)),
            (0..1024_u32, 0..1024_u32).prop_map(|(l, v)| Value::Number(10, Some(l), v)),
            (0..32_u32, 0..32_u32).prop_map(|(l, v)| Value::Number(5, Some(l), v)),
        ]
    }

    fn write(writer: &mut BitWriter, value: &Value) {
        match *value {
            Value::Bit(bit) => writer.bit(bit),
            Value::Bytes(number) => writer.bytes(&number.to_le_bytes()),
            Value::Bits(n, v) => writer.bits(n, v),
            Value::Mixed(n, v) => writer.mixed(n, v),
            Value::Count(v) => writer.count(v),
            Value::Split(n, v) => writer.split(n, v),
            Value::Signed(v) => {
                writer.count(v.unsigned_abs() as u32);
                writer.signed(v);
            }
            Value::Step(k, d) => writer.step(k, d),
            Value::Number(n, last, v) => writer.number(n, last, v),
        }
    }

    fn read(reader: &mut BitReader<'_>, like: &Value) -> Result<Value, BitError> {
        Ok(match *like {
            Value::Bit(_) => Value::Bit(reader.bit()?),
            Value::Bytes(_) => Value::Bytes(reader.u32()?),
            Value::Bits(n, _) => Value::Bits(n, reader.bits(n)?),
            Value::Mixed(n, _) => Value::Mixed(n, reader.mixed(n)?),
            Value::Count(_) => Value::Count(reader.count()?),
            Value::Split(n, _) => Value::Split(n, reader.split(n)?),
            Value::Signed(_) => {
                let magnitude = reader.count()?;
                Value::Signed(reader.signed(magnitude)?)
            }
            Value::Step(k, _) => Value::Step(k, reader.step(k)?),
            Value::Number(n, last, _) => Value::Number(n, last, reader.number(n, last)?),
        })
    }

    #[test]
    fn the_width_of_a_number_goes_from_0_to_32_bits() {
        // Act
        let widths = [width(0), width(1), width(u32::MAX)];

        // Assert
        assert_eq!(widths, [0, 1, 32]);
    }

    #[test]
    fn every_bit_is_set_at_the_largest_length() {
        // Act
        let masks = [all_ones(0), all_ones(1), all_ones(32)];

        // Assert
        assert_eq!(masks, [0, 1, u32::MAX]);
    }

    proptest! {
        #[test]
        fn any_series_of_values_is_read_back(values in prop::collection::vec(value(), 0..100)) {
            // Arrange
            let bytes = written(|w| values.iter().for_each(|value| write(w, value)));
            let mut reader = BitReader::new(&bytes);

            for value in &values {
                // Act
                let found = read(&mut reader, value);

                // Assert
                prop_assert_eq!(format!("{found:?}"), format!("{:?}", Ok::<_, BitError>(value)));
            }
        }

        #[test]
        fn no_input_panics(
            bytes in prop::collection::vec(any::<u8>(), 0..200),
            values in prop::collection::vec(value(), 0..50),
        ) {
            // Arrange
            let mut reader = BitReader::new(&bytes);

            // Act
            for value in &values {
                let _ = read(&mut reader, value);
            }
        }
    }
}
